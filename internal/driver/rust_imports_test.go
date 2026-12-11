package driver

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"
)

const rustFixtures = "testdata/rust"

func fixtureDoc(pkg string) ([]byte, error) {
	return os.ReadFile(filepath.Join(rustFixtures, pkg+".json"))
}

// The JSON fixtures retain the requested items from the real format-61 documents,
// including the public re-exports of axum::serve and tokio::task::yield_now.
func TestRustAdapterGolden(t *testing.T) {
	for _, name := range []string{"strsim", "tokio"} {
		t.Run(name, func(t *testing.T) {
			dir := filepath.Join(rustFixtures, name)
			code, err := CompileWithOptions(filepath.Join(dir, "main.zr"), Options{readRustdoc: fixtureDoc})
			if err != nil {
				t.Fatal(err)
			}
			path := filepath.Join(dir, "main.rs")
			if *update {
				if err := os.WriteFile(path, []byte(code), 0644); err != nil {
					t.Fatal(err)
				}
				return
			}
			expected, err := os.ReadFile(path)
			if err != nil {
				t.Fatal(err)
			}
			if code != string(expected) {
				t.Fatalf("el Rust generado difiere de %s", path)
			}
		})
	}
}

func TestRustAdapterWebEmit(t *testing.T) {
	code, err := CompileWithOptions("../../examples/web/main.zr", Options{readRustdoc: fixtureDoc})
	if err != nil {
		t.Fatal(err)
	}
	if strings.Count(code, ".route(")+strings.Count(code, "::route(") != 2 {
		t.Fatalf("se esperaban dos llamadas a route")
	}
	for _, want := range []string{"#![forbid(unsafe_code)]", "::axum::Router::new(", "::axum::routing::get(", "::tokio::net::TcpListener::bind(", "::axum::serve(", "fn hola(", "fn hora(", ".enable_all()"} {
		if !strings.Contains(code, want) {
			t.Errorf("falta %q en el servidor generado", want)
		}
	}
}

func TestRustAdapterRuntimeAndImports(t *testing.T) {
	entry := filepath.Join(rustFixtures, "tokio", "main.zr")
	_, err := CompileWithOptions(entry, Options{readRustdoc: fixtureDoc, Runtime: "std"})
	if err == nil || !strings.Contains(err.Error(), "necesita runtime.use tokio") {
		t.Fatalf("runtime std: %v", err)
	}

	calls := 0
	read := func(pkg string) ([]byte, error) { calls++; return fixtureDoc(pkg) }
	code, err := CompileSourceWithOptions(entry, `import { yield_now as uno } from "rust:tokio/task"
import { yield_now as dos } from "rust:tokio/task"
main(){ uno(); dos() }`, Options{readRustdoc: read})
	if err != nil || calls != 1 || strings.Count(code, "async fn yield_now(") != 1 {
		t.Fatalf("import repetido: lecturas %d, error %v, código %s", calls, err, code)
	}

	cfg, err := readConfig("../../examples/web/main.zr")
	if err != nil {
		t.Fatal(err)
	}
	manifest := cfg.manifest("main", true)
	for _, part := range []string{`"axum" = "0.8"`, `"tokio" = { version = "1", features = ["net", "rt-multi-thread"] }`} {
		if !strings.Contains(manifest, part) {
			t.Errorf("falta %s en %s", part, manifest)
		}
	}
}

func TestRustAdapterRunCrates(t *testing.T) {
	runner, err := rustRunner()
	if err != nil {
		t.Skip(err)
	}
	for _, tc := range []struct{ pkg, want string }{{"strsim", "1\n"}, {"tokio", "listo\n"}} {
		t.Run(tc.pkg, func(t *testing.T) {
			binary, err := Build(filepath.Join(rustFixtures, tc.pkg, "main.zr"), false)
			if err != nil {
				t.Fatal(err)
			}
			ctx, cancel := context.WithTimeout(context.Background(), 15*time.Second)
			defer cancel()
			out, err := runner.ExecCmd(ctx, nil, binary).Output()
			if err != nil || string(out) != tc.want {
				t.Fatalf("salida %q, error %v", out, err)
			}
		})
	}
}

// The filesystem example uses paths relative to its working directory so each
// run can check both success and a missing file in a fresh directory in Lima.
func TestRustAdapterAsyncExamples(t *testing.T) {
	runner, err := rustRunner()
	if err != nil {
		t.Skip(err)
	}
	for _, tc := range []struct{ name, output string }{
		{"async-fs", "hola desde un archivo\ntrue\n"},
		{"async-sleep", "rápida media lenta\nganó b\n"},
		{"async-http", "el cliente recibió: hola desde zerulean\n"},
	} {
		t.Run(tc.name, func(t *testing.T) {
			binary, err := Build(filepath.Join("..", "..", "examples", tc.name, "main.zr"), false)
			if err != nil {
				t.Fatal(err)
			}
			const script = `set -eu
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
cd "$work"
/usr/bin/timeout --kill-after=2 20 "$1"`
			ctx, cancel := context.WithTimeout(context.Background(), 30*time.Second)
			defer cancel()
			cmd := runner.ExecCmd(ctx, []string{"NO_PROXY=127.0.0.1", "no_proxy=127.0.0.1"}, "/bin/bash", "-c", script, "test-async", binary)
			out, err := cmd.Output()
			if err != nil {
				t.Fatalf("ejecución de %s: %s (stdout %q)", tc.name, commandError(err), out)
			}
			if string(out) != tc.output {
				t.Errorf("salida %q, se esperaba %q", out, tc.output)
			}
		})
	}
}

func TestRustAdapterWeb(t *testing.T) {
	runner, err := rustRunner()
	if err != nil {
		t.Skip(err)
	}
	binary, err := Build("../../examples/web/main.zr", false)
	if err != nil {
		t.Fatal(err)
	}
	// Run both sides in Lima. The shell owns and reaps this specific server even
	// on assertion failures. Do not talk to another instance on the demo port.
	script := `set -eu
if (echo > /dev/tcp/127.0.0.1/3000) 2>/dev/null; then
    echo "el puerto 3000 ya está en uso en Lima" >&2; exit 1
fi
"$1" &
server=$!
trap 'kill "$server" 2>/dev/null || true; wait "$server" 2>/dev/null || true' EXIT
for ((i=0; i<100; i++)); do
    kill -0 "$server"
    if curl -fsS --noproxy '*' --max-time 1 -o /dev/null http://127.0.0.1:3000/hola 2>/dev/null; then break; fi
    sleep 0.1
done
check() {
    local got
    got=$(curl -sS --noproxy '*' --max-time 2 -w '#%{http_code}' "http://127.0.0.1:3000$1")
    [[ "$got" == "$2" ]] || { echo "GET $1: respuesta [$got]; se esperaba [$2]" >&2; exit 1; }
}
check /hola 'hola desde zerulean#200'
check /hora 'son las 12#200'
kill -0 "$server"`
	ctx, cancel := context.WithTimeout(context.Background(), 30*time.Second)
	defer cancel()
	if out, err := runner.ExecCmd(ctx, nil, "/usr/bin/timeout", "--kill-after=2", "20", "/bin/bash", "-c", script, "test-web", binary).CombinedOutput(); err != nil {
		t.Fatalf("servidor web: %v\n%s", err, out)
	}
}

// A local zerulean dependency can own a crate. Its declaration contributes to Cargo's
// manifest without making that crate directly importable by the root package.
func TestRustAdapterPackageScope(t *testing.T) {
	dir := t.TempDir()
	if err := os.Mkdir(filepath.Join(dir, "lib"), 0755); err != nil {
		t.Fatal(err)
	}
	for path, src := range map[string]string{
		"zerulean.comp":     "deps:\n  library: ./lib\n",
		"lib/zerulean.comp": "rust:\n  strsim: \"0.11\"\n",
		"lib/lib.zr":        "import { jaro } from \"rust:strsim\"\npub score(): f64 => jaro(\"a\", \"a\")",
	} {
		if err := os.WriteFile(filepath.Join(dir, path), []byte(src), 0644); err != nil {
			t.Fatal(err)
		}
	}
	path := filepath.Join(dir, "main.zr")
	src := "import { score } from \"library\"\nmain() { stdo.line(score()) }"
	cfg, err := readConfig(path)
	if err != nil {
		t.Fatal(err)
	}
	_, err = compileConfigured(path, src, Options{readRustdoc: fixtureDoc}, cfg)
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(cfg.manifest("main", false), `"strsim" = "0.11"`) {
		t.Fatal("falta el crate del paquete local en Cargo.toml")
	}
	_, err = CompileSourceWithOptions(path, "import { jaro } from \"rust:strsim\"\n"+src, Options{readRustdoc: fixtureDoc})
	if err == nil || !strings.Contains(err.Error(), "declara el crate") {
		t.Fatalf("import sin declaración local: %v", err)
	}
}

// Use the same ill-typed nested call for rustc's real diagnostic and the Go-only
// source-map regression. Only the latter supplies a synthetic cargo message.
func invalidHandler(t *testing.T) (string, int) {
	t.Helper()
	dir := sharedTempDir(t)
	entry := filepath.Join(dir, "main.zr")
	src, err := os.ReadFile("../../examples/web/main.zr")
	if err != nil {
		t.Fatal(err)
	}
	code := strings.Replace(string(src), "get(hola)", "get(12345)", 1)
	if err := os.WriteFile(entry, []byte(code), 0644); err != nil {
		t.Fatal(err)
	}
	manifest, err := os.ReadFile("../../examples/web/zerulean.comp")
	if err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(dir, "zerulean.comp"), manifest, 0644); err != nil {
		t.Fatal(err)
	}
	return entry, 1 + strings.Count(code[:strings.Index(code, "get(12345)")], "\n")
}

func checkHandlerError(t *testing.T, err error, entry string, line int) {
	t.Helper()
	src, readErr := os.ReadFile(entry)
	if readErr != nil {
		t.Fatal(readErr)
	}
	column := 1 + strings.Index(strings.Split(string(src), "\n")[line-1], "get(12345)")
	var d *Diagnostics
	if !errors.As(err, &d) || !strings.Contains(d.Text, fmt.Sprintf("%s:%d:%d:", entry, line, column)) || !strings.Contains(d.Text, "axum::routing::get no acepta esta función") {
		t.Fatalf("diagnóstico sin ubicación o función correctas: %v", err)
	}
}

func TestRustAdapterCallSite(t *testing.T) {
	entry, line := invalidHandler(t)
	src, err := os.ReadFile(entry)
	if err != nil {
		t.Fatal(err)
	}
	art, err := compileSource(entry, string(src), Options{readRustdoc: fixtureDoc})
	if err != nil {
		checkHandlerError(t, err, entry, line)
		return
	}
	pos := strings.Index(art.Code, "12345")
	if pos < 0 {
		t.Fatal("falta el argumento inválido")
	}
	msg := rustMessage{
		Level: "error", Code: &struct{ Code string }{"E0277"},
		Message: "the trait bound `i32: Handler<_, _>` is not satisfied",
		Spans:   []rustSpan{{File: "src/main.rs", Start: pos, End: pos + 5, Primary: true}},
	}
	record, err := json.Marshal(map[string]any{"reason": "compiler-message", "message": msg})
	if err != nil {
		t.Fatal(err)
	}
	diagnostic := rustBuildError(record, "", art, errors.New("cargo"))
	checkHandlerError(t, diagnostic, entry, line)
	if !strings.Contains(diagnostic.Error(), "el argumento no cumple `i32: Handler<_, _>`") {
		t.Fatal(diagnostic)
	}
}

func TestRustAdapterRejectInvalidHandler(t *testing.T) {
	if _, err := rustRunner(); err != nil {
		t.Skip(err)
	}
	entry, line := invalidHandler(t)
	checkHandlerError(t, CheckWithOptions(entry, Options{}), entry, line)
}
