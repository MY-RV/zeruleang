package check

import (
	"strings"
	"testing"

	"github.com/my-rv/zeruleang/internal/ir"
)

func TestPointerPlaces(t *testing.T) {
	prog, errs := checkedSource(t, `struct Caja { textos: text[] }
pasar<T>(p: @T): @T { return p }
cambiar(s: &text) { s.push("!") }
leer(n: i32): i32 {
 p := pasar(@n)
 return unsafe { return p@ }
}
main() {
 caja := Caja { textos: ["a"] }
 p := pasar(@caja)
 unsafe {
  cambiar(p@.textos[0])
  p@.textos[0] = clone p@.textos[0]
  q := @p@.textos[0]
  stdo.line(q@)
 }
 stdo.line(leer(1))
}`)
	if len(errs) != 0 {
		t.Fatal(errs)
	}
	for _, fn := range prog.Funcs {
		if fn.Name == "leer" {
			if !fn.Params[0].Reassigned || fn.Body.Stmts[0].(*ir.Let).Var.Type != ir.PointerOf(ir.I32) {
				t.Fatal("almacenamiento del parámetro o inferencia de @T")
			}
		}
	}
}

func TestPointerMoveFromProjection(t *testing.T) {
	_, errs := checkedSource(t, `struct Caja { textos: text[] }
main() {
 caja := Caja { textos: ["a"] }
 p := @caja
 unsafe { s := p@.textos[0]; stdo.line(s) }
}`)
	if len(errs) != 1 || !strings.Contains(errs[0].Msg, "no se puede mover text a través de una dirección") {
		t.Fatal(errs)
	}
}
