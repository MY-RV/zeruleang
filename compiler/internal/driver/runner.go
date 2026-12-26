package driver

import (
	"archive/tar"
	"bytes"
	"context"
	"crypto/sha256"
	"errors"
	"fmt"
	"io/fs"
	"os"
	"os/exec"
	"path"
	"path/filepath"
	"strconv"
	"strings"
	"sync"
	"time"

	rustadapter "github.com/my-rv/zeruleang/internal/adapter/rust"
)

// Runner es dónde corren cargo y los ejecutables generados: en la máquina o en una VM de Lima.
type Runner struct {
	Kind  string // "lima" | "local"
	VM    string // lima
	Cargo string // local
}

const installRust = "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"

// Las closures async piden 1.85 y las conversiones entre dyn, 1.86.
// El lector de crates usa el formato rustdoc 61, de Rust 1.100.
var minimumRust = rustadapter.FormatToolchain[:strings.LastIndexByte(rustadapter.FormatToolchain, '.')]

// FindRunner respeta ZERULEAN_RUNNER. En automático prefiere Cargo local a Lima.
func FindRunner() (*Runner, error) {
	vm := os.Getenv("ZERULEAN_LIMA_VM")
	if vm == "" {
		vm = "zerulean"
	}
	switch kind := os.Getenv("ZERULEAN_RUNNER"); kind {
	case "", "local":
		if cargo := localCargo(); cargo != "" {
			return &Runner{Kind: "local", Cargo: cargo}, nil
		}
		if kind == "local" {
			return nil, fmt.Errorf("ZERULEAN_RUNNER=local pero falta Cargo. Instala Rust con rustup:\n%s", installRust)
		}
		if limaRunning(vm) {
			return &Runner{Kind: "lima", VM: vm}, nil
		}
		return nil, fmt.Errorf("falta Cargo. Instala Rust con rustup:\n%s\nO prepara la VM de Lima (ver README) y ejecuta: limactl start %s", installRust, vm)
	case "lima":
		if limaRunning(vm) {
			return &Runner{Kind: "lima", VM: vm}, nil
		}
		return nil, fmt.Errorf("la VM de Lima %q no está prendida. Ejecuta limactl start %s (ver README para crearla)", vm, vm)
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

func localCargo() string {
	if p, err := exec.LookPath("cargo"); err == nil {
		return p
	}
	if home, err := os.UserHomeDir(); err == nil {
		if p, err := exec.LookPath(filepath.Join(home, ".cargo", "bin", "cargo")); err == nil {
			return p
		}
	}
	for _, p := range []string{"/opt/homebrew/opt/rustup/bin/cargo", "/usr/local/opt/rustup/bin/cargo"} {
		if p, err := exec.LookPath(p); err == nil {
			return p
		}
	}
	return ""
}

// CargoCmd prepara `cargo args…` en dir, con variables extra (K=V).
func (r *Runner) CargoCmd(dir string, env []string, args ...string) *exec.Cmd {
	if r.Kind == "lima" {
		// Muchas pruebas de la VM compilan cada proyecto una sola vez.
		env = append([]string{"CARGO_INCREMENTAL=0"}, env...)
	} else {
		env = append([]string{"CARGO_TARGET_DIR=" + filepath.Join(dir, "target")}, env...)
	}
	return r.RustToolCmd(dir, "cargo", env, args...)
}

// RustToolCmd usa las herramientas del mismo entorno que Cargo.
func (r *Runner) RustToolCmd(dir, tool string, env []string, args ...string) *exec.Cmd {
	if r.Kind == "local" {
		bin := tool
		switch tool {
		case "cargo":
			bin = r.Cargo
		case "rustc", "rustdoc":
			if override := os.Getenv(strings.ToUpper(tool)); override != "" {
				bin = override
			}
		}
		if bin == tool {
			if p, err := exec.LookPath(filepath.Join(filepath.Dir(r.Cargo), tool)); err == nil {
				bin = p
			}
		}
		cmd := exec.Command(bin, args...)
		cmd.Dir = dir
		cmd.Env = append(cmd.Environ(), "PATH="+filepath.Dir(r.Cargo)+string(os.PathListSeparator)+os.Getenv("PATH"))
		cmd.Env = append(cmd.Env, env...)
		return cmd
	}
	full := []string{"shell"}
	if dir != "" {
		full = append(full, "--workdir", dir)
	}
	full = append(full, r.VM, "--", "env")
	full = append(full, env...)
	full = append(full, "bash", "-c", `exec "$HOME/.cargo/bin/$0" "$@"`, tool)
	return exec.Command("limactl", append(full, args...)...)
}

// RustVersion consulta el rustc que se usaría al compilar en dir.
func (r *Runner) RustVersion(dir string) (string, error) {
	if dir == "" && r.Kind == "local" {
		// version se consulta sin archivo. Busca el Rust de la caché, donde
		// compila Cargo, incluso si el directorio actual fija otro toolchain.
		if root, err := localBuildRoot(); err == nil {
			for {
				if info, err := os.Stat(root); err == nil && info.IsDir() {
					dir = root
					break
				}
				parent := filepath.Dir(root)
				if parent == root {
					break
				}
				root = parent
			}
		}
	}
	out, err := r.RustToolCmd(dir, "rustc", nil, "--version").Output()
	if err != nil {
		return "", fmt.Errorf("no pude consultar la versión de Rust: %s\n%s", commandError(err), r.rustUpdateHelp())
	}
	return strings.TrimSpace(string(out)), nil
}

// En Lima el Rust no depende de la carpeta, y preguntar abre una sesión.
var checkedVMs sync.Map

func (r *Runner) checkRustVersion(dir string) error {
	if r.Kind == "lima" {
		if _, ok := checkedVMs.Load(r.VM); ok {
			return nil
		}
	}
	version, err := r.RustVersion(dir)
	if err != nil {
		return err
	}
	fields := strings.Fields(version)
	if len(fields) >= 2 && fields[0] == "rustc" {
		number, _, _ := strings.Cut(fields[1], "-")
		major, rest, _ := strings.Cut(number, ".")
		minor, _, _ := strings.Cut(rest, ".")
		haveMajor, majorErr := strconv.Atoi(major)
		haveMinor, minorErr := strconv.Atoi(minor)
		if majorErr == nil && minorErr == nil {
			wantMajor, wantMinor, _ := strings.Cut(minimumRust, ".")
			minMajor, _ := strconv.Atoi(wantMajor)
			minMinor, _ := strconv.Atoi(wantMinor)
			if haveMajor > minMajor || haveMajor == minMajor && haveMinor >= minMinor {
				if r.Kind == "lima" {
					checkedVMs.Store(r.VM, true)
				}
				return nil
			}
			return fmt.Errorf("Rust %s es demasiado viejo; zer necesita Rust %s o posterior.\n%s", fields[1], minimumRust, r.rustUpdateHelp())
		}
	}
	return fmt.Errorf("no pude leer la versión de Rust en %q", version)
}

func (r *Runner) rustUpdateHelp() string {
	update := "rustup update"
	if r.Kind == "lima" {
		update = fmt.Sprintf(`limactl shell %s -- sh -c '"$HOME/.cargo/bin/rustup" update'`, r.VM)
	}
	return "Actualiza con: " + update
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
	if deadline, ok := ctx.Deadline(); ok {
		// Cancelar aquí solo mata la conexión: el programa seguiría vivo en
		// la VM y con la salida abierta. Que el plazo corra también allá.
		left := max(time.Until(deadline), time.Millisecond).Seconds()
		full = append(full, "timeout", "-s", "KILL", fmt.Sprintf("%.3f", left))
	}
	full = append(full, bin)
	cmd := exec.CommandContext(ctx, "limactl", append(full, args...)...)
	cmd.WaitDelay = 5 * time.Second
	return cmd
}

// Apply escribe archivos y borra otros, del lado donde corre cargo. Un archivo igual al que ya
// está no se toca (su fecha no cambia y cargo no recompila de más).
func (r *Runner) Apply(writes map[string]string, removes []string) error {
	return r.apply(writes, removes)
}

// syncDirs contiene árboles generados completos por writes. Antes de escribir se retiran sus
// rutas obsoletas, incluidos los cambios entre directorio y archivo.
func (r *Runner) apply(writes map[string]string, removes []string, syncDirs ...string) error {
	if r.Kind == "local" {
		for _, syncDir := range syncDirs {
			if err := pruneGeneratedTree(syncDir, writes); err != nil {
				return err
			}
		}
		for path, content := range writes {
			dir := filepath.Dir(path)
			if err := os.MkdirAll(dir, 0o755); err != nil {
				return err
			}
			tempDir := dir
			for _, syncDir := range syncDirs {
				if strings.HasPrefix(path, syncDir+string(filepath.Separator)) {
					// Otra actualización puede podar el árbol mientras se escribe este temporal.
					tempDir = filepath.Dir(syncDir)
					break
				}
			}
			if err := writeIfChangedIn(path, content, tempDir); err != nil {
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
	if len(writes) == 0 && len(removes) == 0 && len(syncDirs) == 0 {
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
	script := `set -eo pipefail
sync_count="$1"; shift
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
tar -x -m -f - -C "$tmp" --no-same-owner
cd "$tmp"
while [ "$sync_count" -gt 0 ]; do
  sync_dir="$1"; shift
  sync_count=$((sync_count - 1))
  if [ ! -e "$sync_dir" ] && [ ! -L "$sync_dir" ]; then continue; fi
  find "$sync_dir" -depth -print0 | while IFS= read -r -d '' dst; do
    src=".$dst"
    if [ ! -L "$dst" ] && [ -d "$dst" ]; then
      if [ ! -d "$src" ]; then rmdir -- "$dst"; fi
    elif [ -L "$dst" ] || [ ! -f "$dst" ] || [ ! -f "$src" ]; then
      rm -f -- "$dst"
    fi
  done
done
for f in "$@"; do rm -f -- "$f"; done
find . -type f -print0 | while IFS= read -r -d '' f; do
  dst="/${f#./}"
  if ! cmp -s "$f" "$dst"; then mkdir -p "$(dirname "$dst")"; mv -f "$f" "$dst"; fi
done`
	args := append([]string{"shell", r.VM, "--", "bash", "-c", script, "apply", fmt.Sprint(len(syncDirs))}, syncDirs...)
	args = append(args, removes...)
	cmd := exec.Command("limactl", args...)
	cmd.Stdin = &buf
	if out, err := cmd.CombinedOutput(); err != nil {
		return fmt.Errorf("no pude escribir en la VM de Lima: %v\n%s", err, out)
	}
	return nil
}

func pruneGeneratedTree(root string, writes map[string]string) error {
	dirs := map[string]bool{}
	prefix := root + string(filepath.Separator)
	for file := range writes {
		if strings.HasPrefix(file, prefix) {
			dirs[root] = true
		}
		for dir := filepath.Dir(file); strings.HasPrefix(dir, prefix); dir = filepath.Dir(dir) {
			dirs[dir] = true
		}
	}
	return filepath.WalkDir(root, func(path string, entry fs.DirEntry, err error) error {
		if os.IsNotExist(err) {
			return nil
		}
		if err != nil {
			return err
		}
		if entry.IsDir() {
			if dirs[path] {
				return nil
			}
			if err := os.RemoveAll(path); err != nil {
				return err
			}
			return filepath.SkipDir
		}
		if _, keep := writes[path]; keep && entry.Type().IsRegular() {
			return nil
		}
		if err := os.Remove(path); err != nil && !os.IsNotExist(err) {
			return err
		}
		return nil
	})
}

// ReadFile lee un archivo del lado donde corre cargo.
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

func localBuildRoot() (string, error) {
	cache, err := os.UserCacheDir()
	if err != nil {
		return "", fmt.Errorf("no pude encontrar la caché de usuario: %w", err)
	}
	return filepath.Join(cache, "zerulean", "build"), nil
}

// BuildDir decide dónde va el proyecto cargo de un archivo .zr. En Lima, en el disco de la VM
// (~/zerulean-build/<nombre>-<hash de la ruta>); en local, en la caché del usuario.
func (r *Runner) BuildDir(source, name string) (string, error) {
	abs, err := filepath.Abs(source)
	if err != nil {
		return "", err
	}
	sum := fmt.Sprintf("%x", sha256.Sum256([]byte(abs)))
	project := name + "-" + sum[:12]
	if r.Kind == "local" {
		root, err := localBuildRoot()
		if err != nil {
			return "", err
		}
		dir := filepath.Join(root, project)
		builtDirs.Store(dir, "")
		return dir, nil
	}
	home, err := r.vmHome()
	if err != nil {
		return "", err
	}
	dir := path.Join(home, "zerulean-build", project)
	builtDirs.Store(dir, r.VM)
	return dir, nil
}

// Dos procesos pueden pedir la misma compilación. El candado de Cargo protege
// target, y este protege también el manifiesto y los fuentes que escribe zer.
func lockLocalBuild(dir string) (func(), error) {
	root := filepath.Dir(dir)
	if err := os.MkdirAll(filepath.Dir(root), 0o755); err != nil {
		return nil, err
	}
	releaseCache, err := lockBuildFile(root+".lock", false)
	if err != nil {
		return nil, err
	}
	if err := os.MkdirAll(dir, 0o755); err != nil {
		releaseCache()
		return nil, err
	}
	releaseProject, err := lockBuildFile(filepath.Join(dir, ".zer-lock"), true)
	if err != nil {
		releaseCache()
		return nil, err
	}
	return func() {
		releaseProject()
		releaseCache()
	}, nil
}

func lockBuildFile(path string, exclusive bool) (func(), error) {
	lock, err := os.OpenFile(path, os.O_CREATE|os.O_RDWR, 0o600)
	if err != nil {
		return nil, err
	}
	if err := waitLock(lock, exclusive); err != nil {
		lock.Close()
		return nil, err
	}
	return func() { lock.Close() }, nil
}

// builtDirs recuerda los proyectos que este proceso creó en la VM (dir → nombre de la VM, o vacío en local), para
// que las pruebas los borren al terminar: cada corrida usa carpetas temporales nuevas, y sin esto el
// disco de la VM se llena con compilaciones que nadie vuelve a usar.
var builtDirs sync.Map

// RemoveBuiltDirs borra de la VM todos los proyectos que este proceso creó con BuildDir.
func RemoveBuiltDirs() error { return removeBuiltDirs("") }

// removeBuild borra solo el proyecto de un ejecutable. Otros pueden seguir compilando.
func removeBuild(binary string) error { return removeBuiltDirs(binary) }

// Solo toca carpetas dentro de ~/zerulean-build o de la caché local. Sin ejecutable, las borra todas.
func removeBuiltDirs(binary string) error {
	byVM := map[string][]string{}
	var locals []string
	builtDirs.Range(func(k, v any) bool {
		dir, vm := k.(string), v.(string)
		if binary != "" && !strings.HasPrefix(binary, dir+"/") {
			return true
		}
		if root, err := localBuildRoot(); vm == "" && err == nil && filepath.Dir(dir) == root {
			locals = append(locals, dir)
		} else if strings.Contains(dir, "/zerulean-build/") {
			byVM[vm] = append(byVM[vm], dir)
		}
		builtDirs.Delete(k)
		return true
	})
	for _, dir := range locals {
		if err := os.RemoveAll(dir); err != nil {
			return err
		}
	}
	for vm, dirs := range byVM {
		cmd := exec.Command("limactl", "shell", vm, "--", "xargs", "-0", "rm", "-rf", "--")
		cmd.Stdin = strings.NewReader(strings.Join(dirs, "\x00"))
		if out, err := cmd.CombinedOutput(); err != nil {
			return fmt.Errorf("borrar compilaciones en la VM %s: %v: %s", vm, err, out)
		}
	}
	return nil
}
