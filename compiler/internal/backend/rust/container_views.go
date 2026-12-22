package rust

import (
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

func (e *emitter) containerType(t ir.Type, views ir.ContainerViews) string {
	if len(views) == 0 {
		return e.rustType(t, views.Leaf())
	}
	switch t := t.(type) {
	case *ir.Array:
		elem := e.containerType(t.Elem, views[0])
		if t.Len != nil {
			return "[" + elem + "; " + e.rustType(t.Len, false) + "]"
		}
		return e.vectorType + "<" + elem + ">"
	case *ir.Optional:
		return e.optionType + "<" + e.containerType(t.Elem, views[0]) + ">"
	case *ir.Tuple:
		var fields []string
		for i, elem := range t.Elems {
			fields = append(fields, e.containerType(elem, views[i]))
		}
		return tupleCode(fields)
	case *ir.Union:
		return e.unionStorageType(t, views)
	}
	panic("contenedor de vistas desconocido")
}

// El tipo propio sigue nombrando la instancia con String y Vec. Los locales
// pueden elegir &str o &[T] para cada caso sin cambiar las firmas ordinarias.
func (e *emitter) unionStorageType(u *ir.Union, views ir.ContainerViews) string {
	var types []string
	for i, member := range u.Members {
		if member.Literal == nil {
			types = append(types, e.containerType(member.Type, views.Field(i)))
		}
	}
	return e.declarationName(e.unionStorage[u]) + "<" + strings.Join(types, ", ") + ">"
}

func (e *emitter) unionName(u *ir.Union, borrowed bool) string {
	if borrowed {
		return e.declarationName(e.unionStorage[u])
	}
	return e.declarationName(u)
}

func containerView(x ir.Expr) bool {
	return ir.ProjectedViews(x).Leaf()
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
