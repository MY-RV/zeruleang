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
	"path/filepath"
	"strings"
	"time"
)

// Runner es dónde corren cargo y los ejecutables generados. Por seguridad, Rust no vive en el
// Mac: por defecto todo corre en la VM de Lima "zerulean" (scripts/lima-zerulean.yaml), que solo ve el
// repo y los crates vendoreados. ZERULEAN_RUNNER=local usa un cargo local (si alguien lo instala a
// propósito); ZERULEAN_LIMA_VM cambia el nombre de la VM.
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

// Apply escribe archivos (solo los que cambian) y borra otros, del lado donde corre cargo.
// En Lima los escribe la propia VM (un tar por stdin): si el Mac los escribiera, la VM podría
// leer una versión vieja por la caché del mount compartido.
func (r *Runner) Apply(writes map[string]string, removes []string) error {
	changed := map[string]string{}
	for path, content := range writes {
		if old, err := os.ReadFile(path); err == nil && string(old) == content {
			continue
		}
		changed[path] = content
	}
	if r.Kind == "local" {
		for path, content := range changed {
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
	var existing []string
	for _, path := range removes {
		if _, err := os.Stat(path); err == nil {
			existing = append(existing, path)
		}
	}
	if len(changed) == 0 && len(existing) == 0 {
		return nil
	}
	var buf bytes.Buffer
	tw := tar.NewWriter(&buf)
	// La fecha importa: cargo decide si recompilar comparando mtimes. Sin ella el tar deja 1970 y
	// cargo puede reusar un binario viejo aunque main.rs cambió. Además tar -m usa la hora de la VM.
	now := time.Now()
	for path, content := range changed {
		if err := tw.WriteHeader(&tar.Header{Name: path, Mode: 0o644, Size: int64(len(content)), Typeflag: tar.TypeReg, ModTime: now}); err != nil {
			return err
		}
		if _, err := tw.Write([]byte(content)); err != nil {
			return err
		}
	}
	if err := tw.Close(); err != nil {
		return err
	}
	script := `set -e; for f in "$@"; do rm -f -- "$f"; done; tar -x -m -P -f - --no-same-owner`
	args := append([]string{"shell", r.VM, "--", "bash", "-c", script, "apply"}, existing...)
	cmd := exec.Command("limactl", args...)
	cmd.Stdin = &buf
	if out, err := cmd.CombinedOutput(); err != nil {
		return fmt.Errorf("no pude escribir en la VM de Lima: %v\n%s", err, out)
	}
	return nil
}

// BuildDir decide dónde va el proyecto cargo de un archivo .zr: junto al archivo (.zer/) si
// donde corre cargo lo ve; si no (un .zr fuera del repo con Lima), en ~/.cache/zerulean/build.
func (r *Runner) BuildDir(source, name string) string {
	beside := filepath.Join(filepath.Dir(source), ".zer", name)
	if r.Kind == "local" || r.visible(beside) {
		return beside
	}
	home, _ := os.UserHomeDir()
	sum := fmt.Sprintf("%x", sha256.Sum256([]byte(source)))
	return filepath.Join(home, ".cache", "zerulean", "build", name+"-"+sum[:12])
}

// visible: ¿la VM monta path con escritura?
func (r *Runner) visible(path string) bool {
	out, err := exec.Command("limactl", "list", "--format", `{{range .Config.Mounts}}{{.Location}}|{{.Writable}}{{"\n"}}{{end}}`, r.VM).Output()
	if err != nil {
		return false
	}
	for _, line := range strings.Split(strings.TrimSpace(string(out)), "\n") {
		loc, writable, _ := strings.Cut(line, "|")
		if writable != "true" || loc == "" {
			continue
		}
		if path == loc || strings.HasPrefix(path, strings.TrimSuffix(loc, "/")+"/") {
			return true
		}
	}
	return false
}
