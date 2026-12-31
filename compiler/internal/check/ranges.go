package check

import (
	"go/constant"
	"go/token"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

func (c *checker) warnEmptyRange(lo, hi ir.Expr, pos syntax.Pos) {
	a, b := c.integerConstant(lo, pos), c.integerConstant(hi, pos)
	if a != nil && b != nil && constant.Compare(constantValue(a), token.GTR, constantValue(b)) {
		c.warnf(pos, "range bounds are reversed; the range is empty")
	}
}
