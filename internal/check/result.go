package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) resultDestructure(s *syntax.MultiStmt, value ir.Expr, t *ir.Result) ir.Stmt {
	if s.Group {
		c.errf(s.Pos, "abre Result con valor, error := …")
		return nil
	}
	names := s.Names
	var paths [][]int
	var types []ir.Type
	if len(s.Patterns) != 0 {
		if len(s.Patterns) != 2 || len(s.Patterns[1].Elems) != 0 {
			c.errf(s.Pos, "abre Result en dos lugares: valor y error")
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
				c.errf(s.Pos, "usa una tupla del mismo tamaño que el valor de Result (%s)", t)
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
			c.errf(s.Pos, "abre Result en dos lugares: valor y error")
			return nil
		}
		paths = [][]int{nil}
		types = []ir.Type{resultPresence(t.Elem)}
	}
	types = append(types, ir.OptionalOf(ir.Error))
	open := &ir.ResultOpen{X: c.consume(value, "desarmar", s.Pos), Paths: paths, T: ir.TupleOf(types...)}
	binding := *s
	binding.Names = names
	stmt := c.multiValue(&binding, open)
	if out, ok := stmt.(*ir.Destructure); ok {
		err := out.Vars[len(out.Vars)-1]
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

func (c *checker) returnResult(x ir.Expr, want ir.Type, pos syntax.Pos) ir.Expr {
	if t, ok := x.Type().(*ir.Result); ok && pairType(want) {
		pair := ir.TupleOf(resultPresence(t.Elem), ir.OptionalOf(ir.Error))
		if pair == want {
			return &ir.ResultOpen{X: c.consume(x, "return", pos), Paths: [][]int{nil}, T: pair}
		}
	}
	return x
}
