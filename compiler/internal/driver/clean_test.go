package driver

import (
	"errors"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"slices"
	"strings"
	"sync"
	"testing"
	"time"
)

func TestLocalCleanBuilds(t *testing.T) {
	t.Setenv("LOCALAPPDATA", localTestEnv(t))
	t.Setenv("ZERULEAN_RUNNER", "local")
	root, err := localBuildRoot()
	if err != nil {
		t.Fatal(err)
	}
	doc := filepath.Join(filepath.Dir(root), "rustdoc", "api")
	writeCleanFixture(t, doc, "documentación")
	if size, err := CleanBuilds(); err != nil || size != 0 {
		t.Fatalf("caché nueva: %d, %v", size, err)
	}
	if _, err := os.Lstat(root + ".lock"); !errors.Is(err, fs.ErrNotExist) {
		t.Fatalf("se creó un candado sin compilaciones: %v", err)
	}
	for file, data := range map[string]string{
		filepath.Join(root, "main", "binario"): "bin",
		filepath.Join(root, "main", "fuente"):  "fuente",
	} {
		writeCleanFixture(t, file, data)
	}
	if err := os.Link(filepath.Join(root, "main", "binario"), filepath.Join(root, "main", "otro-binario")); err != nil {
		t.Fatal(err)
	}
	if err := os.Link(doc, filepath.Join(root, "enlace-a-api")); err != nil {
		t.Fatal(err)
	}
	if size, err := CleanBuilds(); err != nil || size != 9 {
		t.Fatalf("tamaño liberado: %d, %v", size, err)
	}
	assertBuildCacheRemoved(t, root)
	if data, err := os.ReadFile(doc); err != nil || string(data) != "documentación" {
		t.Fatalf("la API debe conservarse: %q, %v", data, err)
	}
	if size, err := CleanBuilds(); err != nil || size != 0 {
		t.Fatalf("segunda limpieza: %d, %v", size, err)
	}
}

func TestLocalCleanRejectsLinkedRoot(t *testing.T) {
	t.Setenv("LOCALAPPDATA", localTestEnv(t))
	t.Setenv("ZERULEAN_RUNNER", "local")
	root, err := localBuildRoot()
	if err != nil {
		t.Fatal(err)
	}
	other := t.TempDir()
	file := filepath.Join(other, "archivo")
	writeCleanFixture(t, file, "conservar")
	if err := os.MkdirAll(filepath.Dir(root), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.Symlink(other, root); err != nil {
		t.Skipf("no se pudo preparar el enlace: %v", err)
	}
	if _, err := CleanBuilds(); err == nil || !strings.Contains(err.Error(), "sin enlace") {
		t.Fatalf("se esperaba un diagnóstico para el enlace: %v", err)
	}
	if _, err := os.Stat(file); err != nil {
		t.Fatalf("se borró la carpeta enlazada: %v", err)
	}
}

func TestLocalCleanWaitsForBuild(t *testing.T) {
	t.Setenv("LOCALAPPDATA", localTestEnv(t))
	t.Setenv("ZERULEAN_RUNNER", "local")
	if !canCleanBuilds {
		t.Skip("el sistema no ofrece candados")
	}
	root, err := localBuildRoot()
	if err != nil {
		t.Fatal(err)
	}
	entry := filepath.Join(t.TempDir(), "main.zr")
	runner := &Runner{Kind: "local"}
	dir, err := runner.BuildDir(entry, "main")
	if err != nil {
		t.Fatal(err)
	}
	writeCleanFixture(t, filepath.Join(dir, "target", "debug", "main"), "binario")
	assertCleanWaits(t, runner, entry, root, 7)
}

func TestRunnerCleanLima(t *testing.T) {
	if runtime.GOOS == "windows" || !canCleanBuilds {
		t.Skip("la VM falsa usa el shell de Unix")
	}
	tools := localTestEnv(t)
	t.Setenv("PATH", tools+string(os.PathListSeparator)+"/bin:/usr/bin")
	t.Setenv("ZERULEAN_RUNNER", "lima")
	executable, err := os.Executable()
	if err != nil {
		t.Fatal(err)
	}
	t.Setenv("ZERULEAN_CLEAN_TEST_BINARY", executable)
	home := t.TempDir()
	t.Setenv("ZERULEAN_CLEAN_TEST_LIMA_HOME", home)
	fakeRunnerTool(t, filepath.Join(tools, "limactl"), `
case "$1" in
    list) [ "$4" = prueba ] && printf 'Running\n' ;;
    shell) [ "$2" = prueba ] && [ "$3" = -- ] || exit 9
           shift 3
           export HOME="$ZERULEAN_CLEAN_TEST_LIMA_HOME"
           exec "$@" ;;
    *) exit 9 ;;
esac
`)
	fakeRunnerTool(t, filepath.Join(tools, "flock"), `
exec "$ZERULEAN_CLEAN_TEST_BINARY" -test.run '^TestRunnerCleanFlockCommand$' -- "$@"
`)
	fakeRunnerTool(t, filepath.Join(tools, "du"), `
[ "$1" = -sb ] && [ "$2" = -- ] && [ "$3" = "$HOME/zerulean-build" ] || exit 9
[ -f "$3/main/binario" ] || exit 9
printf '17\t%s\n' "$3"
`)
	build := filepath.Join(home, "zerulean-build")
	writeCleanFixture(t, filepath.Join(build, "main", "binario"), "binario")
	doc := filepath.Join(home, ".cache", "zerulean", "rustdoc", "core.json")
	writeCleanFixture(t, doc, "documentación")
	assertCleanWaits(t, &Runner{Kind: "lima", VM: "prueba"}, "", build, 17)
	if _, err := os.Stat(doc); err != nil {
		t.Fatalf("se borró la documentación de Lima: %v", err)
	}
	if size, err := CleanBuilds(); err != nil || size != 0 {
		t.Fatalf("segunda limpieza de Lima: %d, %v", size, err)
	}
}

// El flock falso conserva un candado real mientras ejecuta el script de Lima.
func TestRunnerCleanFlockCommand(t *testing.T) {
	index := slices.Index(os.Args, "--")
	if os.Getenv("ZERULEAN_CLEAN_TEST_BINARY") == "" || index < 0 {
		return
	}
	args := os.Args[index+1:]
	if len(args) < 3 || args[0] != "-x" && args[0] != "-s" {
		t.Fatalf("flock: %v", args)
	}
	unlock, err := lockBuildFile(args[1], args[0] == "-x")
	if err != nil {
		t.Fatal(err)
	}
	cmd := exec.Command(args[2], args[3:]...)
	cmd.Stdin, cmd.Stdout, cmd.Stderr = os.Stdin, os.Stdout, os.Stderr
	err = cmd.Run()
	unlock()
	if err != nil {
		t.Fatal(err)
	}
	os.Exit(0)
}

func assertCleanWaits(t *testing.T, runner *Runner, entry, build string, want int64) {
	t.Helper()
	unlock, err := runner.lockBuild(entry)
	if err != nil {
		t.Fatal(err)
	}
	release := sync.OnceFunc(unlock)
	defer release()
	type result struct {
		bytes int64
		err   error
	}
	done := make(chan result, 1)
	go func() {
		size, err := CleanBuilds()
		done <- result{size, err}
	}()
	select {
	case result := <-done:
		t.Fatalf("clean acabó antes de la compilación: %+v", result)
	case <-time.After(100 * time.Millisecond):
	}
	if _, err := os.Stat(build); err != nil {
		t.Fatalf("clean borró una compilación activa: %v", err)
	}
	release()
	select {
	case result := <-done:
		if result.err != nil || result.bytes != want {
			t.Fatalf("limpieza tras soltar el candado: %+v, esperaba %d bytes", result, want)
		}
	case <-time.After(5 * time.Second):
		t.Fatal("clean siguió esperando con el candado libre")
	}
	assertBuildCacheRemoved(t, build)
}

func writeCleanFixture(t *testing.T, path, data string) {
	t.Helper()
	if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(path, []byte(data), 0o644); err != nil {
		t.Fatal(err)
	}
}

func assertBuildCacheRemoved(t *testing.T, root string) {
	t.Helper()
	if _, err := os.Lstat(root); !errors.Is(err, fs.ErrNotExist) {
		t.Fatalf("la caché sigue en %s: %v", root, err)
	}
}
