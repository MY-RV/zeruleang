package rust

import (
	"strconv"

	"github.com/my-rv/zeruleang/internal/ir"
)

func (e *emitter) containerType(v *ir.Var) string {
	switch t := v.Type.(type) {
	case *ir.Array:
		elem := e.rustType(t.Elem, true)
		if t.Len != nil {
			return "[" + elem + "; " + e.rustType(t.Len, false) + "]"
		}
		return e.vectorType + "<" + elem + ">"
	case *ir.Optional:
		return e.optionType + "<" + e.rustType(t.Elem, true) + ">"
	case *ir.Tuple:
		var fields []string
		for i, elem := range t.Elems {
			fields = append(fields, e.rustType(elem, v.ContainerViews[i]))
		}
		return tupleCode(fields)
	}
	panic("contenedor de vistas desconocido")
}

func containerView(x ir.Expr) bool {
	var base ir.Expr
	index := 0
	switch x := x.(type) {
	case *ir.Unwrap:
		base = x.X
	case *ir.Index:
		base = x.X
	case *ir.FieldRef:
		base = x.X
		index, _ = strconv.Atoi(x.Field.Name)
	default:
		return false
	}
	ref, ok := base.(*ir.VarRef)
	return ok && index >= 0 && index < len(ref.Var.ContainerViews) && ref.Var.ContainerViews[index]
}

func (e *emitter) containerRead(x ir.Expr, c ctx) string {
	var code string
	if u, ok := x.(*ir.Unwrap); ok {
		code = "(" + e.expr(u.X, natural) + ").unwrap()"
	} else {
		code = e.readPlace(x)
	}
	if c == owned {
		return e.ownView(code, x.Type())
	}
	return code
}
