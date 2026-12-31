package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

func (c *checker) validateVariadics(ps []*syntax.Param) {
	seen := false
	for i, p := range ps {
		if !p.Variadic {
			continue
		}
		if seen {
			c.errf(p.Pos, "only one variadic parameter is allowed")
		}
		seen = true
		if i != len(ps)-1 {
			c.errf(p.Pos, "variadic parameter must come last")
		}
		if p.Type == nil {
			c.errf(p.Pos, "variadic parameter needs a T[] type")
			continue
		}
		if p.Type.Mark != "" {
			c.errf(p.Pos, "variadic parameter is read-only; use ...%s: T[] without %s", p.Name, p.Type.Mark)
		}
		t := c.paramType(p.Type)
		if a, ok := t.(*ir.Array); !ok || a.Len != nil {
			c.errf(p.Pos, "variadic parameter needs a T[] type")
		}
	}
}
func (c *checker) variadicArgs(args []syntax.Expr, p *ir.Var, owner transferPurpose) ir.Expr {
	a, ok := p.Type.(*ir.Array)
	if !ok {
		return bad
	}
	out := &ir.VariadicArgs{T: a, Mode: p.VariadicMode, Generic: p.VariadicGeneric}
	for _, arg := range args {
		spread, isSpread := arg.(*syntax.Spread)
		source, want := arg, a.Elem
		if isSpread {
			source, want = spread.X, a
		}
		x := c.expr(source, want)
		c.assignable(x, want, arg.ExprPos())
		if p.VariadicMode == "*" {
			x = c.consume(x, owner, arg.ExprPos())
		} else {
			if p.VariadicMode == "&" {
				exclusiveView := false
				if v, ok := x.(*ir.VarRef); ok {
					exclusiveView = isSpread && v.Var.Variadic && v.Var.VariadicMode == "&"
				}
				if !exclusiveView {
					c.mutable(x, arg.ExprPos())
				}
			}
			c.borrowArrow(x, arg.ExprPos())
			c.borrowArgument(x, p.VariadicMode, arg.ExprPos())
		}
		inputParam := &ir.Var{Type: x.Type(), Mode: p.VariadicMode, Generic: p.VariadicGeneric && !isSpread}
		v := &ir.Var{Name: c.freshName("variadic"), Type: x.Type(), Param: p.VariadicMode != "*", Mode: p.VariadicMode, Generic: inputParam.Generic}
		if isSpread && p.VariadicMode != "*" {
			if source, ok := x.(*ir.VarRef); ok && source.Var.Variadic {
				v.Variadic, v.VariadicMode, v.VariadicGeneric = true, source.Var.VariadicMode, source.Var.VariadicGeneric
				*inputParam = *v
			}
		}
		out.Prepare = append(out.Prepare, &ir.VariadicInput{Var: v, Value: x, Param: inputParam})
		x = &ir.VarRef{Var: v}
		out.Elems = append(out.Elems, x)
		out.Spread = append(out.Spread, isSpread)
	}
	return out
}

func normalizeVariadic(v *ir.Var) {
	if !v.Variadic {
		return
	}
	a, ok := v.Type.(*ir.Array)
	if !ok {
		return
	}
	if ir.IsPrimitive(a.Elem) && !ir.IsText(a.Elem) && v.VariadicMode == "&" {
		v.VariadicMode = ""
		v.Mode = ""
	}
}
