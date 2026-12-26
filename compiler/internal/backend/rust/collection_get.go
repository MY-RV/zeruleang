package rust

import "github.com/my-rv/zeruleang/internal/ir"

// El préstamo sale directamente de la colección. Los opcionales anidados se
// aplanan en zerulean y su contenido sigue ligado al mismo dueño.
func (e *emitter) collectionGet(x *ir.IterableCall, c ctx) string {
	var code string
	if s, ok := x.X.Type().(*ir.Struct); ok && s.Base == ir.HashMap {
		ty, arg := e.lookupKey(x.Arg)
		code = "(" + e.postfixBase(x.X) + ").get" + ty + "(" + arg + ")"
	} else if ir.CollectionElement(x.X.Type()) != nil {
		code = "(" + e.expr(x.X, view) + ")" + projection(x.X.Type()) + ".nth(" + e.expr(x.Arg, natural) + ")"
	} else {
		code = "(" + e.iterableArrayView(x.X) + ").get(" + e.expr(x.Arg, natural) + ")"
	}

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
