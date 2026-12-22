package check

import (
	"go/constant"
	"go/token"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) warnEmptyRange(lo, hi ir.Expr, pos syntax.Pos) {
	a, b := c.integerConstant(lo, pos), c.integerConstant(hi, pos)
	if a != nil && b != nil && constant.Compare(constantValue(a), token.GTR, constantValue(b)) {
		c.warnf(pos, "el rango tiene los extremos al revés y no recorre nada")
	}
}
