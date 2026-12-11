package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
	"strings"
)

var oldTextNames = map[string]string{"trim_start": "trimStart", "trim_end": "trimEnd", "to_uppercase": "toUpper", "to_lowercase": "toLower", "starts_with": "startsWith", "ends_with": "endsWith", "is_empty": "isEmpty"}

func stringMethodType(name string, receiver ir.Type) ir.Type {
	if receiver == ir.UTF {
		switch name {
		case "trim", "split", "replace", "toUpper", "toLower", "rune", "toRune":
		default:
			return nil
		}
	}
	switch name {
	case "trim", "trimStart", "trimEnd", "toUpper", "toLower", "replace":
		return receiver
	case "startsWith", "endsWith", "isEmpty":
		return ir.Bool
	case "len", "cap":
		return ir.Usize
	case "split":
		return ir.ArrayOf(receiver)
	case "push", "reserve", "clear":
		return ir.Void
	case "pop":
		return ir.Rune
	case "tryPop", "tryPopStart":
		return ir.ResultOf(ir.Rune)
	case "byte", "toByte":
		return ir.ArrayOf(ir.U8)
	case "rune":
		return ir.TextRunes
	case "toRune":
		return ir.ArrayOf(ir.Rune)
	}
	return nil
}

func mutatesText(name string) bool {
	switch name {
	case "push", "pop", "tryPop", "tryPopStart", "clear", "reserve":
		return true
	}
	return false
}

func (c *checker) checkUTFExclusive(x ir.Expr, pos syntax.Pos) {
	if value, ok := x.(*ir.InterfaceValue); ok && value.Interface == ir.UTF {
		c.errf(pos, "todavía no: presta &UTF desde una variable UTF")
	}
}

func textConversionType(name string) ir.Type {
	switch name {
	case "toUtf8", "toText":
		return ir.String
	case "toUtf16":
		return ir.Utf16
	case "toUtf32":
		return ir.Utf32
	}
	return ir.Invalid
}
func (c *checker) textConvert(call *syntax.Call, sel *syntax.Selector) ir.Expr {
	target := textConversionType(sel.Name)
	if target == ir.Invalid {
		c.errf(sel.Pos, "Text no tiene la conversión %s", sel.Name)
		return bad
	}
	if len(call.Args) != 1 {
		c.errf(call.Pos, "%s pide 1 argumento", sel.Name)
		return bad
	}
	x := c.readShared(c.expr(call.Args[0], ir.Invalid), call.Args[0].ExprPos())
	if !ir.IsText(x.Type()) {
		c.errf(call.Pos, "%s necesita UTF, llegó %s", sel.Name, x.Type())
		return bad
	}
	return &ir.StringCall{X: x, Name: "convert", T: target}
}
func (c *checker) textAs(e *syntax.AsExpr, target ir.Type) ir.Expr {
	x := c.readShared(c.expr(e.X, ir.Invalid), e.X.ExprPos())
	if a, ok := x.Type().(*ir.Array); ok && a.Elem == ir.U8 && target == ir.String {
		return &ir.StringCall{X: x, Name: "fromBytes", T: ir.ResultOf(ir.String)}
	}
	if ir.IsText(x.Type()) {
		c.errf(e.Pos, "as entre codificaciones no se admite; usa Text:to%s", strings.ToUpper(target.String()[:1])+target.String()[1:])
	} else {
		c.errf(e.Pos, "as necesita una unión literal o bytes para texto; as a %s necesita u8[]; llegó %s", target, x.Type())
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
	t := stringMethodType(sel.Name, x.Type())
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
	n := 0
	switch sel.Name {
	case "startsWith", "endsWith", "split", "reserve":
		n = 1
	case "replace":
		n = 2
	}
	if sel.Name != "push" && len(e.Args) != n {
		c.errf(e.Pos, "%s() pide %d argumento(s), recibió %d", sel.Name, n, len(e.Args))
		return bad
	}
	mut := mutatesText(sel.Name)
	if mut || sel.Name == "cap" {
		if !c.textCapability(x, sel.Pos) {
			return bad
		}
		if mut {
			c.mutable(x, sel.Pos)
		}
	}
	out := &ir.StringCall{Pos: ir.SourcePos{Line: sel.Pos.Line, Col: sel.Pos.Col}, X: x, Name: sel.Name, T: t, View: strings.HasPrefix(sel.Name, "trim") || sel.Name == "byte"}

	defer c.hold(x)()
	for _, a := range e.Args {
		if spread, ok := a.(*syntax.Spread); ok && sel.Name == "push" {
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
		want := x.Type()
		if sel.Name == "reserve" {
			want = ir.Usize
		}
		v := c.expr(a, want)
		if ir.IsText(want) && ir.IsText(v.Type()) {
			if sel.Name == "push" {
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
	defer c.hold(x)()
	bound := func(e syntax.Expr) ir.Expr {
		if e == nil {
			return nil
		}
		v := c.expr(e, ir.Invalid)
		if v.Type() != ir.Invalid && !ir.IsInt(v.Type()) {
			c.errf(e.ExprPos(), "el índice debe ser entero, es %s", v.Type())
		}
		if k, ok := v.(*ir.Const); ok && strings.HasPrefix(k.Text, "-") {
			c.errf(e.ExprPos(), "un índice no puede ser negativo (%s)", k.Text)
		}
		return v
	}
	out.Lo, out.Hi = bound(r.Lo), bound(r.Hi)
	return out
}
