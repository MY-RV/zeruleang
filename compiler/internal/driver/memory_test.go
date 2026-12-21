package driver

import (
	"path/filepath"
	"strings"
	"testing"
)

func TestSourceMemory(t *testing.T) {
	path := filepath.Join(t.TempDir(), "main.zr")
	const source = `import { mem as sistema, Memory as Contrato } from "zr:memory"
import { ArenaMem as Zona } from "zr:memory"
usar(m: Contrato) { x := m.create(2) }
main() {
  mem := 4
  n := sistema.create(mem)
  zona := Zona:new()
  usar(zona)
}`
	analysis := Analyze(path, map[string]string{path: source})
	if len(analysis.Diagnostics) != 0 || len(analysis.Files) != 2 {
		t.Fatalf("análisis de memoria: %v, %d archivos", analysis.Diagnostics, len(analysis.Files))
	}
	module := analysis.Files[1]
	for _, imp := range analysis.Files[0].Imports {
		if imp.Target != module || analysis.Sources[module.Path] == "" || len(analysis.Tokens[module.Path]) == 0 {
			t.Fatal("los imports no comparten la fuente embebida")
		}
	}
	out, err := compileSource(path, source, Options{})
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(out.Code, "(::zrrt::System).create(mem)") || !strings.Contains(out.Code, "::zrrt::owner::borrow(m).create(2)") {
		t.Fatalf("despacho de Memory con alias:\n%s", out.Code)
	}
}

func TestMemoryNeedsImport(t *testing.T) {
	const source = `struct SystemMem {}
struct ArenaMem {}
interface Memory { leer(): i32 }
main() { mem := SystemMem {}; otra := ArenaMem {} }`
	out, err := compileSource("main.zr", source, Options{})
	if err != nil {
		t.Fatal(err)
	}
	if out.NeedsZrrt || strings.Contains(out.Code, "zr_memory") {
		t.Fatal("los nombres locales no deben cargar zr:memory")
	}
}

func TestOptionalPointerCompatibility(t *testing.T) {
	for _, test := range []struct {
		imports, pointer string
	}{
		{"", "::zrrt::pointer::Ptr<Option<u8>>"},
		{"import { mem } from \"zr:memory\"\n", "Option<::zrrt::pointer::Ptr<u8>>"},
	} {
		out, err := CompileSource("main.zr", test.imports+"recibir(p: @u8?) {}\nmain() {}")
		if err != nil || !strings.Contains(out, test.pointer) {
			t.Fatalf("se esperaba %s: %v\n%s", test.pointer, err, out)
		}
	}
}
