package driver

import (
	"bytes"
	"context"
	"errors"
	"maps"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"
	"time"
)

const projectExamples = "../../../examples/projects"

// Cada nombre[.caso].out en test/ registra una prueba de nombre.zr.
// Un programa puede tener cero o más casos y se compila una sola vez.
func TestExamples(t *testing.T) {
	const examples = "../../../examples"
	files, err := filepath.Glob(filepath.Join(examples, "*", "test", "*"))
	if err != nil {
		t.Fatal(err)
	}
	cases := make(map[string][]string)
	for _, file := range files {
		ext := filepath.Ext(file)
		base := strings.TrimSuffix(file, ext)
		switch ext {
		case ".in":
			if _, err := os.Stat(base + ".out"); err != nil {
				t.Errorf("input is missing expected output: %v", err)
			}
		case ".out":
			name, _, _ := strings.Cut(filepath.Base(base), ".")
			source := filepath.Join(filepath.Dir(filepath.Dir(file)), name+".zr")
			cases[source] = append(cases[source], base)
		}
	}
	if len(cases) == 0 {
		t.Fatal("no example cases found")
	}
	for _, source := range slices.Sorted(maps.Keys(cases)) {
		t.Run(strings.TrimPrefix(source, examples+"/"), func(t *testing.T) {
			runner := mustRunner(t)
			cleanBuilds(t)
			bin, err := BuildWithOptions(source, false, Options{Warnings: func(w string) { t.Error(w) }})
			if err != nil {
				t.Fatal(err)
			}
			for _, base := range cases[source] {
				_, name, named := strings.Cut(filepath.Base(base), ".")
				if !named {
					name = "default"
				}
				t.Run(name, func(t *testing.T) {
					want, err := os.ReadFile(base + ".out")
					if err != nil {
						t.Fatal(err)
					}
					input, err := os.ReadFile(base + ".in")
					if err != nil && !errors.Is(err, os.ErrNotExist) {
						t.Fatal(err)
					}
					ctx, cancel := context.WithTimeout(context.Background(), 20*time.Second)
					defer cancel()
					cmd := runner.ExecCmd(ctx, nil, bin)
					cmd.Stdin = bytes.NewReader(input)
					var stdout, stderr bytes.Buffer
					cmd.Stdout, cmd.Stderr = &stdout, &stderr
					if err := cmd.Run(); err != nil {
						t.Fatalf("%v: %s", err, &stderr)
					}
					if !bytes.Equal(stdout.Bytes(), want) || stderr.Len() != 0 {
						t.Errorf("stdout=%q, stderr=%q, expected stdout=%q", stdout.Bytes(), stderr.Bytes(), want)
					}
				})
			}
		})
	}
}

// The filesystem example uses paths relative to its working directory so each
// run can check both success and a missing file in a fresh directory in Lima.
func TestExamplesAsync(t *testing.T) {
	runner, err := rustRunner()
	if err != nil {
		t.Skip(err)
	}
	for _, tc := range []struct{ name, output string }{
		{"async-fs", "hello from a file\ntrue\n"},
		{"async-sleep", "fast medium slow\nb won\n"},
		{"async-http", "the client received: hello from zerulean\n"},
	} {
		t.Run(tc.name, func(t *testing.T) {
			cleanBuilds(t)
			binary, err := Build(filepath.Join(projectExamples, tc.name, "main.zr"), false)
			if err != nil {
				t.Fatal(err)
			}
			const script = `set -eu
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
cd "$work"
exec_with_limit() { if [ -x /usr/bin/timeout ]; then /usr/bin/timeout --kill-after=2 20 "$@"; else "$@"; fi; }
exec_with_limit "$1"`
			ctx, cancel := context.WithTimeout(context.Background(), 30*time.Second)
			defer cancel()
			cmd := runner.ExecCmd(ctx, []string{"NO_PROXY=127.0.0.1", "no_proxy=127.0.0.1"}, "/bin/bash", "-c", script, "test-async", binary)
			out, err := cmd.Output()
			if err != nil {
				t.Fatalf("running %s: %s (stdout %q)", tc.name, commandError(err), out)
			}
			if string(out) != tc.output {
				t.Errorf("output %q, expected %q", out, tc.output)
			}
		})
	}
}

func TestExamplesWeb(t *testing.T) {
	runner, err := rustRunner()
	if err != nil {
		t.Skip(err)
	}
	binary, err := Build(filepath.Join(projectExamples, "web", "main.zr"), false)
	if err != nil {
		t.Fatal(err)
	}
	// Run both sides in Lima. The shell owns and reaps this specific server even
	// on assertion failures. Do not talk to another instance on the demo port.
	script := `set -eu
if (echo > /dev/tcp/127.0.0.1/3000) 2>/dev/null; then
    echo "port 3000 is already in use in Lima" >&2; exit 1
fi
"$1" &
server=$!
trap 'kill "$server" 2>/dev/null || true; wait "$server" 2>/dev/null || true' EXIT
for ((i=0; i<100; i++)); do
    kill -0 "$server"
    if curl -fsS --noproxy '*' --max-time 1 -o /dev/null http://127.0.0.1:3000/hello 2>/dev/null; then break; fi
    sleep 0.1
done
check() {
    local got
    got=$(curl -sS --noproxy '*' --max-time 2 -w '#%{http_code}' "http://127.0.0.1:3000$1")
    [[ "$got" == "$2" ]] || { echo "GET $1: got [$got]; expected [$2]" >&2; exit 1; }
}
check /hello 'hello from zerulean#200'
check /time "it's 12 o'clock#200"
kill -0 "$server"`
	ctx, cancel := context.WithTimeout(context.Background(), 30*time.Second)
	defer cancel()
	if out, err := runner.ExecCmd(ctx, nil, "/bin/bash", "-c", `if [ -x /usr/bin/timeout ]; then exec /usr/bin/timeout --kill-after=2 20 /bin/bash -c "$@"; fi; exec /bin/bash -c "$@"`, "limit", script, "test-web", binary).CombinedOutput(); err != nil {
		t.Fatalf("servidor web: %v\n%s", err, out)
	}
}
