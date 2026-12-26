package lsp

import (
	"path/filepath"
	"strings"
	"testing"
)

func TestIndexProtocolFieldHover(t *testing.T) {
	path := filepath.Join(t.TempDir(), "main.zr")
	src := `struct Fila { n: i32 }
struct Tabla { filas: Fila[] }
Tabla.[[]](i: i32): &Fila => filas[i]
&Tabla.[[]](i: i32): &Fila => filas[i]
main() {
  t := Tabla { filas: [Fila { n: 3 }] }
  t[0].n += 1
  stdo.line("{t[0].n}")
  stdo.line("{t} {t[0]}")
}`
	c := newConversation(t)
	c.open(path, src)
	write := c.at("hover", path, src, "n +=", 0)
	read := c.at("hover", path, src, "n}", 0)
	ms := c.finish()
	if ds := diagnostics(t, ms, path); len(ds) != 1 || len(ds[0]) != 0 {
		t.Fatalf("diagnósticos inesperados: %v", ds)
	}
	for _, id := range []int{write, read} {
		if got := string(response(t, ms, id)); !strings.Contains(got, "n: i32") {
			t.Errorf("hover del campo indexado: %s", got)
		}
	}
}
