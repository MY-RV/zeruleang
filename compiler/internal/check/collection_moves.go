package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

// El cursor de Iterable<T> se puede volver a crear y entrega valores propios.
// Una función libre puede trabajar directamente con la colección y prestarla.
func directCollection(t ir.Type) bool {
	if a, ok := t.(*ir.Array); ok {
		return a.Len != nil || !ir.IsCopy(a.Elem)
	}
	return ir.IsText(t) || ir.CollectionElement(t) != nil
}

// El predicado solo lee el elemento. La entrega es la del arreglo completo,
// antes de evaluar el predicado, y pasa por las comprobaciones ordinarias.
func (c *checker) filterReceiver(x ir.Expr, pos syntax.Pos) ir.Expr {
	v, _ := place(x)
	view, _ := c.viewOf(x)
	if ir.IsCloneable(x.Type()) && (view != nil || indexed(x) || indirectPlace(x) ||
		v != nil && (v.Param && v.Mode != "*" || v.Borrowed || v.Global != nil || c.deferViews[v])) {
		at, name := c.file.ExpressionAt(pos)
		if name == "" && v != nil {
			name = v.Name
		}
		c.errf(at, "filter needs an owned array; use (clone %s).filter(…)", name)
		return x
	}
	return c.consume(x, transferPurpose{kind: moveFilter}, pos)
}

func (c *checker) reusedFilter(name string, m movedAt, pos syntax.Pos) {
	c.errf(pos, "%s no longer has a value: it moved into filter (line %d). Use (clone %s).filter(…) to keep it", name, m.pos.Line, name)
}
