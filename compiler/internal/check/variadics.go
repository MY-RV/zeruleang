package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) validateVariadics(ps []*syntax.Param) {
	seen := false
	for i, p := range ps {
		if !p.Variadic {
			continue
		}
		if seen {
			c.errf(p.Pos, "solo se permite un parámetro variádico")
		}
		seen = true
		if i != len(ps)-1 {
			c.errf(p.Pos, "el parámetro variádico debe ser el último")
		}
		if p.Type == nil {
			c.errf(p.Pos, "el parámetro variádico necesita un tipo T[]")
			continue
		}
		if p.Type.Mark != "" {
			c.errf(p.Pos, "el variádico es de lectura; usa ...%s: T[] sin %s", p.Name, p.Type.Mark)
		}
		t := c.paramType(p.Type)
		if _, ok := t.(*ir.Array); !ok {
			c.errf(p.Pos, "el parámetro variádico necesita un tipo T[]")
		}
	}
}
func (c *checker) variadicArgs(args []syntax.Expr, p *ir.Var, owner string) ir.Expr {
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
			x = c.consumeCall(x, owner, arg.ExprPos())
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
			if v, path := place(x); v != nil {
				c.checkLoans(v, path, p.VariadicMode, arg.ExprPos())
				c.loans = append(c.loans, loan{v: v, path: path, mode: p.VariadicMode})
			}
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
