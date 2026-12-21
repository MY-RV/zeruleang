package rust

import "github.com/my-rv/zeruleang/internal/ir"

func (e *emitter) handleType(st *ir.Struct) string {
	name, elem := st.Name, st.Args[0]
	if name == "RefLock" && elem.Kind() == ir.KExclusive {
		name, elem = "WriteLock", ir.ProjectedType(elem)
	}
	return "::zrrt::refs::" + name + "<" + e.rustType(elem, false) + ">"
}

func (e *emitter) handleNew(x *ir.HandleNew) string {
	if x.T.Name == "VRef" {
		return e.postfixBase(x.X) + ".__zr_view()"
	}
	return "::zrrt::refs::" + x.T.Name + "::__zr_new(" + e.expr(x.X, owned) + ")"
}

func (e *emitter) handleComparison(x *ir.Binary) string {
	if x.Op == "===" {
		typ := e.rustType(x.X.Type(), false)
		return "::zrrt::refs::__zr_same_handle::<" + typ + ">(" + e.handleBorrow(x.X) + ", " + e.handleBorrow(x.Y) + ")"
	}
	left, right := e.handleReadPort(x.X), e.handleReadPort(x.Y)
	code := "(" + left + ").__zr_same_box(" + right + ")"
	if x.Op == "!=" {
		code = "!(" + code + ")"
	}
	return code
}

func (e *emitter) handleReadPort(x ir.Expr) string {
	st := x.Type().(*ir.Struct)
	if st.Name == "RefLock" && st.Args[0].Kind() != ir.KExclusive {
		return e.handleBorrow(x)
	}
	return "(" + e.postfixBase(x) + ").__zr_read()"
}

func (e *emitter) handleBorrow(x ir.Expr) string {
	return "&(" + e.postfixBase(x) + ")"
}

func (e *emitter) handleClone(x *ir.Clone, c ctx) string {
	if call, ok := x.X.(*ir.Call); ok && len(call.Prepare) > 0 && call.Func.ReturnBorrow != nil {
		return e.valueAdapt(e.expr(call, owned), x.Type(), c)
	}
	typ := e.rustType(x.Type(), false)
	code := "<" + typ + " as ::std::clone::Clone>::clone(" + e.handleBorrow(x.X) + ")"
	return e.valueAdapt(code, x.Type(), c)
}

// Las tres proyecciones dan lugares prestados. Solo v lee el contenido.
func handleField(base, field string) string {
	if field == "v" {
		field = "get"
	}
	return "(*(" + base + ").__zr_" + field + "())"
}
