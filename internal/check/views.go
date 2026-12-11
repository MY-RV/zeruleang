package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) viewOf(x ir.Expr) (*ir.BorrowResult, []loan) {
	switch x := x.(type) {
	case *ir.Slice:
		return c.sourceView(x.X, x.Pos)
	case *ir.StringCall:
		if x.View {
			return c.sourceView(x.X, x.Pos)
		}
	case *ir.ConstantRef:
		if x.Decl.Value != nil && x.Type() == ir.String {
			return &ir.BorrowResult{Static: true}, nil
		}
		return nil, nil
	case *ir.ViewValue:
		return c.viewOf(x.X)
	case *ir.VarRef:
		if x.Var.IsView {
			return &ir.BorrowResult{Static: c.st.staticViews[x.Var]}, c.st.viewLoans[x.Var]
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
			if _, deps := c.viewOf(input); len(deps) > 0 {
				loans = append(loans, deps...)
			} else if v, path := place(input); v != nil {
				loans = append(loans, loan{v, path, ""})
			}
		}
		return b, loans
	}
	return nil, nil
}
func (c *checker) bindView(v *ir.Var, x ir.Expr) bool {
	b, loans := c.viewOf(x)
	delete(c.st.staticViews, v)
	if b == nil {
		return false
	}
	v.IsView = true
	if b.Static {
		if c.st.staticViews == nil {
			c.st.staticViews = map[*ir.Var]bool{}
		}
		c.st.staticViews[v] = true
	}
	c.st.viewLoans[v] = loans
	return true
}
func (c *checker) returnView(x ir.Expr, pos syntax.Pos) ir.Expr {
	b, loans := c.viewOf(x)
	if b == nil {
		if c.fn.ReturnBorrow != nil {
			if _, ok := x.(*ir.Str); ok {
				return &ir.ViewValue{X: x}
			}
			c.errf(pos, "todavía no: mezclar retornos propios y vistas; devuelve clone en todos los caminos")
		}
		return c.consume(x, "return", pos)
	}
	inputs := 0
	if c.fn.Receiver != nil && c.fn.Receiver.Mode != "*" && (!ir.IsCopy(c.fn.Receiver.Type) || c.fn.Receiver.Type.Kind() == ir.KStruct) {
		inputs++
	}
	for _, param := range c.fn.Params {
		if param.Mode != "*" && (!ir.IsCopy(param.Type) || param.Type.Kind() == ir.KStruct) {
			inputs++
		}
	}
	if inputs >= 2 {
		c.errf(pos, "devuelve un valor: con varios préstamos de entrada no se sabe de cuál viene; usa clone")
		return &ir.Clone{X: x}
	}
	result := &ir.BorrowResult{Static: len(loans) == 0}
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

func (c *checker) sourceView(x ir.Expr, pos ir.SourcePos) (*ir.BorrowResult, []loan) {
	if a := sharedAccessOf(x); a != nil && ir.IsText(x.Type()) && !c.hasLock(a) {
		c.errf(syntax.Pos{Line: pos.Line, Col: pos.Col}, "una vista de texto compartido necesita lock; usa toByte/toRune o una conversión para copiar")
		return &ir.BorrowResult{}, nil
	}
	if b, loans := c.viewOf(x); b != nil {
		return b, loans
	}
	if v, path := place(x); v != nil {
		return &ir.BorrowResult{}, []loan{{v, path, ""}}
	}
	if _, ok := x.(*ir.Str); ok {
		return &ir.BorrowResult{Static: true}, nil
	}
	c.errf(syntax.Pos{Line: pos.Line, Col: pos.Col}, "la vista necesita un dueño con nombre; guarda el text o array antes de recortarlo")
	return &ir.BorrowResult{}, nil
}
