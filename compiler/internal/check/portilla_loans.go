package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

// Prestar una portilla no produce una manija dueña. En un genérico
// diferimos el diagnóstico hasta conocer el tipo que intenta guardarse.
func (c *checker) checkPortLoanMove(t ir.Type, pos syntax.Pos) bool {
	if ir.HandleName(t) == "RefLock" {
		c.errf(pos, "cannot store a borrowed gate; use clone")
		return false
	}
	if p, ok := t.(*ir.TypeParam); ok {
		c.paramUses[parameterUse{fn: c.cloneOwner, param: p, use: storeLoan}] = true
	}
	return true
}
