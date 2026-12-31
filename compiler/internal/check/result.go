package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

func (c *checker) warnIgnoredResult(x ir.Expr, arrow bool, p syntax.Pos) {
	// Como sentencias, lock y checked pueden perder el envoltorio Result
	// en la IR aunque se haya descartado el resultado en el fuente.
	_, lock := x.(*ir.Lock)
	block, plain := x.(*ir.BlockExpr)
	if lock || plain && block.CheckedScope || x.Type().Kind() == ir.KResult {
		if arrow {
			_, code := c.file.ExpressionAt(p)
			if code == "" {
				code = "…"
			}
			c.warnf(p, "unused Result; write => { _ := %s }", code)
			return
		}
		if c.blockReturn != nil && c.blockReturn.directDefer {
			if _, wait := x.(*ir.TaskJoin); wait {
				c.warnf(p, "unused Result; discard it inside a block, as in defer { _ := t.wait() }")
			} else {
				c.warnf(p, "unused Result; discard it inside a block, as in defer { _ := f() }")
			}
			return
		}
		c.warnf(p, "unused Result; use _ := to discard it")
	}
}

func (c *checker) resultDestructure(s *syntax.MultiStmt, value ir.Expr, t *ir.Result) ir.Stmt {
	if s.Group {
		c.errf(s.Pos, "unpack Result with value, error := …")
		return nil
	}
	names := s.Names
	var paths [][]int
	var types []ir.Type
	if len(s.Patterns) != 0 {
		if len(s.Patterns) != 2 || len(s.Patterns[1].Elems) != 0 {
			c.errf(s.Pos, "unpack Result into two places: value and error")
			return nil
		}
		var flatten func(*syntax.TuplePattern, ir.Type, []int) bool
		flatten = func(p *syntax.TuplePattern, t ir.Type, path []int) bool {
			if len(p.Elems) == 0 {
				names = append(names, p.Name)
				paths = append(paths, path)
				types = append(types, resultPresence(t))
				return true
			}
			tuple, ok := t.(*ir.Tuple)
			if !ok || len(tuple.Elems) != len(p.Elems) {
				c.errf(s.Pos, "use a tuple with the same length as the Result value (%s)", t)
				return false
			}
			for i, elem := range p.Elems {
				next := append(append([]int(nil), path...), i)
				if !flatten(elem, tuple.Elems[i], next) {
					return false
				}
			}
			return true
		}
		if !flatten(s.Patterns[0], t.Elem, nil) {
			return nil
		}
		names = append(names, s.Patterns[1].Name)
	} else {
		if len(names) != 2 {
			c.errf(s.Pos, "unpack Result into two places: value and error")
			return nil
		}
		paths = [][]int{nil}
		types = []ir.Type{resultPresence(t.Elem)}
	}
	types = append(types, ir.OptionalOf(c.errorType))
	receipts := c.st.timedReceipts(value)
	open := &ir.ResultOpen{X: c.consume(value, transferPurpose{kind: moveDestructure}, s.Pos), Paths: paths, T: ir.TupleOf(types...)}
	binding := *s
	binding.Names = names
	stmt := c.multiValue(&binding, open)
	if out, ok := stmt.(*ir.Destructure); ok {
		err := out.Vars[len(out.Vars)-1]
		c.st.bindTimedWait(receipts, out.Vars)
		if m, ok := value.(*ir.ManualLock); ok {
			c.bindActive(m, out.Vars[0], err, s)
		}
		for i, v := range out.Vars[:len(out.Vars)-1] {
			if v.Type.Kind() == ir.KOptional && v.Type == types[i] && err.Type == types[len(types)-1] {
				c.linkPair(v, err)
			}
		}
	}
	return stmt
}

func resultPresence(t ir.Type) ir.Type {
	if t == ir.Void {
		return t
	}
	return ir.ResultPresence(t)
}

func (c *checker) linkPair(a, b *ir.Var) {
	if a.Name != "_" && b.Name != "_" {
		c.st.pairs[pairLink{absent: a, present: b}] = true
		c.st.pairs[pairLink{absent: b, present: a}] = true
	}
}

// Un Result sin valor solo puede dar un error, así que un nombre basta:
// err := t.wait(), err := m.trySet(k, v) o una función propia.
func (c *checker) openVoidResult(x ir.Expr) ir.Expr {
	if t, ok := x.Type().(*ir.Result); ok && t.Elem == ir.Void {
		switch x.(type) {
		case *ir.Lock, *ir.TaskJoin, *ir.Call:
			return &ir.ResultOpen{X: x, T: ir.OptionalOf(c.errorType)}
		}
	}
	return x
}

func (c *checker) ownedReturnExpr(e syntax.Expr, want ir.Type) ir.Expr {
	if b := c.fn.ReturnBorrow; b != nil && b.Mutable {
		defer c.writing(e)()
	}
	t, ok := want.(*ir.Result)
	if !ok {
		return c.ownedExpr(e, want)
	}
	if pair, ok := unparen(e).(*syntax.TupleExpr); ok {
		if len(pair.Elems) != 2 {
			c.errf(pair.Pos, "to return %s, use return value, nil or return nil, error", t)
			return bad
		}
		value, failure := pair.Elems[0], pair.Elems[1]
		_, noValue := unparen(value).(*syntax.NilLit)
		if _, absent := unparen(failure).(*syntax.NilLit); absent {
			if noValue && t.Elem == ir.Void {
				return &ir.ResultValue{T: t}
			}
			x := c.ownedExpr(value, t.Elem)
			c.assignable(x, t.Elem, value.ExprPos())
			return &ir.ResultValue{X: x, T: t}
		}
		if noValue {
			x := c.ownedExpr(failure, c.errorType)
			c.assignable(x, c.errorType, failure.ExprPos())
			return &ir.ResultValue{X: x, T: t, Failed: true}
		}
		c.errf(pair.Pos, "to return %s, use return value, nil or return nil, error", t)
		return bad
	}
	if t.Elem != ir.Void {
		return c.ownedExpr(e, want)
	}
	if _, empty := unparen(e).(*syntax.NilLit); empty {
		return &ir.ResultValue{T: t}
	}
	// Keep the Result hint for calls that infer their result from the return
	// type, and pass the Error hint through expressions known to return Error.
	hint := want
	if got := c.typeHint(e); got == c.errorType {
		hint = c.errorType
	}
	x := c.ownedExpr(e, hint)
	// A bare Result (or an expression that never returns) still follows
	// ordinary return checking, including inference against Result<void>.
	if x.Type().Kind() == ir.KResult || x.Type() == ir.Never || x.Type() == ir.Invalid {
		return x
	}
	x = c.promote(x, c.errorType, e.ExprPos())
	c.assignable(x, c.errorType, e.ExprPos())
	return &ir.ResultValue{X: x, T: t, Failed: true}
}

func (c *checker) returnResult(x ir.Expr, want ir.Type, pos syntax.Pos) ir.Expr {
	if t, ok := x.Type().(*ir.Result); ok && pairType(want) {
		pair := ir.TupleOf(resultPresence(t.Elem), ir.OptionalOf(c.errorType))
		if pair == want {
			return &ir.ResultOpen{X: c.consume(x, transferPurpose{kind: moveReturn}, pos), Paths: [][]int{nil}, T: pair}
		}
	}
	return x
}

// Only record a complementary pair when the writes establish opposite
// presence. The flow merge keeps that relation only if every live path agrees.
func (c *checker) recordOptionalWrite(v *ir.Var, value ir.Expr) {
	if v.Type.Kind() != ir.KOptional || v.Name == "_" {
		return
	}
	present := false
	switch value.(type) {
	case *ir.Some:
		present = true
	case *ir.Nil:
	default:
		return
	}
	if c.st.writtenPresence == nil {
		c.st.writtenPresence = map[*ir.Var]bool{}
	}
	for other, otherPresent := range c.st.writtenPresence {
		if other != v && present != otherPresent && (v.Type == ir.OptionalOf(c.errorType) || other.Type == ir.OptionalOf(c.errorType)) {
			c.linkPair(v, other)
		}
	}
	c.st.writtenPresence[v] = present
}

func (c *checker) pairPartners(x ir.Expr) []*ir.Var {
	ref, ok := x.(*ir.VarRef)
	if !ok || ref.Type().Kind() != ir.KOptional {
		return nil
	}
	var partners []*ir.Var
	for pair := range c.st.pairs {
		if pair.absent == ref.Var && c.st.pairs[pairLink{pair.present, ref.Var}] {
			partners = append(partners, pair.present)
		}
	}
	return partners
}

func (c *checker) provenTuple(e *syntax.TupleExpr) bool {
	if len(e.Elems) != 2 {
		return false
	}
	a, ok := unparen(e.Elems[0]).(*syntax.Ident)
	if !ok {
		return false
	}
	b, ok := unparen(e.Elems[1]).(*syntax.Ident)
	if !ok {
		return false
	}
	left, right := c.lookup(a.Name), c.lookup(b.Name)
	return left != nil && right != nil && right.v.Type == ir.OptionalOf(c.errorType) && c.st.pairs[pairLink{left.v, right.v}] && c.st.pairs[pairLink{right.v, left.v}]
}
