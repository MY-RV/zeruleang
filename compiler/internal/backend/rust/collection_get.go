package rust

import "github.com/my-rv/zeruleang/compiler/internal/ir"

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

	if x.Found != nil {
		code += ".inspect(|_| " + e.varName(x.Found) + " = true)"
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

func (e *emitter) missingError(key bool) string {
	return e.basicError(e.stringType + "::from(" + quote(ir.MissingMessage(key)) + ")")
}

func (e *emitter) lookupResult(x *ir.GetResult, c ctx) string {
	failure := e.missingError(x.Get.ByKey())
	if x.Elem.Kind() != ir.KOptional {
		return e.valueAdapt("("+e.expr(x.X, owned)+").ok_or_else(|| "+failure+")", x.Type(), c)
	}
	// El elemento ya es opcional: su nil no es una ausencia.
	x.Get.Found = &ir.Var{Name: e.fresh("found"), Type: ir.Bool}
	found, value := e.varName(x.Get.Found), e.temp()
	code := "{ let mut " + found + " = false; let " + value + " = " + e.expr(x.X, owned) + "; if " + found +
		" { ::std::result::Result::Ok(" + value + ") } else { ::std::result::Result::Err(" + failure + ") } }"
	return e.valueAdapt(code, x.Type(), c)
}
