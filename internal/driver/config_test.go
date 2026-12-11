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
	write("name: demo\nmembers: [lib, tools/cli]\ndeps:\n  local: ../local\nruntime:\n  use: std\n")
	cfg, err := readConfig(entry)
	if err != nil {
		t.Fatal(err)
	}
	if cfg.Name != "demo" || cfg.Runtime.Use != "std" || cfg.Deps["local"] != "../local" || cfg.path != path {
		t.Fatalf("config: %#v", cfg)
	}
	if len(cfg.Members) != 2 || cfg.Members[0] != "lib" || cfg.Members[1] != "tools/cli" {
		t.Fatalf("members: %v", cfg.Members)
	}
	manifest := cfg.manifest("main", false)
	for _, want := range []string{`name = "demo"`, "[profile.dev]\noverflow-checks = true", "[profile.release]\noverflow-checks = false"} {
		if !strings.Contains(manifest, want) {
			t.Fatalf("manifest missing %q:\n%s", want, manifest)
		}
	}
	if strings.Contains(manifest, "[dependencies]") {
		t.Fatalf("std added Cargo dependencies:\n%s", manifest)
	}
	manifest = cfg.manifest("main", true)
	if !strings.Contains(manifest, `"tokio" = { version = "1", features = ["rt-multi-thread"] }`) || strings.Contains(manifest, "local") {
		t.Fatalf("unexpected Cargo dependencies:\n%s", manifest)
	}
	for _, tt := range []struct{ source, want string }{
		{"name: demo\nname: repeated\n", "already defined"},
		{"unknown: key\n", `opción desconocida "unknown"`},
		{"members: lib\n", "members necesita una lista"},
		{"members: [false]\n", "cada miembro necesita una ruta de texto"},
		{"runtime:\n  use: other\n", "runtime.use"},
		{"runtime:\n  use: std\n  typo: x\n", `opción desconocida "runtime.typo"`},
		{"deps:\n  rust:semver: \"1\"\n", `dependencia local inválida "rust:semver"`},
		{"deps:\n  rust:reqwest: {version: \"0.12\", features: [stream]}\n", `dependencia local inválida "rust:reqwest"`},
		{"deps:\n  local: 1\n", "dependencia local inválida"},
		{"deps:\n  local: true\n", "dependencia local inválida"},
		{"deps:\n  local: \"\"\n", "dependencia local inválida"},
		{"deps:\n  local: latest\n", "dependencia local inválida"},
		{"deps:\n  local: {version: \"1\"}\n", "dependencia local inválida"},
		{"checks:\n  overflow: unchecked\n", `opción desconocida "checks"`},
		{"checks:\n  implicitClone: error\n", `opción desconocida "checks"`},
		{"checks:\n  dynamicDispatch: allow\n", `opción desconocida "checks"`},
		{"checks:\n  extraGroupFields: error\n", `opción desconocida "checks"`},
		{"checks:\n  orphanTasks: error\n", `opción desconocida "checks"`},
		{"checks:\n  limitations: stop\n", `opción desconocida "checks"`},
		{"name: one\n---\nname: two\n", "un solo documento"},
	} {
		t.Run(strings.TrimSpace(tt.source), func(t *testing.T) {
			write(tt.source)
			_, err := readConfig(entry)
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
	source := "main() { async { stdo.line(1) } }"
	if err := os.WriteFile(config, []byte("runtime:\n  use: std\n"), 0644); err != nil {
		t.Fatal(err)
	}
	var warnings string
	_, err := CompileSourceWithOptions(entry, source, Options{Warnings: func(text string) { warnings = text }})
	if err != nil || !strings.Contains(warnings, "warning: tarea huérfana") {
		t.Fatalf("warnings=%q, error=%v", warnings, err)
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
