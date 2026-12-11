package check

import (
	"reflect"
	"slices"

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
	case *ir.ViewValue:
		return c.viewOf(x.X)
	case *ir.VarRef:
		if x.Var.IsView {
			return &ir.BorrowResult{Static: c.st.staticViews[x.Var], Mixed: x.Var.MixedView}, c.st.viewLoans[x.Var]
		}
	case *ir.Call:
		b := x.Func.ReturnBorrow
		if b != nil && b.Fields == nil {
			return c.callView(x, b)
		}
	}
	return nil, nil
}

func (c *checker) callView(x *ir.Call, b *ir.BorrowResult) (*ir.BorrowResult, []loan) {
	if b == nil {
		return nil, nil
	}
	var loans []loan
	for _, index := range b.Sources {
		input, param := x.Receiver, x.Func.Receiver
		if index >= 0 && index < len(x.Args) {
			input, param = x.Args[index], x.Func.Params[index]
		}
		if input == nil || param == nil {
			continue
		}
		if value, ok := input.(*ir.InterfaceValue); ok && value.Interface == ir.UTF {
			input = value.X
		}
		if source, deps := c.viewOf(input); source != nil {
			loans = append(loans, deps...)
			if source.Mixed {
				// The borrowed result may point into storage owned by this value.
				loans = append(loans, loan{v: root(input)})
			}
		} else if v, path := place(input); v != nil {
			loans = append(loans, loan{v: v, path: path, mode: param.Mode})
		} else if _, static := input.(*ir.Str); !static {
			loans = append(loans, loan{})
		}
	}
	return &ir.BorrowResult{Static: len(loans) == 0, Mixed: b.Mixed}, loans
}

func (c *checker) bindView(v *ir.Var, x ir.Expr, pos syntax.Pos) bool {
	b, loans := c.viewOf(x)
	if b != nil && b.Mixed {
		if owner, path := place(x); owner != nil {
			b = &ir.BorrowResult{}
			loans = append(slices.Clone(loans), loan{v: owner, path: path})
		}
	}
	return c.bindViewResult(v, b, loans, pos)
}

func (c *checker) bindViewResult(v *ir.Var, b *ir.BorrowResult, loans []loan, pos syntax.Pos) bool {
	delete(c.st.staticViews, v)
	if b == nil {
		return false
	}
	for _, l := range loans {
		if l.v == nil {
			c.errf(pos, "la vista depende de un valor temporal; guarda su dueño antes de prestar")
			break
		}
	}
	v.IsView = true
	v.MixedView = v.MixedView || b.Mixed
	if b.Static {
		if c.st.staticViews == nil {
			c.st.staticViews = map[*ir.Var]bool{}
		}
		c.st.staticViews[v] = true
	}
	c.st.viewLoans[v] = loans
	return true
}

func (c *checker) groupFieldView(x ir.Expr, index int) (*ir.BorrowResult, []loan) {
	switch x := x.(type) {
	case *ir.GroupValue:
		return c.viewOf(x.Elems[index])
	case *ir.Call:
		if b := x.Func.ReturnBorrow; b != nil && b.Fields != nil {
			return c.callView(x, b.Fields[index])
		}
	}
	return nil, nil
}

type returnedBorrow struct {
	pos  syntax.Pos
	view *ir.BorrowResult
	stmt *ir.Return
}

func (c *checker) returnView(x ir.Expr, pos syntax.Pos) ir.Expr {
	if x.Type() != c.fn.Ret {
		return c.consume(x, "return", pos)
	}
	y, result := c.returnedView(x, pos, false)
	if x.Type() != ir.Never {
		c.returnViews = append(c.returnViews, returnedBorrow{pos: pos, view: result})
	}
	return y
}

func (c *checker) finishReturnedViews(fn *ir.Func) {
	result := summarizeViews(c.returnViews)
	if !reflect.DeepEqual(fn.ReturnBorrow, result) {
		fn.ReturnBorrow = result
		c.concreteChanged = true
	}
	for _, ret := range c.returnViews {
		if ambiguousReturn(result, ret.view) {
			c.errf(ret.pos, "devuelve un valor: con varios préstamos de entrada no se sabe de cuál viene; usa clone")
		}
	}
}

func ambiguousReturn(total, b *ir.BorrowResult) bool {
	if total == nil || b == nil {
		return false
	}
	if total.Fields == nil {
		return len(total.Sources) > 1 && len(b.Sources) > 0
	}
	for i, field := range b.Fields {
		if ambiguousReturn(total.Fields[i], field) {
			return true
		}
	}
	return false
}

func (c *checker) returnedView(x ir.Expr, pos syntax.Pos, prepared bool) (ir.Expr, *ir.BorrowResult) {
	switch x := x.(type) {
	case *ir.ViewBlock:
		return x, x.Result
	case *ir.GroupValue:
		fields := make([]*ir.BorrowResult, len(x.Elems))
		for i, elem := range x.Elems {
			x.Elems[i], fields[i] = c.returnedView(elem, pos, x.Prepared)
		}
		return x, groupReturn(fields)
	case *ir.Cond:
		a, first := c.returnedView(x.A, pos, prepared)
		b, second := c.returnedView(x.B, pos, prepared)
		y := &ir.Cond{C: x.C, A: a, B: b}
		if x.A.Type() == ir.Never {
			return y, second
		}
		if x.B.Type() == ir.Never {
			return y, first
		}
		return y, mergeReturnedViews(first, second)
	}
	if g, ok := x.Type().(*ir.Group); ok {
		fields := make([]*ir.BorrowResult, len(g.Types))
		for i := range fields {
			b, loans := c.groupFieldView(x, i)
			fields[i] = c.returnSources(b, loans, pos)
		}
		return x, groupReturn(fields)
	}
	b, loans := c.viewOf(x)
	if b != nil {
		return &ir.ViewValue{X: x, Mixed: b.Mixed}, c.returnSources(b, loans, pos)
	}
	if !prepared {
		x = c.consume(x, "return", pos)
	}
	return x, nil
}

func (c *checker) returnSources(b *ir.BorrowResult, loans []loan, pos syntax.Pos) *ir.BorrowResult {
	if b == nil {
		return nil
	}
	result := &ir.BorrowResult{Static: len(loans) == 0, Mixed: b.Mixed}
	for _, l := range loans {
		if l.v == nil {
			c.errf(pos, "la vista depende de un valor temporal; devuelve clone para conservar el valor")
			continue
		}
		if l.v == c.fn.Receiver && l.v.Mode != "*" {
			result.Sources = append(result.Sources, -1)
			continue
		}
		index := slices.Index(c.fn.Params, l.v)
		if index < 0 || l.v.Mode == "*" {
			c.errf(pos, "la vista depende de %s local; devuelve clone para conservar el valor", l.v.Name)
		} else {
			result.Sources = append(result.Sources, index)
		}
	}
	slices.Sort(result.Sources)
	result.Sources = slices.Compact(result.Sources)
	return result
}

func groupReturn(fields []*ir.BorrowResult) *ir.BorrowResult {
	result := &ir.BorrowResult{Static: true, Fields: fields}
	for _, field := range fields {
		if field != nil {
			result.Static = result.Static && field.Static
			result.Sources = append(result.Sources, field.Sources...)
		}
	}
	slices.Sort(result.Sources)
	result.Sources = slices.Compact(result.Sources)
	for _, field := range fields {
		if field != nil {
			return result
		}
	}
	return nil
}

func mergeReturnedViews(a, b *ir.BorrowResult) *ir.BorrowResult {
	if a == nil && b == nil {
		return nil
	}
	if a == nil {
		a, b = b, a
	}
	if a.Fields != nil || b != nil && b.Fields != nil {
		if a.Fields == nil {
			a, b = b, a
		}
		fields := make([]*ir.BorrowResult, len(a.Fields))
		for i, field := range a.Fields {
			var other *ir.BorrowResult
			if b != nil && b.Fields != nil {
				other = b.Fields[i]
			}
			fields[i] = mergeReturnedViews(field, other)
		}
		return groupReturn(fields)
	}
	result := *a
	if b == nil {
		result.Mixed = true
	} else {
		result.Static = a.Static && b.Static
		result.Mixed = a.Mixed || b.Mixed
		result.Sources = append(slices.Clone(a.Sources), b.Sources...)
		slices.Sort(result.Sources)
		result.Sources = slices.Compact(result.Sources)
	}
	return &result
}

func (c *checker) sourceView(x ir.Expr, pos ir.SourcePos) (*ir.BorrowResult, []loan) {
	if a := sharedAccessOf(x); a != nil && ir.IsText(x.Type()) && !c.hasLock(a) {
		c.errf(syntax.Pos{Line: pos.Line, Col: pos.Col}, "una vista de texto compartido necesita lock; usa toByte/toRune o una conversión para copiar")
		return &ir.BorrowResult{}, nil
	}
	if b, loans := c.viewOf(x); b != nil {
		if b.Mixed {
			return &ir.BorrowResult{}, append(slices.Clone(loans), loan{v: root(x)})
		}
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

func canReturnView(t ir.Type) bool {
	return ir.IsText(t) || t.Kind() == ir.KArray || t.Kind() == ir.KGroup
}

func (c *checker) openViewExpr(x syntax.Expr, t ir.Type, enabled bool) func() {
	prior := c.viewExprs
	c.viewExprs = nil
	if enabled && canReturnView(t) {
		c.viewExprs = map[syntax.Expr]bool{}
		var mark func(syntax.Expr)
		mark = func(x syntax.Expr) {
			switch x := unparen(x).(type) {
			case *syntax.BlockExpr, *syntax.IfExpr, *syntax.SwitchExpr:
				c.viewExprs[x] = true
			case *syntax.Ternary:
				mark(x.A)
				mark(x.B)
			}
		}
		mark(x)
	}
	return func() { c.viewExprs = prior }
}

func summarizeViews(returns []returnedBorrow) *ir.BorrowResult {
	var result *ir.BorrowResult
	for i, ret := range returns {
		if i == 0 {
			result = ret.view
		} else {
			result = mergeReturnedViews(result, ret.view)
		}
	}
	return result
}

func (c *checker) finishViewExpr(ctx *blockReturn, x ir.Expr) ir.Expr {
	if !ctx.returnsView || !canReturnView(x.Type()) {
		return x
	}
	result := summarizeViews(ctx.views)
	if result == nil {
		return x
	}
	for _, ret := range ctx.views {
		ret.stmt.Borrow = result
	}
	return &ir.ViewBlock{X: x, Result: result}
}
