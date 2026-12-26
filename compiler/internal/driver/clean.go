package driver

import (
	"bufio"
	"bytes"
	"errors"
	"fmt"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"strconv"
	"strings"
)

// CleanBuilds borra las compilaciones del entorno seleccionado y devuelve su tamaño en bytes.
func CleanBuilds() (int64, error) {
	runner, err := FindRunner()
	if err != nil {
		// Se puede limpiar la caché local aunque se haya desinstalado Rust.
		if kind := os.Getenv("ZERULEAN_RUNNER"); kind != "" && kind != "local" {
			return 0, err
		}
	}
	if runner != nil && runner.Kind == "lima" {
		return runner.cleanLimaBuilds()
	}
	return cleanLocalBuilds()
}

func cleanLocalBuilds() (int64, error) {
	build, err := localBuildRoot()
	if err != nil {
		return 0, err
	}
	dir := filepath.Dir(build)
	parent, err := os.Lstat(dir)
	if errors.Is(err, fs.ErrNotExist) {
		return 0, nil
	}
	if err != nil {
		return 0, err
	}
	if !parent.IsDir() {
		return 0, fmt.Errorf("la caché %q debe ser un directorio sin enlace", dir)
	}
	if !canCleanBuilds {
		return 0, fmt.Errorf("este sistema no permite bloquear la caché de compilaciones")
	}
	root, err := os.OpenRoot(dir)
	if err != nil {
		return 0, err
	}
	defer root.Close()
	name := filepath.Base(build)
	if _, err := root.Lstat(name); errors.Is(err, fs.ErrNotExist) {
		return 0, nil
	} else if err != nil {
		return 0, err
	}
	unlock, err := lockBuildFile(build+".lock", true)
	if err != nil {
		return 0, err
	}
	defer unlock()

	info, err := root.Lstat(name)
	if errors.Is(err, fs.ErrNotExist) {
		return 0, nil
	}
	if err != nil {
		return 0, err
	}
	if !info.IsDir() {
		return 0, fmt.Errorf("la caché %q debe ser un directorio sin enlace", build)
	}
	var size int64
	links := map[cacheFileID]uint64{}
	err = fs.WalkDir(root.FS(), name, func(file string, entry fs.DirEntry, walkErr error) error {
		if walkErr != nil || !entry.Type().IsRegular() {
			return walkErr
		}
		info, err := entry.Info()
		if err != nil {
			return err
		}
		id, count, err := cacheHardLinks(root, file, info)
		if err != nil {
			return err
		}
		// Cargo enlaza el mismo binario en target/debug y en target/debug/deps.
		// Solo se libera su contenido si desaparecen todos sus enlaces.
		if count > 1 {
			links[id]++
			if links[id] != count {
				return nil
			}
		}
		size += info.Size()
		return nil
	})
	if err != nil {
		return 0, err
	}
	if err := root.RemoveAll(name); err != nil {
		return 0, err
	}
	return size, nil
}

type cacheFileID struct{ device, index uint64 }

// El archivo queda junto a la caché: todos esperan el mismo candado aunque clean borre el directorio.
func (r *Runner) limaBuildCacheCmd(mode, script string) *exec.Cmd {
	return exec.Command("limactl", "shell", r.VM, "--", "sh", "-c",
		`exec flock "$1" "$HOME/zerulean-build.lock" sh -ec "$2"`, "zerulean-build", mode, script)
}

func (r *Runner) cleanLimaBuilds() (int64, error) {
	const script = `root="$HOME/zerulean-build"
if [ ! -e "$root" ] && [ ! -L "$root" ]; then
    echo 0
    exit
fi
if [ ! -d "$root" ] || [ -L "$root" ]; then
    echo 'zerulean-build debe ser un directorio sin enlace' >&2
    exit 1
fi
size=$(du -sb -- "$root")
rm -rf -- "$root"
printf '%s\n' "${size%%[[:space:]]*}"`
	out, err := r.limaBuildCacheCmd("-x", script).Output()
	if err != nil {
		return 0, fmt.Errorf("no pude limpiar las compilaciones en Lima: %s", commandError(err))
	}
	size, err := strconv.ParseInt(strings.TrimSpace(string(out)), 10, 64)
	if err != nil {
		return 0, fmt.Errorf("no pude leer cuánto se liberó en Lima: %w", err)
	}
	return size, nil
}

func (r *Runner) lockBuild(entry string) (func(), error) {
	if r.Kind == "local" {
		dir, err := r.BuildDir(entry, crateName(entry))
		if err != nil {
			return nil, err
		}
		return lockLocalBuild(dir)
	}

	// La VM conserva el candado compartido hasta cerrar la entrada de esta sesión.
	const ready = "compilaciones protegidas\n"
	cmd := r.limaBuildCacheCmd("-s", `printf 'compilaciones protegidas\n'; cat >/dev/null`)
	var stderr bytes.Buffer
	cmd.Stderr = &stderr
	input, err := cmd.StdinPipe()
	if err != nil {
		return nil, err
	}
	output, err := cmd.StdoutPipe()
	if err != nil {
		input.Close()
		return nil, err
	}
	if err := cmd.Start(); err != nil {
		return nil, err
	}
	if line, err := bufio.NewReader(output).ReadString('\n'); err != nil || line != ready {
		input.Close()
		output.Close()
		if err := cmd.Wait(); err != nil {
			return nil, fmt.Errorf("no pude bloquear las compilaciones en Lima: %v %s", err, strings.TrimSpace(stderr.String()))
		}
		return nil, fmt.Errorf("Lima no confirmó el candado de compilación: %q", strings.TrimSpace(line))
	}
	return func() {
		input.Close()
		cmd.Wait()
	}, nil
}
