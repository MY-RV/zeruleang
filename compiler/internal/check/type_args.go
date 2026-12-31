package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

// Una marca en un callback ya describe cómo se lo llama. Las demás
// apariciones de & aquí son parte de la identidad de la instancia.
func (c *checker) valueTypeArg(arg *syntax.TypeExpr) ir.Type {
	if arg.Mark != "&" || arg.Function {
		return c.resolveType(arg)
	}
	elem := c.paramType(arg)
	if elem == ir.Invalid {
		return elem
	}
	if elem == ir.Void || elem.Kind() == ir.KGroup {
		c.errf(arg.Pos, "exclusive borrow needs a value type")
		return ir.Invalid
	}
	return ir.ExclusiveOf(elem)
}
