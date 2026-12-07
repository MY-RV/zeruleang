package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) resolveType(te *syntax.TypeExpr) ir.Type {
	if len(te.Elems) > 0 {
		ts := make([]ir.Type, len(te.Elems))
		for i, e := range te.Elems {
			ts[i] = c.resolveType(e)
		}
		return ir.TupleOf(ts...)
	}
	if te.Mark != "" {
		c.errf(te.Pos, "todavía no: %s en tipos (préstamo exclusivo / valor)", te.Mark)
		return ir.Invalid
	}
	t, ok := ir.Lookup(te.Name)
	if !ok {
		c.errf(te.Pos, "tipo desconocido %s", te.Name)
		return ir.Invalid
	}
	if te.Optional {
		return ir.OptionalOf(t)
	}
	return t
}
