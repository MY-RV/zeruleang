package check

import (
	"fmt"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

// La igualdad de una clave debe mirar las mismas partes que el hash.
// Para los valores basta la igualdad, incluso la que declara el usuario.
func (c *checker) collectionIssue(t ir.Type, key bool, p syntax.Pos) string {
	seen := map[ir.Type]bool{}
	var visit func(ir.Type, string) string
	visit = func(t ir.Type, path string) string {
		if t == ir.Invalid || seen[t] {
			return ""
		}
		seen[t] = true
		issue := func(reason string) string {
			if path != "" {
				if reason == "" {
					return fmt.Sprintf("%s es %s", path, t)
				}
				return fmt.Sprintf("%s es %s; %s", path, t, reason)
			}
			if reason != "" {
				return reason
			}
			return fmt.Sprintf("%s no admite esta operación", t)
		}
		if ir.IsInt(t) || t == ir.Bool || t == ir.Rune || t.Kind() == ir.KString {
			return ""
		}
		if ir.IsFloat(t) {
			if !key {
				return ""
			}
			return issue("NaN impide una igualdad estable")
		}
		if !key && (ir.IsTime(t) || ir.IsHandleType(t)) {
			return ""
		}
		part := func(name string) string {
			if path == "" {
				return name
			}
			return name + " de " + path
		}
		switch v := t.(type) {
		case *ir.Union:
			if !key && v.LiteralOnly() {
				return ""
			}
			if key {
				break
			}
			for _, m := range v.Members {
				if m.Literal != nil {
					continue
				}
				if why := visit(m.Type, part("el caso "+m.Type.String())); why != "" {
					return why
				}
			}
			return ""
		case *ir.TypeParam:
			if v.Has("Hashable") || !key && v.Has("Equatable") {
				return ""
			}
			if !key {
				return issue("falta la condición Equatable")
			}
			return issue("falta la condición Hashable")
		case *ir.Optional:
			return visit(v.Elem, part("el valor opcional"))
		case *ir.Array:
			return visit(v.Elem, part("el elemento del arreglo"))
		case *ir.Tuple:
			if len(v.Elems) > 12 {
				return issue("se comparan tuplas de hasta 12 partes; usa un struct")
			}
			for i, item := range v.Elems {
				if why := visit(item, part(fmt.Sprintf("el elemento %d", i))); why != "" {
					return why
				}
			}
			return ""
		case *ir.Struct, *ir.Enum:
			if f := c.method(t, "[==]", false); f != nil {
				if key {
					return issue("define [==] y el hash podría no coincidir con su igualdad")
				}
				c.safeProtocol(f, "Equatable", p)
				c.memberVisible(f.Vis, t, p, "protocolo [==]")
				c.protocolArgument(t, "Equatable", false, p)
				return ""
			}
			s, ok := t.(*ir.Struct)
			if !ok {
				return ""
			}
			if ir.IsCollection(t) && !key {
				if s.Base == ir.HashSet {
					return ""
				}
				return visit(s.Args[1], part("el valor"))
			}
			if ir.IsCollection(t) || ir.IsCollectionView(t) || ir.IsHandleType(t) || ir.IsAtomic(t) || t == ir.CancelToken || ir.IsSystemMem(t) || ir.IsArenaMem(t) || s.RustPath != "" || s.COpaque {
				break
			}
			for _, field := range s.Fields {
				sub := "su campo " + field.Name
				if path != "" {
					sub = path + "." + field.Name
				}
				if why := visit(field.Type, sub); why != "" {
					return why
				}
			}
			return ""
		}
		return issue("")
	}
	return visit(t, "")
}
