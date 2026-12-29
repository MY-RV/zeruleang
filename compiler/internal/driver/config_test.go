package driver

import (
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/my-rv/zeruleang/internal/syntax"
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
	for _, member := range []string{"lib", "tools/cli"} {
		if err := os.MkdirAll(filepath.Join(dir, member), 0755); err != nil {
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
	manifest := cfg.manifest("main", manifestNeeds{})
	for _, want := range []string{`name = "demo"`, "[profile.dev]\noverflow-checks = true", "[profile.release]\noverflow-checks = false"} {
		if !strings.Contains(manifest, want) {
			t.Fatalf("manifest missing %q:\n%s", want, manifest)
		}
	}
	if strings.Contains(manifest, "[dependencies]") {
		t.Fatalf("std added Cargo dependencies:\n%s", manifest)
	}
	manifest = cfg.manifest("main", manifestNeeds{tokio: true})
	if !strings.Contains(manifest, `"tokio" = { version = "1", features = ["rt-multi-thread"] }`) || strings.Contains(manifest, "local") {
		t.Fatalf("unexpected Cargo dependencies:\n%s", manifest)
	}
	for _, tt := range []struct{ source, want string }{
		{"name: demo\nname: repeated\n", "already defined"},
		{"unknown: key\n", `opción desconocida "unknown"`},
		{"members: [tools/missing]", `el miembro "tools/missing" no existe`},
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
		{"rust: { x: { version: \"1\", default-features: 'false' } }", "default-features necesita true o false"},
		{"rust: { x: { version: \"1\", optional: 1 } }", "optional necesita true o false"},
		{"rust: { x: { version: \"1\", default-features: true, default-features: false } }", "campo repetido"},
		{"rust: { zrrt: \"1\" }", "zrrt es interno del compilador"},
		{"rust: { asmbridge: \"1\" }", "asmbridge es interno del compilador"},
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

func TestZrrtManifest(t *testing.T) {
	opts := &projectConfig{Rust: map[string]crateDependency{"strsim": {Version: "0.11"}}}
	for _, tc := range []struct {
		name  string
		needs manifestNeeds
		want  string
	}{
		{"sin runtime", manifestNeeds{}, ""},
		{"std", manifestNeeds{zrrt: true}, `zrrt = { path = "zrrt" }`},
		{"Tokio por otro uso", manifestNeeds{tokio: true, zrrt: true}, `zrrt = { path = "zrrt" }`},
		{"async con Tokio", manifestNeeds{tokio: true, zrrt: true, zrrtTokio: true}, `zrrt = { path = "zrrt", features = ["tokio"] }`},
	} {
		t.Run(tc.name, func(t *testing.T) {
			manifest := opts.manifest("main", tc.needs)
			if strings.Count(manifest, "[dependencies]\n") != 1 || !strings.Contains(manifest, `"strsim" = "0.11"`+"\n") {
				t.Fatalf("dependencias existentes alteradas:\n%s", manifest)
			}
			var got string
			for line := range strings.Lines(manifest) {
				if strings.HasPrefix(line, "zrrt = ") {
					got += strings.TrimSuffix(line, "\n")
				}
			}
			if got != tc.want {
				t.Fatalf("zrrt: esperado %q, llegó %q", tc.want, got)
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

func TestCargoDependencyOptions(t *testing.T) {
	dir := t.TempDir()
	const configSource = `rust:
  reqwest: { version: "0.12", default-features: false, features: [rustls-tls] }
`
	if err := os.WriteFile(filepath.Join(dir, "zerulean.comp"), []byte(configSource), 0644); err != nil {
		t.Fatal(err)
	}
	cfg, err := readConfig(filepath.Join(dir, "main.zr"))
	if err != nil {
		t.Fatal(err)
	}
	const want = `"reqwest" = { version = "0.12", default-features = false, features = ["rustls-tls"] }`
	if manifest := cfg.manifest("main", manifestNeeds{tokio: true}); !strings.Contains(manifest, want) {
		t.Fatalf("reqwest no conserva las opciones de zerulean.comp:\n%s", manifest)
	}

	yes, no := true, false
	first := &projectConfig{Rust: map[string]crateDependency{
		"my-crate": {Version: "1", DefaultFeatures: &no, Optional: &yes, Features: []string{"z"}},
		"tokio":    {Version: "1", Optional: &yes},
	}}
	var imports crateImports
	if err := imports.addConfig(first); err != nil {
		t.Fatal(err)
	}
	config := &projectConfig{Rust: imports.deps}
	if config.adapterNeedsTokio("") || strings.Contains(config.manifest("demo", manifestNeeds{}), "[features]") {
		t.Fatal("se activó una dependencia opcional sin importación")
	}
	if !strings.Contains(config.manifest("demo", manifestNeeds{tokio: true}), `default = ["dep:tokio"]`) {
		t.Fatal("el runtime necesita activar su dependencia opcional")
	}
	if err := imports.add("lib.zr", first, &syntax.ImportDecl{Path: "rust:my_crate"}); err != nil {
		t.Fatal(err)
	}
	second := &projectConfig{Rust: map[string]crateDependency{
		"my-crate": {Version: "1", DefaultFeatures: &yes, Optional: &yes, Features: []string{"a"}},
	}}
	if err := imports.addConfig(second); err != nil {
		t.Fatal(err)
	}
	manifest := config.manifest("demo", manifestNeeds{})
	if !strings.Contains(manifest, `"my-crate" = { version = "1", default-features = true, features = ["a", "z"], optional = true }`) ||
		!strings.Contains(manifest, `default = ["dep:my-crate"]`) {
		t.Fatalf("la importación debe activar el crate con las features de ambos paquetes:\n%s", manifest)
	}
	required := &projectConfig{Rust: map[string]crateDependency{"my-crate": {Version: "1"}}}
	if err := imports.addConfig(required); err != nil {
		t.Fatal(err)
	}
	manifest = config.manifest("demo", manifestNeeds{})
	if !strings.Contains(manifest, `"my-crate" = { version = "1", features = ["a", "z"] }`) || strings.Contains(manifest, "[features]") {
		t.Fatalf("la forma corta de Cargo activa los defaults y pide una dependencia obligatoria:\n%s", manifest)
	}
}

func TestDefaultRuntime(t *testing.T) {
	for _, tc := range []struct{ name, use, crate, want string }{
		{"sin configurar", "", "", "std"},
		{"pedido en el proyecto", "tokio", "", "tokio"},
		{"con un crate de Rust", "", "axum", ""},
		{"con un crate y motor propio", "std", "axum", "std"},
	} {
		cfg := projectConfig{}
		cfg.Runtime.Use = tc.use
		if tc.crate != "" {
			cfg.Rust = map[string]crateDependency{tc.crate: {Version: "1"}}
		}
		if got := cfg.runtime(); got != tc.want {
			t.Errorf("%s: %q, esperaba %q", tc.name, got, tc.want)
		}
	}
}
