package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) resolveType(te *syntax.TypeExpr) ir.Type {
	if te.Group {
		if te.Mark != "" || te.Optional {
			c.errf(te.Pos, "un grupo no lleva marcas ni ?; marca sus campos")
		}
		return c.groupType(te)
	}
	if alias := c.aliases[te.Name]; alias != nil {
		if te.Mark != "" || te.Optional {
			c.errf(te.Pos, "un grupo no lleva marcas ni ?; marca sus campos")
			return ir.Invalid
		}
		if c.aliasActive[te.Name] {
			c.errf(te.Pos, "forma de grupo circular: %s", te.Name)
			return ir.Invalid
		}
		if t := c.aliasTypes[te.Name]; t != nil {
			return t
		}
		c.aliasActive[te.Name] = true
		t := c.resolveType(alias)
		delete(c.aliasActive, te.Name)
		c.aliasTypes[te.Name] = t
		return t
	}

	if len(te.Elems) > 0 {
		ts := make([]ir.Type, len(te.Elems))
		for i, e := range te.Elems {
			ts[i] = c.resolveType(e)
			if ts[i].Kind() == ir.KGroup {
				c.errf(e.Pos, "un grupo solo se devuelve como grupo; desarma sus campos")
				ts[i] = ir.Invalid
			}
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
		if elem.Kind() == ir.KGroup {
			c.errf(te.Pos, "un grupo no se guarda en arrays; usa un struct")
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
	if te.Optional && t.Kind() == ir.KGroup {
		c.errf(te.Pos, "un grupo no puede ser opcional; usa un struct")
		return ir.Invalid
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
