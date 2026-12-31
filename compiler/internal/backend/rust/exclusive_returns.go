package rust

import "github.com/my-rv/zeruleang/compiler/internal/ir"

// this, sus alias y las llamadas exclusivas ya son &mut. Para un campo
// o elemento hay que prestar el lugar, sin copiar el valor que contiene.
func (e *emitter) exclusiveReturn(x ir.Expr) string {
	switch x.(type) {
	case *ir.VarRef, *ir.Call:
		return e.expr(x, view)
	case *ir.Unwrap:
		return e.place(x)
	}
	code, place := e.placeCode(x)
	if code != "" {
		return "{ " + code + "&mut (" + place + ") }"
	}
	return "&mut (" + place + ")"
}
