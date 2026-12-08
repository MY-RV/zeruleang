package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) externalView(x ir.Expr) (*ir.BorrowResult, []loan) {
	switch x := x.(type) {
	case *ir.ConstantRef:
		return x.Decl.ReturnBorrow, nil
	case *ir.ViewValue:
		return c.externalView(x.X)
	case *ir.VarRef:
		if x.Var.ExternalView {
			return &ir.BorrowResult{Mutable: x.Var.ViewMutable}, c.st.externalLoans[x.Var]
		}
	case *ir.Call:
		b := x.Func.ReturnBorrow
		if b == nil {
			return nil, nil
		}
		var loans []loan
		for _, index := range b.Sources {
			input := x.Receiver
			if index >= 0 {
				if index >= len(x.Args) {
					continue
				}
				input = x.Args[index]
			}
			if input == nil {
				continue
			}
			if _, deps := c.externalView(input); len(deps) > 0 {
				loans = append(loans, deps...)
			} else if v, path := place(input); v != nil {
				mode := ""
				if b.Mutable {
					mode = "&"
				}
				loans = append(loans, loan{v, path, mode})
			}
		}
		return b, loans
	}
	return nil, nil
}
func (c *checker) bindExternalView(v *ir.Var, x ir.Expr) bool {
	b, loans := c.externalView(x)
	if b == nil {
		return false
	}
	v.ExternalView = true
	v.ViewMutable = b.Mutable
	c.st.externalLoans[v] = loans
	return true
}
func (c *checker) externalReturn(x ir.Expr, pos syntax.Pos) ir.Expr {
	b, loans := c.externalView(x)
	if b == nil {
		if c.fn.ReturnBorrow != nil {
			if _, ok := x.(*ir.Str); ok {
				return &ir.ViewValue{X: x}
			}
			c.errf(pos, "todavía no: mezclar retornos propios y vistas; devuelve clone en todos los caminos")
		}
		return c.consume(x, "return", pos)
	}
	result := &ir.BorrowResult{Static: len(loans) == 0, Mutable: b.Mutable}
	for _, l := range loans {
		index := -2
		if l.v == c.fn.Receiver && l.v.Mode != "*" {
			index = -1
		}
		for i, p := range c.fn.Params {
			if p == l.v && p.Mode != "*" {
				index = i
			}
		}
		if index == -2 {
			c.errf(pos, "la vista depende de %s local; devuelve clone para conservar el valor", l.v.Name)
			continue
		}
		seen := false
		for _, old := range result.Sources {
			seen = seen || old == index
		}
		if !seen {
			result.Sources = append(result.Sources, index)
		}
	}
	if c.fn.ReturnBorrow == nil {
		c.fn.ReturnBorrow = result
		c.concreteChanged = true
	} else {
		for _, index := range result.Sources {
			seen := false
			for _, old := range c.fn.ReturnBorrow.Sources {
				seen = seen || old == index
			}
			if !seen {
				c.fn.ReturnBorrow.Sources = append(c.fn.ReturnBorrow.Sources, index)
				c.concreteChanged = true
			}
		}
		c.fn.ReturnBorrow.Static = c.fn.ReturnBorrow.Static && result.Static
	}
	return &ir.ViewValue{X: x}
}
