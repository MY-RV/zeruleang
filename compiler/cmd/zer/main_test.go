package main

import (
	"bufio"
	"bytes"
	"context"
	"errors"
	"flag"
	"os"
	"os/exec"
	"path/filepath"
	"strconv"
	"strings"
	"testing"
	"time"
)

// Accept the repository-wide golden update command; this package has no goldens.
var _ = flag.Bool("update", false, "golden update compatibility")

func TestWarningsDoNotFailCommands(t *testing.T) {
	fakeLocalTools(t, "warning", "printf 'hello\\n'\n")
	path := filepath.Join(t.TempDir(), "warning.zr")
	if err := os.WriteFile(path, []byte("hello() { stdo.line(\"hello\") }\nmain() { t := async { hello() }; _ := t.wait() }\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	for _, command := range []string{"check", "emit", "build", "run"} {
		var stdout, stderr bytes.Buffer
		if code := run([]string{command, path}, &stdout, &stderr); code != 0 {
			t.Fatalf("%s: exit %d: %s", command, code, stderr.String())
		}
		warning := path + ":2:15: warning: unnecessary block; write async f(…)"
		if !strings.Contains(stderr.String(), warning) || strings.Count(stderr.String(), "warning:") != 1 || !strings.Contains(stderr.String(), "    main()") || !strings.Contains(stderr.String(), "^") {
			t.Fatalf("%s: incorrect warning: %s", command, stderr.String())
		}
		if command == "run" && stdout.String() != "hello\n" {
			t.Fatalf("stdout: %q", stdout.String())
		}
		if command == "build" {
			info, err := os.Stat(filepath.Join(filepath.Dir(path), "warning"))
			if err != nil || info.Mode().Perm()&0o111 == 0 {
				t.Fatalf("executable missing next to the source: %v", err)
			}
		}
	}
}

func fakeLocalTools(t *testing.T, name, program string) {
	t.Helper()
	dir := t.TempDir()
	t.Setenv("HOME", dir)
	t.Setenv("XDG_CACHE_HOME", dir)
	t.Setenv("PATH", dir)
	t.Setenv("ZERULEAN_RUNNER", "")
	t.Setenv("ZERULEAN_VENDOR", "")
	t.Setenv("RUSTC", "")
	script := `
set -eu
[ "$1" = build ]
profile=debug
for arg do
    [ "$arg" != --release ] || profile=release
done
bin="$CARGO_TARGET_DIR/$profile/` + name + `"
if [ ! -x "$bin" ]; then
    if [ "${ZERULEAN_TEST_SLOW:-}" = 1 ]; then /bin/sleep 2; fi
    /bin/mkdir -p "$CARGO_TARGET_DIR/$profile"
    /bin/cat > "$bin" <<'PROGRAMA'
#!/bin/sh
` + program + `PROGRAMA
    /bin/chmod +x "$bin"
fi
echo 'cargo internal output'
echo 'cargo internal diagnostic' >&2
`
	for name, contents := range map[string]string{
		"cargo": script,
		"rustc": "echo 'rustc 1.100.1 (local)'\n",
		"limactl": `
case "$1" in
  list) echo Running ;;
  shell) echo 'rustc 1.101.0 (lima)' ;;
  *) exit 1 ;;
esac
`,
	} {
		if err := os.WriteFile(filepath.Join(dir, name), []byte("#!/bin/sh\n"+contents), 0o755); err != nil {
			t.Fatal(err)
		}
	}
}

func TestLocalRunOutputAndExit(t *testing.T) {
	fakeLocalTools(t, "main", "printf '%s\\n' \"$1\"\nprintf 'error del programa\\n' >&2\nexit 7\n")
	t.Setenv("ZERULEAN_TEST_SLOW", "1")
	path := filepath.Join(t.TempDir(), "main.zr")
	if err := os.WriteFile(path, []byte("main() {}\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	for _, notice := range []string{"Building with Rust…\n", ""} {
		var stdout, stderr bytes.Buffer
		code := run([]string{"run", path, "one argument"}, &stdout, &stderr)
		if code != 7 || stdout.String() != "one argument\n" || stderr.String() != notice+"error del programa\n" {
			t.Fatalf("exit %d, stdout %q, stderr %q", code, stdout.String(), stderr.String())
		}
	}
}

func TestLocalRunInterrupt(t *testing.T) {
	if path := os.Getenv("ZERULEAN_TEST_INTERRUPT"); path != "" {
		os.Exit(run([]string{"run", path}, os.Stdout, os.Stderr))
	}
	fakeLocalTools(t, "main", "trap '' INT\necho $$\nexec /bin/sleep 30\n")
	path := filepath.Join(t.TempDir(), "main.zr")
	if err := os.WriteFile(path, []byte("main() {}\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()
	cmd := exec.CommandContext(ctx, os.Args[0], "-test.run=^TestLocalRunInterrupt$")
	cmd.Env = append(os.Environ(), "ZERULEAN_TEST_INTERRUPT="+path)
	stdout, err := cmd.StdoutPipe()
	if err != nil {
		t.Fatal(err)
	}
	cmd.Stderr = os.Stderr
	if err := cmd.Start(); err != nil {
		t.Fatal(err)
	}
	defer cmd.Process.Kill()
	line, err := bufio.NewReader(stdout).ReadString('\n')
	if err != nil {
		t.Fatal(err)
	}
	pid, err := strconv.Atoi(strings.TrimSpace(line))
	if err != nil {
		t.Fatal(err)
	}
	program, err := os.FindProcess(pid)
	if err != nil {
		t.Fatal(err)
	}
	defer program.Kill()
	if err := cmd.Process.Signal(os.Interrupt); err != nil {
		t.Fatal(err)
	}
	var exit *exec.ExitError
	if err := cmd.Wait(); !errors.As(err, &exit) || exit.ExitCode() != 130 {
		t.Fatalf("expected exit on Ctrl+C: %v", err)
	}
}

func TestRunnerVersion(t *testing.T) {
	fakeLocalTools(t, "main", "exit 0\n")
	t.Setenv("ZERULEAN_LIMA_VM", "prueba")
	for _, tc := range []struct{ force, rust, mode string }{
		{"", "rustc 1.100.1 (local)", "local"},
		{"lima", "rustc 1.101.0 (lima)", "Lima VM (prueba)"},
	} {
		t.Setenv("ZERULEAN_RUNNER", tc.force)
		var stdout, stderr bytes.Buffer
		want := "zer 0.1.0\nRust: " + tc.rust + "\nEnvironment: " + tc.mode + "\n"
		if code := run([]string{"version"}, &stdout, &stderr); code != 0 || stdout.String() != want || stderr.Len() > 0 {
			t.Fatalf("exit %d, stdout %q, stderr %q", code, stdout.String(), stderr.String())
		}
	}
}

func TestLocalCleanCommand(t *testing.T) {
	dir := t.TempDir()
	for _, name := range []string{"HOME", "XDG_CACHE_HOME", "LOCALAPPDATA", "PATH"} {
		t.Setenv(name, dir)
	}
	t.Setenv("ZERULEAN_RUNNER", "local")
	cache, err := os.UserCacheDir()
	if err != nil {
		t.Fatal(err)
	}
	build := filepath.Join(cache, "zerulean", "build")
	if err := os.MkdirAll(build, 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(build, "archivo"), []byte("binario"), 0o644); err != nil {
		t.Fatal(err)
	}
	var stdout, stderr bytes.Buffer
	if code := run([]string{"clean"}, &stdout, &stderr); code != 0 || stderr.Len() > 0 || !strings.Contains(stdout.String(), "Freed 0.0 MB") {
		t.Fatalf("exit %d, stdout %q, stderr %q", code, stdout.String(), stderr.String())
	}
	if _, err := os.Stat(build); !os.IsNotExist(err) {
		t.Fatalf("cache is still at %s: %v", build, err)
	}
}
func TestWarningsAndErrors(t *testing.T) {
	path := filepath.Join(t.TempDir(), "bad.zr")
	if err := os.WriteFile(path, []byte("work() {}\nmain() { t := async { work() }; _ := t.wait(); missing() }\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	var stdout, stderr bytes.Buffer
	if code := run([]string{"check", path}, &stdout, &stderr); code != 1 {
		t.Fatalf("exit %d", code)
	}
	if strings.Count(stderr.String(), "warning:") != 1 || !strings.Contains(stderr.String(), "error: function missing does not exist") {
		t.Fatal(stderr.String())
	}
}

// Un programa sin extensión no se compila: el ejecutable lo reemplazaría.
func TestBuildKeepsSource(t *testing.T) {
	path := filepath.Join(t.TempDir(), "program")
	source := []byte("main() {}\n")
	if err := os.WriteFile(path, source, 0o644); err != nil {
		t.Fatal(err)
	}
	var stdout, stderr bytes.Buffer
	if code := run([]string{"build", path}, &stdout, &stderr); code == 0 || !strings.Contains(stderr.String(), ".zr") {
		t.Fatalf("code=%d stderr=%q", code, stderr.String())
	}
	if data, err := os.ReadFile(path); err != nil || !bytes.Equal(data, source) {
		t.Fatalf("source changed: %q %v", data, err)
	}
}

func TestBuildDestination(t *testing.T) {
	for _, kind := range []string{"source", "plain", "executable", "symlink", "hardlink", "rebuild"} {
		t.Run(kind, func(t *testing.T) {
			name := "main"
			if kind == "source" {
				name = "main_zr"
			}
			fakeLocalTools(t, name, "exit 0\n")
			dst := filepath.Join(t.TempDir(), "main")
			if kind == "source" {
				dst += ".zr"
			}
			src := dst + ".zr"
			if err := os.WriteFile(src, []byte("main() {}\n"), 0644); err != nil {
				t.Fatal(err)
			}
			build := func() int {
				var stdout, stderr bytes.Buffer
				return run([]string{"build", src}, &stdout, &stderr)
			}
			var err error
			switch kind {
			case "symlink":
				err = os.Symlink(src, dst)
			case "hardlink":
				err = os.Link(src, dst)
			case "executable":
				err = os.WriteFile(dst, []byte("MZ, a note that starts like a Windows program and goes on for a while longer"), 0755)
			case "rebuild":
				// Sin permiso de ejecución y sin rastro en la caché, como tras zer clean.
				if err := os.WriteFile(dst, []byte("\x7fELF old"), 0644); err != nil {
					t.Fatal(err)
				}
				if build() != 0 {
					t.Fatal("rebuild failed")
				}
				info, err := os.Stat(dst)
				if err != nil || info.Mode().Perm()&0111 == 0 || isExecutable(dst) {
					t.Fatal("expected the new executable", err)
				}
				return
			default:
				err = os.WriteFile(dst, []byte("other"), 0644)
			}
			if err != nil {
				t.Fatal(err)
			}
			before, err := os.ReadFile(dst)
			if err != nil {
				t.Fatal(err)
			}
			code := build()
			after, err := os.ReadFile(dst)
			if code == 0 || err != nil || !bytes.Equal(before, after) {
				t.Fatalf("overwrote %s: %q, exit %d", kind, after, code)
			}
		})
	}
}

func TestExtraArguments(t *testing.T) {
	for _, cmd := range []string{"check", "emit", "build"} {
		var out, err bytes.Buffer
		if code := run([]string{cmd, "missing.zr", "other.zr"}, &out, &err); code != 2 || !strings.Contains(err.String(), "usage:") {
			t.Errorf("%s: exit %d: %s", cmd, code, err.String())
		}
	}
}
