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

// Las tres proyecciones dan lugares prestados. Solo v lee el contenido.
func handleField(base, field string) string {
	if field == "v" {
		field = "get"
	}
	return "(*(" + base + ").__zr_" + field + "())"
}
