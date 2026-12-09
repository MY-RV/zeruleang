package driver

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestProjectConfig(t *testing.T) {
	dir := t.TempDir()
	entry := filepath.Join(dir, "src", "nested", "main.zr")
	if err := os.MkdirAll(filepath.Dir(entry), 0755); err != nil {
		t.Fatal(err)
	}
	path := filepath.Join(dir, "zerulean.comp")
	write := func(src string) {
		t.Helper()
		if err := os.WriteFile(path, []byte(src), 0644); err != nil {
			t.Fatal(err)
		}
	}
	write("name: demo\ndeps:\n  rust:semver: \"1\"\nruntime:\n  use: std\nchecks:\n  overflow: unchecked\n  orphanTasks: error\n")
	cfg, err := readConfig(entry)
	if err != nil {
		t.Fatal(err)
	}
	if cfg.Name != "demo" || cfg.Runtime.Use != "std" || cfg.Deps["rust:semver"].Version != "1" || cfg.path != path {
		t.Fatalf("config: %#v", cfg)
	}
	manifest := cfg.manifest("main", false, false)
	for _, want := range []string{`name = "demo"`, `"semver" = "1"`, "[profile.dev]\noverflow-checks = false", "[profile.release]\noverflow-checks = false"} {
		if !strings.Contains(manifest, want) {
			t.Fatalf("manifest missing %q:\n%s", want, manifest)
		}
	}
	if strings.Contains(manifest, "tokio") {
		t.Fatal("std added tokio")
	}
	for _, tt := range []struct{ source, want string }{
		{"name: demo\nname: repeated\n", "already defined"},
		{"unknown: key\n", "field unknown"},
		{"runtime:\n  use: other\n", "runtime.use"},
		{"runtime:\n  use: std\n  typo: x\n", "field typo"},
		{"deps:\n  rust:semver: 1\n", "entre comillas"},
		{"deps:\n  rust:semver: true\n", "entre comillas"},
		{"deps:\n  rust:semver: \"\"\n", "dependencia inválida"},
		{"deps:\n  local: latest\n", "dependencia local inválida"},
		{"deps:\n  rust:reqwest: {version: \"0.12\", typo: x}\n", "campo desconocido"},
		{"deps:\n  rust:reqwest: {version: \"0.12\", version: \"0.11\"}\n", "already defined"},
		{"deps:\n  rust:reqwest: {version: \"0.12\", features: stream}\n", "features necesita"},
		{"deps:\n  rust:reqwest: {version: \"0.12\", features: [1]}\n", "features necesita"},
		{"deps:\n  rust:reqwest: {version: \"0.12\", default-features: \"false\"}\n", "default-features necesita"},
		{"deps:\n  local: {version: \"1\"}\n", "dependencia local inválida"},
		{"checks:\n  missing: x\n", "check desconocido"},
		{"checks:\n  overflow: wrong\n", "checked | unchecked"},
		{"checks:\n  implicitClone: wrong\n", "warning | error"},
		{"checks:\n  implicitClone: error\n", ""},
		{"checks:\n  implicitClone: warning\n", ""},
		{"checks:\n  dynamicDispatch: warn\n", "todavía no: checks.dynamicDispatch"},
		{"checks:\n  extraGroupFields: ignore\n", "todavía no: checks.extraGroupFields"},
		{"checks:\n  orphanTasks: stop\n", "todavía no: checks.orphanTasks"},
		{"checks:\n  limitations: stop-in-dev\n", "todavía no: checks.limitations"},
		{"name: one\n---\nname: two\n", "un solo documento"},
	} {
		name := tt.want
		if name == "" {
			name = strings.TrimSpace(tt.source)
		}
		t.Run(name, func(t *testing.T) {
			write(tt.source)
			_, err := readConfig(entry)
			if tt.want == "" {
				if err != nil {
					t.Fatalf("config válida rechazada: %v", err)
				}
				return
			}
			if err == nil || !strings.Contains(err.Error(), tt.want) {
				t.Fatalf("wanted %q, got %v", tt.want, err)
			}
		})
	}
}
func TestConfigRuntimeAndWarnings(t *testing.T) {
	dir := t.TempDir()
	entry := filepath.Join(dir, "main.zr")
	config := filepath.Join(dir, "zerulean.comp")
	source := "main() { task := async { stdo.line(1) } }"
	if err := os.WriteFile(config, []byte("runtime:\n  use: std\nchecks:\n  orphanTasks: error\n"), 0644); err != nil {
		t.Fatal(err)
	}
	_, err := CompileSource(entry, source)
	if err == nil || !strings.Contains(err.Error(), "error: tarea huérfana") {
		t.Fatalf("warning not promoted: %v", err)
	}
	if err := os.WriteFile(config, []byte("runtime:\n  use: std\n"), 0644); err != nil {
		t.Fatal(err)
	}
	code, err := CompileSource(entry, "main() { task := async { stdo.line(1) }; task.wait() }")
	if err != nil {
		t.Fatal(err)
	}
	if strings.Contains(code, "tokio::") {
		t.Fatal("runtime.use std ignored")
	}
	code, err = CompileSourceWithOptions(entry, "main() { task := async { stdo.line(1) }; task.wait() }", Options{Runtime: "tokio"})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(code, "tokio::") {
		t.Fatal("explicit runtime option did not override config")
	}
}

func TestDependencyFeatures(t *testing.T) {
	dir := t.TempDir()
	path := filepath.Join(dir, "zerulean.comp")
	source := `deps:
  rust:reqwest: { version: "0.12", features: [rustls-tls, stream], default-features: false }
  rust:tokio: { version: "1", features: [net, rt], default-features: false }
  local: ../local
`
	if err := os.WriteFile(path, []byte(source), 0644); err != nil {
		t.Fatal(err)
	}
	cfg, err := readConfig(filepath.Join(dir, "main.zr"))
	if err != nil {
		t.Fatal(err)
	}
	manifest := cfg.manifest("main", true, true)
	for _, want := range []string{`"reqwest" = { version = "0.12", features = ["rustls-tls", "stream"], default-features = false }`, `"tokio" = { version = "1", features = ["net", "rt", "sync"], default-features = false }`} {
		if !strings.Contains(manifest, want) {
			t.Fatalf("missing %s:\n%s", want, manifest)
		}
	}
	if strings.Contains(manifest, "local") {
		t.Fatal("zerulean package leaked to Cargo dependencies")
	}
}
