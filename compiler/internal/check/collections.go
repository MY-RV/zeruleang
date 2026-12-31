package check

import (
	"fmt"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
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
					return fmt.Sprintf("%s is %s", path, t)
				}
				return fmt.Sprintf("%s is %s; %s", path, t, reason)
			}
			if reason != "" {
				return reason
			}
			return fmt.Sprintf("%s does not support this operation", t)
		}
		if ir.IsInt(t) || t == ir.Bool || t == ir.Rune || t.Kind() == ir.KString {
			return ""
		}
		if ir.IsFloat(t) {
			if !key {
				return ""
			}
			return issue("NaN prevents stable equality")
		}
		if !key && (ir.IsTime(t) || ir.IsHandleType(t)) {
			return ""
		}
		part := func(name string) string {
			if path == "" {
				return name
			}
			return name + " of " + path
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
				if why := visit(m.Type, part("the case "+m.Type.String())); why != "" {
					return why
				}
			}
			return ""
		case *ir.TypeParam:
			if v.Has("Hashable") || !key && v.Has("Equatable") {
				return ""
			}
			if !key {
				return issue("missing the Equatable constraint")
			}
			return issue("missing the Hashable constraint")
		case *ir.Optional:
			return visit(v.Elem, part("the optional value"))
		case *ir.Array:
			return visit(v.Elem, part("the array element"))
		case *ir.Tuple:
			if len(v.Elems) > 12 {
				return issue("tuples of up to 12 parts can be compared; use a struct")
			}
			for i, item := range v.Elems {
				if why := visit(item, part(fmt.Sprintf("element %d", i))); why != "" {
					return why
				}
			}
			return ""
		case *ir.Struct, *ir.Enum:
			if f := c.method(t, "[==]", false); f != nil {
				if key {
					return issue("it defines [==], and the hash might not match its equality")
				}
				c.safeProtocol(f, "Equatable", p)
				c.memberVisible(f.Vis, t, p, "protocol [==]")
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
				return visit(s.Args[1], part("the value"))
			}
			if ir.IsCollection(t) || ir.IsCollectionView(t) || ir.IsHandleType(t) || ir.IsAtomic(t) || t == ir.CancelToken || ir.IsSystemMem(t) || ir.IsArenaMem(t) || s.RustPath != "" || s.COpaque {
				break
			}
			for _, field := range s.Fields {
				sub := "its field " + field.Name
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
