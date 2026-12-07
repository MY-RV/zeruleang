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
	var t ir.Type
	if te.Elem != nil {
		elem := c.resolveType(te.Elem)
		if elem == ir.Invalid {
			return ir.Invalid
		}
		t = ir.ArrayOf(elem)
	} else if st := c.structs[te.Name]; st != nil {
		t = st
	} else {
		var ok bool
		t, ok = ir.Lookup(te.Name)
		if !ok {
			c.errf(te.Pos, "tipo desconocido %s", te.Name)
			return ir.Invalid
		}
	}
	if te.Optional {
		return ir.OptionalOf(t)
	}
	return t
}
func (c *checker) paramType(te *syntax.TypeExpr) ir.Type {
	plain := *te
	plain.Mark = ""
	return c.resolveType(&plain)
}
