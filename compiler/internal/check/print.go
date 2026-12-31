package check

import (
	"fmt"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

// Los límites Textable y la impresión directa recorren exactamente los
// mismos campos. Un protocolo propio corta el recorrido, incluso en ciclos.
func (c *checker) textFormat(t ir.Type, p syntax.Pos, contract bool) (*ir.TextFormat, string) {
	format := &ir.TextFormat{}
	seen := map[ir.Type]bool{}
	var visit func(ir.Type) string
	visit = func(t ir.Type) string {
		if t == nil || t == ir.Invalid || seen[t] {
			return ""
		}
		seen[t] = true
		format.Types = append(format.Types, t)
		if o, ok := t.(*ir.Optional); ok {
			if inner, ok := o.Elem.(*ir.Optional); ok && (inner.Elem.Kind() == ir.KOptional || c.textProtocol(inner.Elem) != nil) {
				format.Composite = true
			}
			return visit(o.Elem)
		}
		f := c.textProtocol(t)
		if f == nil && (t.Kind() == ir.KStruct || t.Kind() == ir.KTypeParam) && c.conforms(t, c.errorType, p, false) {
			f = c.errorType.Methods[0]
			format.Composite = true
		}
		if f != nil {
			if f.Name == "[text]" && f.Module != nil {
				c.memberVisible(f.Vis, t, p, "protocol [text]")
			}
			if contract {
				c.safeProtocol(f, "Textable", p)
			} else {
				c.checkUnsafeCall(f, p)
			}
			recv := &ir.VarRef{Var: &ir.Var{Type: t, Borrowed: true}}
			format.Calls = append(format.Calls, &ir.Stringify{X: recv, Method: f})
			return ""
		}
		switch v := t.(type) {
		case *ir.Array:
			format.Composite = true
			return visit(v.Elem)
		case *ir.Struct:
			if ir.IsCollection(v) {
				format.Composite = true
				for _, a := range v.Args {
					if why := visit(a); why != "" {
						return why
					}
				}
				return ""
			}
			if ir.IsCollectionView(v) {
				format.Composite = true
				return visit(ir.CollectionElement(v))
			}
			if ir.IsHandleType(v) || ir.IsAtomic(v) || v == ir.CancelToken || ir.IsSystemMem(v) || ir.IsArenaMem(v) || v.RustPath != "" || v.COpaque {
				break
			}
			format.Composite = true
			for _, field := range v.Fields {
				if why := visit(field.Type); why != "" {
					return fmt.Sprintf("field %s.%s contains %s", v.Name, field.Name, why)
				}
			}
			return ""
		case *ir.Tuple:
			format.Composite = true
			for i, elem := range v.Elems {
				if why := visit(elem); why != "" {
					return fmt.Sprintf("element %d contains %s", i, why)
				}
			}
			return ""
		case *ir.Union:
			format.Composite = format.Composite || !v.LiteralOnly()
			for _, member := range v.Members {
				if why := visit(member.Type); why != "" {
					return why
				}
			}
			return ""
		default:
			if ir.IsPrintable(t) {
				return ""
			}
		}
		return fmt.Sprintf("%s, which cannot be printed%s", t, handleHint(t))
	}
	return format, visit(t)
}

func (c *checker) stringValue(x ir.Expr, p syntax.Pos, verb string) ir.Expr {
	t := x.Type()
	if t == ir.Invalid {
		return x
	}
	// Se conserva el préstamo y el despacho de Error para un mensaje suelto.
	if c.textProtocol(t) == nil {
		if msg := c.printedError(x, p); msg != nil {
			return msg
		}
	}
	format, why := c.textFormat(t, p, false)
	if why != "" {
		if t == ir.Void || t == ir.Never {
			c.errf(p, "there is no value to %s", verb)
		} else {
			hint := "define a [text] method"
			switch {
			case ir.IsAtomic(t):
				hint = verb + " the value returned by .get()"
			case t.Kind() == ir.KResult:
				hint = "unpack the Result and handle the error first"
			case t.Kind() == ir.KAsync:
				hint = "call .wait() and handle the result first"
			}
			c.errf(p, "cannot %s %s: %s; %s", verb, t, why, hint)
		}
		return x
	}
	if format.Composite {
		text := &ir.CompositeText{X: x, Format: format}
		// El literal solo vive hasta terminar de imprimirlo. Puede guardar
		// directamente las vistas que comparten la misma representación.
		if c.containers != nil && len(c.containers.parts) != 0 {
			local := &containerLocal{}
			text.Views = c.containerShape(x, local)
			for _, part := range local.parts {
				part.InContainer = true
			}
		}
		return text
	}
	if len(format.Calls) != 0 {
		return &ir.Stringify{X: x, Method: format.Calls[0].Method}
	}
	return x
}

// El ABI de T usa &Vec<T>. Una firma concreta puede recibir la vista
// &[T] directamente, sin construir un vector temporal.
func printArrayView(call *ir.Call) bool {
	fn := call.Func
	if fn.Owner != nil || fn.Origin == nil {
		return false
	}
	for i, arg := range call.Args {
		if i >= len(fn.Origin.Params) {
			break
		}
		param := fn.Origin.Params[i]
		tp, ok := param.Type.(*ir.TypeParam)
		if ok && tp.Has("Textable") && param.Mode == "" && arg.Type().Kind() == ir.KArray && genericViewTemporary(arg) {
			return true
		}
	}
	return false
}
