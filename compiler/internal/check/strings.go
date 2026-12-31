package check

import (
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

var oldTextNames = map[string]string{"trim_start": "trimStart", "trim_end": "trimEnd", "to_uppercase": "toUpper", "to_lowercase": "toLower", "starts_with": "startsWith", "ends_with": "endsWith", "is_empty": "isEmpty", "byte": "bytes", "toByte": "toBytes", "rune": "runes", "toRune": "toRunes"}

func (c *checker) textNamespaceType(name string, input ir.Type) ir.Type {
	method := lookupBuiltinInFamily(builtinTextNamespace, input, name)
	if t := method.returnType(input); t != nil {
		if name == "repair" {
			return ir.TupleOf(t, ir.OptionalOf(c.errorType))
		}
		return t
	}
	return ir.Invalid
}

func (c *checker) textConvert(call *syntax.Call, sel *syntax.Selector) ir.Expr {
	method := lookupBuiltinInFamily(builtinTextNamespace, ir.UTF, sel.Name)
	if method.result == nil {
		c.errf(sel.Pos, "Text has no conversion %s", sel.Name)
		return bad
	}
	if len(call.Args) != len(method.params) {
		c.errf(call.Pos, "%s takes %d argument(s)", sel.Name, len(method.params))
		return bad
	}
	x := c.expr(call.Args[0], ir.Invalid)
	target := c.textNamespaceType(sel.Name, x.Type())
	if sel.Name == "repair" {
		if target == ir.Invalid {
			if x.Type() != ir.Invalid {
				c.errf(call.Pos, "Text:repair needs byte[] or u16[]; got %s", x.Type())
			}
			return bad
		}
		return &ir.StringCall{X: x, Name: sel.Name, T: target}
	}
	if !ir.IsText(x.Type()) {
		c.errf(call.Pos, "%s needs UTF, got %s", sel.Name, x.Type())
		return bad
	}
	return &ir.StringCall{X: x, Name: "convert", T: target}
}
func (c *checker) textAs(e *syntax.AsExpr, target ir.Type) ir.Expr {
	x := c.expr(e.X, ir.Invalid)
	unit, name := ir.U8, "fromBytes"
	switch target {
	case ir.Utf16:
		unit, name = ir.U16, "fromUnits"
	case ir.Utf32:
		unit, name = ir.U32, "fromUnits"
	}
	if a, ok := x.Type().(*ir.Array); ok && a.Elem == ir.Rune && target != ir.UTF {
		return &ir.StringCall{X: x, Name: "fromRunes", T: ir.ResultOf(target)}
	}
	if a, ok := x.Type().(*ir.Array); ok && a.Elem == unit && target != ir.UTF {
		return &ir.StringCall{X: x, Name: name, T: ir.ResultOf(target)}
	}
	if ir.IsText(x.Type()) {
		c.errf(e.Pos, "as cannot convert between encodings; use Text:to%s", strings.ToUpper(target.String()[:1])+target.String()[1:])
	} else {
		c.errf(e.Pos, "as needs a literal union or text code units; as %s needs %s[]; got %s", target, unit, x.Type())
	}
	return bad
}
func (c *checker) textMix(left, right ir.Type, p syntax.Pos) {
	if left != right {
		name := left.String()
		if left == ir.String {
			name = "utf8"
		}
		c.warnf(p, "mixed encodings: converting to %s", name)
	}
}
func (c *checker) textCapability(x ir.Expr, p syntax.Pos) bool {
	if !c.arrayCapability(x, p) {
		return false
	}
	if _, view := x.(*ir.Slice); view {
		c.errf(p, "this is a view; use &%s or *%s", x.Type(), x.Type())
		return false
	}
	if view, _ := c.viewOf(x); view != nil && !view.Mutable && !lockedPlace(x) {
		c.errf(p, "this is a view; use &%s or *%s", x.Type(), x.Type())
		return false
	}
	if v := root(x); v != nil && (v.IsView && !v.MutableView || v.Borrowed || v.Param && v.Mode == "") {
		c.errf(p, "this is a view; use &%s or *%s", x.Type(), x.Type())
		return false
	}
	return true
}
func (c *checker) stringCall(e *syntax.Call, sel *syntax.Selector) ir.Expr {
	x := c.expr(sel.X, ir.Invalid)
	if hint := oldTextNames[sel.Name]; hint != "" {
		c.errf(sel.Pos, "use %s", hint)
		return bad
	}
	_, method := lookupBuiltinMethod(x.Type(), sel.Name)
	return c.stringCallResolved(e, sel, x, method)
}

func (c *checker) stringCallResolved(e *syntax.Call, sel *syntax.Selector, x ir.Expr, method builtinMethod) ir.Expr {
	t := method.returnType(x.Type())
	if t == nil {
		if sel.Name == "grph" || sel.Name == "toGrph" {
			c.errf(sel.Pos, "graphemes are planned for after v0")
		} else {
			c.errf(sel.Pos, "%s has no method %s", x.Type(), sel.Name)
		}
		return bad
	}
	if _, generic := x.Type().(*ir.TypeParam); generic && (sel.Name == "bytes" || sel.Name == "toBytes" || sel.Name == "indexOf") {
		c.errf(sel.Pos, "%s needs a concrete encoding; convert with Text:toUtf8, Text:toUtf16, or Text:toUtf32", sel.Name)
		return bad
	}
	n := len(method.params)
	variadic := method.variadic != nil
	if len(e.Args) < n || !variadic && len(e.Args) != n {
		c.errf(e.Pos, "%s() takes %d argument(s), got %d", sel.Name, n, len(e.Args))
		return bad
	}
	mut := method.mode == "&"
	if mut || sel.Name == "cap" {
		if !c.textCapability(x, sel.Pos) {
			return bad
		}
		if mut {
			c.mutable(x, sel.Pos)
		}
	}
	out := &ir.StringCall{Pos: ir.SourcePos{Line: sel.Pos.Line, Col: sel.Pos.Col}, X: x, Name: sel.Name, T: t, View: method.view}

	defer c.hold(x)()
	raw := rawTextType(x.Type())
	for i, a := range e.Args {
		if raw != nil {
			array := x.Type().(*ir.Array)
			want := ir.Type(ir.ArrayOf(array.Elem))
			if isTextLiteral(a) {
				want = raw
			}
			v := c.expr(a, want)
			argArray, isArray := v.Type().(*ir.Array)
			if v.Type() != raw && !(isArray && argArray.Elem == array.Elem) {
				if v.Type() != ir.Invalid {
					c.errf(a.ExprPos(), "%s needs %s[] or %s; got %s", sel.Name, array.Elem, raw, v.Type())
				}
				return bad
			}
			out.Args = append(out.Args, v)
			defer c.hold(v)()
			continue
		}
		if spread, ok := a.(*syntax.Spread); ok && i >= n {
			hint := ir.Invalid
			if literal, ok := unparen(spread.X).(*syntax.ArrayLit); ok {
				contextual := true
				for _, elem := range literal.Elems {
					if _, text := unparen(elem).(*syntax.StringLit); !text {
						contextual = false
					}
				}
				if contextual {
					hint = ir.ArrayOf(x.Type())
				}
			}
			v := c.expr(spread.X, hint)
			arr, ok := v.Type().(*ir.Array)
			if !ok || !ir.IsText(arr.Elem) {
				c.errf(a.ExprPos(), "spread in push needs an array of text values")
				return bad
			}
			c.textMix(x.Type(), arr.Elem, a.ExprPos())
			out.Args = append(out.Args, v)
			continue
		}
		var want ir.Type
		if i < n {
			want = method.params[i](x.Type())
		} else {
			want = method.variadic(x.Type())
		}
		v := c.expr(a, want)
		if ir.IsText(want) && ir.IsText(v.Type()) {
			if i >= n {
				c.textMix(want, v.Type(), a.ExprPos())
			}
		} else {
			c.assignable(v, want, a.ExprPos())
		}
		out.Args = append(out.Args, v)
	}
	if mut {
		c.usePlace(x, e.Pos)
	}
	return out
}
func (c *checker) slice(x ir.Expr, r *syntax.RangeExpr) ir.Expr {
	if x.Type() == ir.UTF {
		c.errf(r.Pos, "slicing needs a concrete encoding; use Text:toUtf8")
		return bad
	}
	if !ir.IsText(x.Type()) && x.Type().Kind() != ir.KArray {
		c.errf(r.Pos, "only text or arrays can be sliced")
		return bad
	}
	out := &ir.Slice{X: x, Incl: r.Incl, Pos: ir.SourcePos{Line: r.Pos.Line, Col: r.Pos.Col}}
	if a, ok := x.Type().(*ir.Array); ok && a.Len != nil {
		out.T = ir.ArrayOf(a.Elem)
	}
	defer c.hold(x)()
	bound := func(e syntax.Expr) ir.Expr {
		if e == nil {
			return nil
		}
		v := c.expr(e, ir.Invalid)
		if v.Type() != ir.Invalid && !ir.IsInt(v.Type()) {
			c.errf(e.ExprPos(), "index must be an integer, got %s", v.Type())
		}
		c.checkIndexSign(v, e.ExprPos())
		return v
	}
	out.Lo, out.Hi = bound(r.Lo), bound(r.Hi)
	return out
}
