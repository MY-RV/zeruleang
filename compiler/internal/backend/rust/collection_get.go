package rust

import "github.com/my-rv/zeruleang/internal/ir"

// El préstamo sale directamente del arreglo. Los opcionales anidados se
// aplanan en zerulean y su contenido sigue ligado al mismo dueño.
func (e *emitter) arrayGet(x *ir.IterableCall, c ctx) string {
	code := "(" + e.iterableArrayView(x.X) + ").get(" + e.expr(x.Arg, natural) + ")"
	switch {
	case ir.IsCopy(x.Elem):
		code += ".copied()"
	case x.Elem.Kind() == ir.KEnum:
		item := e.temp()
		code += ".map(|" + item + "| " + e.enumCaseCopy("*"+item, x.Elem.(*ir.Enum)) + ")"
	case x.Elem.Kind() == ir.KOptional:
		if x.Elem.(*ir.Optional).Elem == ir.String {
			code += ".and_then(|v| v.as_deref())"
		} else {
			code += ".and_then(|v| v.as_ref())"
		}
	case x.Elem == ir.String:
		code += ".map(|s| &**s)"
	default:
		if ref, ok := x.X.(*ir.VarRef); ok && ir.BorrowedVariadic(ref.Var) {
			code += ".map(|v| &**v)"
		}
	}
	return e.valueAdapt(code, x.Type(), c)
}
