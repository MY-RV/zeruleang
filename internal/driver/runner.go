package driver

import (
	"archive/tar"
	"bytes"
	"context"
	"crypto/sha256"
	"errors"
	"fmt"
	"os"
	"os/exec"
	"path"
	"path/filepath"
	"strings"
	"sync"
	"time"
)

// Runner es dónde corren cargo y los ejecutables generados. Por seguridad, Rust no vive en el
// Mac: por defecto todo corre en la VM de Lima "zerulean" (scripts/lima-zerulean.yaml). Los proyectos cargo
// viven en el disco propio de la VM (~/zerulean-build), como un volumen de Docker: el Mac nunca lee ni
// escribe esos archivos, así no hay cachés viejas del mount compartido. ZERULEAN_RUNNER=local usa un
// cargo local (si alguien lo instala a propósito); ZERULEAN_LIMA_VM cambia el nombre de la VM.
type Runner struct {
	Kind  string // "lima" | "local"
	VM    string // lima
	Cargo string // local
}

const runnerHelp = "zerulean compila a Rust dentro de la VM de Lima \"zerulean\" (Rust no se instala en el Mac).\n" +
	"Créala y préndela: limactl create --name=zerulean scripts/lima-zerulean.yaml && limactl start zerulean (ver README)"

// FindRunner elige el runner según ZERULEAN_RUNNER, o el de Lima si la VM está prendida.
func FindRunner() (*Runner, error) {
	vm := os.Getenv("ZERULEAN_LIMA_VM")
	if vm == "" {
		vm = "zerulean"
	}
	switch os.Getenv("ZERULEAN_RUNNER") {
	case "local":
		cargo, err := localCargo()
		if err != nil {
			return nil, err
		}
		return &Runner{Kind: "local", Cargo: cargo}, nil
	case "", "lima":
		if limaRunning(vm) {
			return &Runner{Kind: "lima", VM: vm}, nil
		}
		return nil, errors.New("la VM de Lima \"" + vm + "\" no está prendida.\n" + runnerHelp)
	default:
		return nil, errors.New("ZERULEAN_RUNNER debe ser lima o local")
	}
}

func limaRunning(vm string) bool {
	if _, err := exec.LookPath("limactl"); err != nil {
		return false
	}
	out, err := exec.Command("limactl", "list", "--format", "{{.Status}}", vm).Output()
	return err == nil && strings.TrimSpace(string(out)) == "Running"
}

func localCargo() (string, error) {
	if p, err := exec.LookPath("cargo"); err == nil {
		return p, nil
	}
	home, _ := os.UserHomeDir()
	for _, p := range []string{"/opt/homebrew/opt/rustup/bin/cargo", "/usr/local/opt/rustup/bin/cargo", filepath.Join(home, ".cargo", "bin", "cargo")} {
		if _, err := os.Stat(p); err == nil {
			return p, nil
		}
	}
	return "", errors.New("ZERULEAN_RUNNER=local pero no hay cargo local.\n" + runnerHelp)
}

// CargoCmd prepara `cargo args…` en dir, con variables extra (K=V).
func (r *Runner) CargoCmd(dir string, env []string, args ...string) *exec.Cmd {
	// Cada proyecto se compila una vez: la caché incremental (≈ la mitad del disco) no sirve.
	env = append([]string{"CARGO_INCREMENTAL=0"}, env...)
	return r.ToolCmd(dir, env, "cargo", args...)
}

// ToolCmd prepara una herramienta de Rust (cargo, rustc) en dir.
func (r *Runner) ToolCmd(dir string, env []string, tool string, args ...string) *exec.Cmd {
	if r.Kind == "local" {
		cmd := exec.Command(filepath.Join(filepath.Dir(r.Cargo), tool), args...)
		cmd.Dir = dir
		// rustc vive junto a cargo; si cargo no venía del PATH, rustc tampoco.
		cmd.Env = append(os.Environ(), "PATH="+filepath.Dir(r.Cargo)+string(os.PathListSeparator)+os.Getenv("PATH"))
		cmd.Env = append(cmd.Env, env...)
		return cmd
	}
	full := append([]string{"shell", "--workdir", dir, r.VM, "--", "env"}, env...)
	full = append(full, "bash", "-c", `exec "$HOME/.cargo/bin/`+tool+`" "$@"`, tool)
	return exec.Command("limactl", append(full, args...)...)
}

// ExecCmd prepara la ejecución de un binario generado (dentro de la VM si es Lima).
func (r *Runner) ExecCmd(ctx context.Context, env []string, bin string, args ...string) *exec.Cmd {
	if ctx == nil {
		ctx = context.Background()
	}
	if r.Kind == "local" {
		cmd := exec.CommandContext(ctx, bin, args...)
		cmd.Env = append(os.Environ(), env...)
		return cmd
	}
	full := append([]string{"shell", "--workdir", filepath.Dir(bin), r.VM, "--", "env"}, env...)
	full = append(full, bin)
	return exec.CommandContext(ctx, "limactl", append(full, args...)...)
}

// Apply escribe archivos y borra otros, del lado donde corre cargo. Un archivo igual al que ya
// está no se toca (su fecha no cambia y cargo no recompila de más).
func (r *Runner) Apply(writes map[string]string, removes []string) error {
	if r.Kind == "local" {
		for path, content := range writes {
			if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
				return err
			}
			if err := writeIfChanged(path, content); err != nil {
				return err
			}
		}
		for _, path := range removes {
			if err := os.Remove(path); err != nil && !os.IsNotExist(err) {
				return err
			}
		}
		return nil
	}
	if len(writes) == 0 && len(removes) == 0 {
		return nil
	}
	// En la VM: el tar se extrae en un temporal y cada archivo reemplaza al suyo solo si cambió.
	var buf bytes.Buffer
	tw := tar.NewWriter(&buf)
	now := time.Now()
	for path, content := range writes {
		if err := tw.WriteHeader(&tar.Header{Name: strings.TrimPrefix(path, "/"), Mode: 0o644, Size: int64(len(content)), Typeflag: tar.TypeReg, ModTime: now}); err != nil {
			return err
		}
		if _, err := tw.Write([]byte(content)); err != nil {
			return err
		}
	}
	if err := tw.Close(); err != nil {
		return err
	}
	script := `set -e
for f in "$@"; do rm -f -- "$f"; done
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
tar -x -m -f - -C "$tmp" --no-same-owner
cd "$tmp"
find . -type f | while IFS= read -r f; do
  dst="/${f#./}"
  if ! cmp -s "$f" "$dst"; then mkdir -p "$(dirname "$dst")"; mv -f "$f" "$dst"; fi
done`
	args := append([]string{"shell", r.VM, "--", "bash", "-c", script, "apply"}, removes...)
	cmd := exec.Command("limactl", args...)
	cmd.Stdin = &buf
	if out, err := cmd.CombinedOutput(); err != nil {
		return fmt.Errorf("no pude escribir en la VM de Lima: %v\n%s", err, out)
	}
	return nil
}

// ReadFile lee un archivo del lado donde corre cargo (el binario, el JSON de rustdoc…).
func (r *Runner) ReadFile(path string) ([]byte, error) {
	if r.Kind == "local" {
		return os.ReadFile(path)
	}
	var stderr bytes.Buffer
	cmd := exec.Command("limactl", "shell", r.VM, "--", "cat", "--", path)
	cmd.Stderr = &stderr
	out, err := cmd.Output()
	if err != nil {
		return nil, fmt.Errorf("%s: %w (%s)", path, os.ErrNotExist, strings.TrimSpace(stderr.String()))
	}
	return out, nil
}

var vmHomes sync.Map // VM → $HOME dentro de la VM

func (r *Runner) vmHome() (string, error) {
	if h, ok := vmHomes.Load(r.VM); ok {
		return h.(string), nil
	}
	out, err := exec.Command("limactl", "shell", r.VM, "--", "sh", "-c", `printf %s "$HOME"`).Output()
	if err != nil || len(out) == 0 || out[0] != '/' {
		return "", fmt.Errorf("no pude leer $HOME en la VM de Lima %q: %v", r.VM, err)
	}
	vmHomes.Store(r.VM, string(out))
	return string(out), nil
}

// BuildDir decide dónde va el proyecto cargo de un archivo .zr. En Lima, en el disco de la VM
// (~/zerulean-build/<nombre>-<hash de la ruta>); en local, junto al archivo (.zer/).
func (r *Runner) BuildDir(source, name string) (string, error) {
	if r.Kind == "local" {
		return filepath.Join(filepath.Dir(source), ".zer", name), nil
	}
	home, err := r.vmHome()
	if err != nil {
		return "", err
	}
	sum := fmt.Sprintf("%x", sha256.Sum256([]byte(source)))
	dir := path.Join(home, "zerulean-build", name+"-"+sum[:12])
	builtDirs.Store(dir, r.VM)
	return dir, nil
}

// builtDirs recuerda los proyectos que este proceso creó en la VM (dir → nombre de la VM), para
// que las pruebas los borren al terminar: cada corrida usa carpetas temporales nuevas, y sin esto el
// disco de la VM se llena con compilaciones que nadie vuelve a usar.
var builtDirs sync.Map

// RemoveBuiltDirs borra de la VM los proyectos que este proceso creó con BuildDir. Solo toca
// carpetas dentro de ~/zerulean-build.
func RemoveBuiltDirs() error {
	byVM := map[string][]string{}
	builtDirs.Range(func(k, v any) bool {
		dir, vm := k.(string), v.(string)
		if strings.Contains(dir, "/zerulean-build/") {
			byVM[vm] = append(byVM[vm], dir)
		}
		builtDirs.Delete(k)
		return true
	})
	for vm, dirs := range byVM {
		cmd := exec.Command("limactl", "shell", vm, "--", "xargs", "-0", "rm", "-rf", "--")
		cmd.Stdin = strings.NewReader(strings.Join(dirs, "\x00"))
		if out, err := cmd.CombinedOutput(); err != nil {
			return fmt.Errorf("borrar compilaciones en la VM %s: %v: %s", vm, err, out)
		}
	}
	return nil
}
