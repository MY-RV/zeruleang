package driver

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestLinkedDependency(t *testing.T) {
	dir := t.TempDir()
	dep := filepath.Join(dir, "dep")
	if err := os.Mkdir(dep, 0755); err != nil {
		t.Fatal(err)
	}
	if err := os.Symlink(dep, filepath.Join(dir, "alias")); err != nil {
		t.Fatal(err)
	}
	for name, src := range map[string]string{
		"zerulean.comp":     "deps:\n  local: ./alias\n",
		"dep/zerulean.comp": "name: local\n",
		"dep/lib.zr":        "import { value } from \"./part\"\npub score(): i32 => value()",
		"dep/part.zr":       "itn value(): i32 => 1",
	} {
		if err := os.WriteFile(filepath.Join(dir, name), []byte(src), 0644); err != nil {
			t.Fatal(err)
		}
	}
	entry := filepath.Join(dir, "main.zr")
	src := "import { score } from \"local\"\nmain() { stdo.line(score()) }"
	if _, err := CompileSource(entry, src); err != nil {
		t.Fatal(err)
	}
	real, err := filepath.EvalSymlinks(dep)
	if err != nil {
		t.Fatal(err)
	}
	part := filepath.Join(real, "part.zr")
	overlay := "itn value(): i32 => 2"
	a := Analyze(entry, map[string]string{entry: src, filepath.Join(dir, "alias", "part.zr"): overlay})
	if len(a.Diagnostics) != 0 {
		t.Fatal(a.Diagnostics)
	}
	if len(a.Files) != 3 || a.Files[1].Package != real || a.Files[2].Package != real {
		t.Fatalf("paquetes distintos para la misma dependencia: %v", a.Files)
	}
	if a.Sources[part] != overlay || len(a.Tokens[part]) == 0 {
		t.Fatalf("se perdió el buffer de %s", part)
	}
}

func TestImportReadDiagnostics(t *testing.T) {
	entry := filepath.Join(t.TempDir(), "main.zr")
	src := "import { a } from \"./missing\"\nimport { b } from \"unknown\"\nmain() {}"
	_, err := CompileSource(entry, src)
	if err == nil || strings.Count(err.Error(), ": error: ") != 2 ||
		!strings.Contains(err.Error(), entry+`:1:1: error: no se pudo importar "./missing"`) ||
		!strings.Contains(err.Error(), entry+`:2:1: error: módulo desconocido "unknown"`) {
		t.Fatalf("diagnósticos al compilar: %v", err)
	}
	a := Analyze(entry, map[string]string{entry: src})
	ds := a.Diagnostics
	if len(ds) < 3 || ds[0].File != filepath.Join(filepath.Dir(entry), "missing.zr") ||
		ds[1].File != entry || ds[1].Msg != `no se pudo importar "./missing": `+ds[0].Msg ||
		ds[2].File != entry || !strings.HasPrefix(ds[2].Msg, `módulo desconocido "unknown"`) {
		t.Fatalf("diagnósticos al analizar: %v", ds)
	}
}

func TestAdapterDiagnosticsAfterImportError(t *testing.T) {
	dir := t.TempDir()
	entry := filepath.Join(dir, "main.zr")
	if err := os.WriteFile(filepath.Join(dir, "zerulean.comp"), []byte("rust:\n  demo: \"1\"\n"), 0644); err != nil {
		t.Fatal(err)
	}
	src := `import { a } from "rust:demo"
import { b } from "c:demo"
import { c } from "unknown"
main() { missing() }`
	_, err := CompileSourceWithOptions(entry, src, Options{readCHeader: fixtureCHeader, readRustdoc: fixtureDoc})
	if err == nil || strings.Count(err.Error(), ": error: ") != 1 || !strings.Contains(err.Error(), `módulo desconocido "unknown"`) {
		t.Fatalf("se debía cortar antes de resolver adaptadores: %v", err)
	}
	ds := Analyze(entry, map[string]string{entry: src}).Diagnostics
	for i, want := range []string{`módulo desconocido "unknown"`, "falta la cabecera demo.h", "falta la API de demo", "la función missing no existe"} {
		if len(ds) <= i || !strings.HasPrefix(ds[i].Msg, want) {
			t.Fatalf("se esperaba %q en la posición %d: %v", want, i, ds)
		}
	}
}
