package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
	"strings"
)

func stringMethodType(name string) ir.Type {
	switch name {
	case "trim", "trim_start", "trim_end", "to_uppercase", "to_lowercase", "replace":
		return ir.String
	case "starts_with", "ends_with", "contains", "is_empty":
		return ir.Bool
	case "find":
		return ir.OptionalOf(ir.Usize)
	case "len":
		return ir.Usize
	case "split":
		return ir.ArrayOf(ir.String)
	}
	return nil
}
func (c *checker) stringCall(e *syntax.Call, sel *syntax.Selector) ir.Expr {
	x := c.expr(sel.X, ir.String)
	n := 0
	switch sel.Name {
	case "starts_with", "ends_with", "contains", "find", "split":
		n = 1
	case "replace":
		n = 2
	}
	if len(e.Args) != n {
		c.errf(e.Pos, "%s() pide %d argumento(s), recibió %d", sel.Name, n, len(e.Args))
		return bad
	}
	out := &ir.StringCall{Pos: ir.SourcePos{Line: sel.Pos.Line, Col: sel.Pos.Col}, X: x, Name: sel.Name, T: stringMethodType(sel.Name), View: strings.HasPrefix(sel.Name, "trim")}
	defer c.hold(x)()
	for _, a := range e.Args {
		v := c.expr(a, ir.String)
		c.assignable(v, ir.String, a.ExprPos())
		out.Args = append(out.Args, v)
	}
	return out
}
func (c *checker) slice(x ir.Expr, r *syntax.RangeExpr) ir.Expr {
	if x.Type() != ir.String && x.Type().Kind() != ir.KArray {
		c.errf(r.Pos, "solo se recortan strings o arrays")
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
