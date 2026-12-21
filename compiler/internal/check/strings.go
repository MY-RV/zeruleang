package check

import (
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

var oldTextNames = map[string]string{"trim_start": "trimStart", "trim_end": "trimEnd", "to_uppercase": "toUpper", "to_lowercase": "toLower", "starts_with": "startsWith", "ends_with": "endsWith", "is_empty": "isEmpty"}

func (c *checker) checkUTFExclusive(x ir.Expr, pos syntax.Pos) {
	if value, ok := x.(*ir.InterfaceValue); ok && value.Interface == ir.UTF {
		c.errf(pos, "todavía no: presta &UTF desde una variable UTF")
	}
}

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
		c.errf(sel.Pos, "Text no tiene la conversión %s", sel.Name)
		return bad
	}
	if len(call.Args) != len(method.params) {
		c.errf(call.Pos, "%s pide %d argumento", sel.Name, len(method.params))
		return bad
	}
	x := c.readShared(c.expr(call.Args[0], ir.Invalid), call.Args[0].ExprPos())
	target := c.textNamespaceType(sel.Name, x.Type())
	if sel.Name == "repair" {
		if target == ir.Invalid {
			if x.Type() != ir.Invalid {
				c.errf(call.Pos, "Text:repair necesita byte[] o u16[]; llegó %s", x.Type())
			}
			return bad
		}
		return &ir.StringCall{X: x, Name: sel.Name, T: target}
	}
	if !ir.IsText(x.Type()) {
		c.errf(call.Pos, "%s necesita UTF, llegó %s", sel.Name, x.Type())
		return bad
	}
	return &ir.StringCall{X: x, Name: "convert", T: target}
}
func (c *checker) textAs(e *syntax.AsExpr, target ir.Type) ir.Expr {
	x := c.readShared(c.expr(e.X, ir.Invalid), e.X.ExprPos())
	unit, name := ir.U8, "fromBytes"
	switch target {
	case ir.Utf16:
		unit, name = ir.U16, "fromUnits"
	case ir.Utf32:
		unit, name = ir.U32, "fromUnits"
	}
	if a, ok := x.Type().(*ir.Array); ok && a.Elem == unit && target != ir.UTF {
		return &ir.StringCall{X: x, Name: name, T: ir.ResultOf(target)}
	}
	if ir.IsText(x.Type()) {
		c.errf(e.Pos, "as entre codificaciones no se admite; usa Text:to%s", strings.ToUpper(target.String()[:1])+target.String()[1:])
	} else {
		c.errf(e.Pos, "as necesita una unión literal o unidades para texto; as a %s necesita %s[]; llegó %s", target, unit, x.Type())
	}
	return bad
}
func (c *checker) textMix(left, right ir.Type, p syntax.Pos) {
	if left != right {
		name := left.String()
		if left == ir.String {
			name = "utf8"
		}
		c.warnf(p, "mezcla de codificaciones: se convierte a %s", name)
	}
}
func (c *checker) textCapability(x ir.Expr, p syntax.Pos) bool {
	if !c.arrayCapability(x, p) {
		return false
	}
	if _, view := x.(*ir.Slice); view {
		c.errf(p, "es una vista; usa &text o *text")
		return false
	}
	if view, _ := c.viewOf(x); view != nil {
		c.errf(p, "es una vista; usa &text o *text")
		return false
	}
	if v := root(x); v != nil && (v.IsView || v.Borrowed || v.Param && v.Mode == "") {
		c.errf(p, "es una vista; usa &text o *text")
		return false
	}
	return true
}
func (c *checker) stringCall(e *syntax.Call, sel *syntax.Selector) ir.Expr {
	x := c.readShared(c.expr(sel.X, ir.Invalid), sel.Pos)
	if hint := oldTextNames[sel.Name]; hint != "" {
		c.errf(sel.Pos, "usa %s", hint)
		return bad
	}
	_, method := lookupBuiltinMethod(x.Type(), sel.Name)
	return c.stringCallResolved(e, sel, x, method)
}

func (c *checker) stringCallResolved(e *syntax.Call, sel *syntax.Selector, x ir.Expr, method builtinMethod) ir.Expr {
	t := method.returnType(x.Type())
	if t == nil {
		if sel.Name == "grph" || sel.Name == "toGrph" {
			c.errf(sel.Pos, "grafemas después de v0")
		} else {
			c.errf(sel.Pos, "%s no tiene el método %s", x.Type(), sel.Name)
		}
		return bad
	}
	if _, generic := x.Type().(*ir.TypeParam); generic && (sel.Name == "byte" || sel.Name == "toByte") {
		c.errf(sel.Pos, "%s necesita una codificación concreta; convierte con Text:toUtf8, Text:toUtf16 o Text:toUtf32", sel.Name)
		return bad
	}
	n := len(method.params)
	variadic := method.variadic != nil
	if len(e.Args) < n || !variadic && len(e.Args) != n {
		c.errf(e.Pos, "%s() pide %d argumento(s), recibió %d", sel.Name, n, len(e.Args))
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
			v := c.readShared(c.expr(a, want), a.ExprPos())
			argArray, isArray := v.Type().(*ir.Array)
			if v.Type() != raw && !(isArray && argArray.Elem == array.Elem) {
				if v.Type() != ir.Invalid {
					c.errf(a.ExprPos(), "%s necesita %s[] o %s; llegó %s", sel.Name, array.Elem, raw, v.Type())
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
				c.errf(a.ExprPos(), "spread de push necesita un array de textos")
				return bad
			}
			c.textMix(x.Type(), arr.Elem, a.ExprPos())
			out.Args = append(out.Args, &ir.Clone{X: v})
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
		c.errf(r.Pos, "recorta una codificación concreta; usa Text:toUtf8")
		return bad
	}
	if !ir.IsText(x.Type()) && x.Type().Kind() != ir.KArray {
		c.errf(r.Pos, "solo se recortan text o arrays")
		return bad
	}
	if r.Incl {
		c.errf(r.Pos, "todavía no: recorte inclusivo; usa a..b")
		return bad
	}
	out := &ir.Slice{X: x, Pos: ir.SourcePos{Line: r.Pos.Line, Col: r.Pos.Col}}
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
			c.errf(e.ExprPos(), "el índice debe ser entero, es %s", v.Type())
		}
		c.checkIndexSign(v, e.ExprPos())
		return v
	}
	out.Lo, out.Hi = bound(r.Lo), bound(r.Hi)
	return out
}
