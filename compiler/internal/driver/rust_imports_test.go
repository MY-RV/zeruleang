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
				t.Fatalf("generated Rust differs from %s", path)
			}
		})
	}
}

func TestRustAdapterWebEmit(t *testing.T) {
	code, err := CompileWithOptions(filepath.Join(rustFixtures, "axum", "main.zr"), Options{readRustdoc: fixtureDoc})
	if err != nil {
		t.Fatal(err)
	}
	if strings.Count(code, ".route(")+strings.Count(code, "::route(") != 2 {
		t.Fatalf("expected two calls to route")
	}
	for _, want := range []string{"#![forbid(unsafe_code)]", "::axum::Router::new(", "::axum::routing::get(", "::tokio::net::TcpListener::bind(", "::axum::serve(", "fn first(", "fn second(", ".enable_all()"} {
		if !strings.Contains(code, want) {
			t.Errorf("missing %q in the generated server", want)
		}
	}
}

func TestRustAdapterRuntimeAndImports(t *testing.T) {
	entry := filepath.Join(rustFixtures, "tokio", "main.zr")
	_, err := CompileWithOptions(entry, Options{readRustdoc: fixtureDoc, Runtime: "std"})
	if err == nil || !strings.Contains(err.Error(), "needs runtime.use tokio") {
		t.Fatalf("runtime std: %v", err)
	}

	calls := 0
	read := func(pkg string) ([]byte, error) { calls++; return fixtureDoc(pkg) }
	code, err := CompileSourceWithOptions(entry, `import { yield_now as uno } from "rust:tokio/task"
import { yield_now as dos } from "rust:tokio/task"
main(){ uno(); dos() }`, Options{readRustdoc: read})
	if err != nil || calls != 1 || strings.Count(code, "async fn yield_now(") != 1 {
		t.Fatalf("duplicate import: %d reads, error %v, code %s", calls, err, code)
	}

	cfg, err := readConfig(filepath.Join(rustFixtures, "axum", "main.zr"))
	if err != nil {
		t.Fatal(err)
	}
	manifest := cfg.manifest("main", manifestNeeds{tokio: true})
	for _, part := range []string{`"axum" = "0.8"`, `"tokio" = { version = "1", features = ["net", "rt-multi-thread"] }`} {
		if !strings.Contains(manifest, part) {
			t.Errorf("missing %s in %s", part, manifest)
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
			cleanBuilds(t)
			binary, err := Build(filepath.Join(rustFixtures, tc.pkg, "main.zr"), false)
			if err != nil {
				t.Fatal(err)
			}
			ctx, cancel := context.WithTimeout(context.Background(), 15*time.Second)
			defer cancel()
			out, err := runner.ExecCmd(ctx, nil, binary).Output()
			if err != nil || string(out) != tc.want {
				t.Fatalf("output %q, error %v", out, err)
			}
		})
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
	if !strings.Contains(cfg.manifest("main", manifestNeeds{}), `"strsim" = "0.11"`) {
		t.Fatal("local package crate is missing from Cargo.toml")
	}
	_, err = CompileSourceWithOptions(path, "import { jaro } from \"rust:strsim\"\n"+src, Options{readRustdoc: fixtureDoc})
	if err == nil || !strings.Contains(err.Error(), "declare the crate") {
		t.Fatalf("import without a local declaration: %v", err)
	}
}

// Use the same ill-typed nested call for rustc's real diagnostic and the Go-only
// source-map regression. Only the latter supplies a synthetic cargo message.
func invalidHandler(t *testing.T) (string, int) {
	t.Helper()
	entry := filepath.Join(rustFixtures, "axum", "invalid.zr")
	src, err := os.ReadFile(entry)
	if err != nil {
		t.Fatal(err)
	}
	code := string(src)
	pos := strings.Index(code, "get(12345)")
	if pos < 0 {
		t.Fatal("missing invalid call")
	}
	return entry, 1 + strings.Count(code[:pos], "\n")
}

func checkHandlerError(t *testing.T, err error, entry string, line int) {
	t.Helper()
	src, readErr := os.ReadFile(entry)
	if readErr != nil {
		t.Fatal(readErr)
	}
	column := 1 + strings.Index(strings.Split(string(src), "\n")[line-1], "get(12345)")
	var d *Diagnostics
	if !errors.As(err, &d) || !strings.Contains(d.Text, fmt.Sprintf("%s:%d:%d:", entry, line, column)) || !strings.Contains(d.Text, "axum::routing::get does not accept this function") {
		t.Fatalf("diagnostic has the wrong location or function: %v", err)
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
		t.Fatal("missing invalid argument")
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
	if !strings.Contains(diagnostic.Error(), "argument does not satisfy `i32: Handler<_, _>`") {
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
