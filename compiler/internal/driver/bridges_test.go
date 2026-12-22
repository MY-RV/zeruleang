package driver

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestAsmBridgeFixedArch(t *testing.T) {
	entry := filepath.Join(root, "memory", "asm_fixed_arch.zr")
	source, err := os.ReadFile(entry)
	if err != nil {
		t.Fatal(err)
	}
	out, err := compileSource(entry, string(source), Options{Runtime: "std"})
	if err != nil {
		t.Fatal(err)
	}
	if strings.Contains(out.Code, "match destino") {
		t.Fatalf("la variable fija dejó un match en ejecución:\n%s", out.Code)
	}
	bridge := out.Bridges["asmbridge"]
	for _, want := range []string{
		"#[cfg(target_arch = \"aarch64\")]\npub fn exec_0()",
		"#[cfg(target_arch = \"x86_64\")]\npub fn exec_1()",
	} {
		if !strings.Contains(bridge, want) {
			t.Errorf("falta %q en el puente:\n%s", want, bridge)
		}
	}
}

func TestAsmBridgeCargoProject(t *testing.T) {
	entry := filepath.Join(root, "memory", "asm.zr")
	source, err := os.ReadFile(entry)
	if err != nil {
		t.Fatal(err)
	}
	options := Options{Runtime: "std"}
	emission, err := compileSource(entry, string(source), options)
	if err != nil {
		t.Fatal(err)
	}
	bridge, ok := emission.Bridges["asmbridge"]
	if !ok || !strings.Contains(bridge, "asm!(") || strings.Contains(emission.Code, "asm!(") || !emission.NeedsZrrt {
		t.Fatalf("emisión sin separación entre el programa, zrrt y asmbridge")
	}
	cfg := &projectConfig{}
	toml := cfg.manifest("asm", manifestNeeds{zrrt: emission.NeedsZrrt, bridges: emission.Bridges})
	if !strings.Contains(toml, `"asmbridge" = { path = "asmbridge" }`) {
		t.Fatalf("falta la dependencia de ruta asmbridge:\n%s", toml)
	}
	runner, dir := &Runner{Kind: "local"}, t.TempDir()
	if err := writeCargoProject(runner, dir, toml, "", emission); err != nil {
		t.Fatal(err)
	}
	bridgeDir := filepath.Join(dir, "asmbridge")
	assertCargoFile(t, runner, filepath.Join(bridgeDir, "src", "lib.rs"), bridge)
	manifest, err := runner.ReadFile(filepath.Join(bridgeDir, "Cargo.toml"))
	if err != nil || !strings.Contains(string(manifest), `name = "asmbridge"`) {
		t.Fatalf("manifest del puente: %q (%v)", manifest, err)
	}
	if _, err := os.Stat(filepath.Join(dir, "zrrt", "src", "lib.rs")); err != nil {
		t.Fatal(err)
	}

	ordinary, err := compileSource(entry, "main() {}", options)
	if err != nil {
		t.Fatal(err)
	}
	toml = cfg.manifest("asm", manifestNeeds{bridges: ordinary.Bridges})
	if len(ordinary.Bridges) != 0 || strings.Contains(toml, "asmbridge") {
		t.Fatalf("un programa sin Asm recibió el puente:\n%s", toml)
	}
	if err := writeCargoProject(runner, dir, toml, "", ordinary); err != nil {
		t.Fatal(err)
	}
	if _, err := os.Stat(bridgeDir); !os.IsNotExist(err) {
		t.Fatalf("quedó el puente de la compilación anterior: %v", err)
	}
}
