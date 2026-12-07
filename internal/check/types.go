package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) resolveType(te *syntax.TypeExpr) ir.Type {
	if te.Mark != "" {
		c.errf(te.Pos, "todavía no: %s en tipos (préstamo exclusivo / valor)", te.Mark)
		return ir.Invalid
	}
	if te.Optional {
		c.errf(te.Pos, "todavía no: opcionales %s?", te.Name)
		return ir.Invalid
	}
	t, ok := ir.Lookup(te.Name)
	if !ok {
		c.errf(te.Pos, "tipo desconocido %s", te.Name)
		return ir.Invalid
	}
	return t
}
