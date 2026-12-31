package check

import (
	"slices"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

// La rama presente presta el lugar original. El nombre temporal del patrón
// no es un origen que pueda acompañar al resultado fuera de esa rama.
func (c *checker) optionalLoan(x *ir.OptionalCall) (*ir.BorrowResult, []loan) {
	borrow := &ir.BorrowResult{Sources: []int{-1}, Mutable: true}
	fn := &ir.Func{Receiver: &ir.Var{Mode: "&"}}
	return c.callView(&ir.Call{Receiver: x.X, Func: fn}, borrow)
}

func optionalLoanRoot(x ir.Expr) ir.Expr {
	for {
		if ir.OptionalMutableLoan(x) || ir.OptionalReadLoan(x) {
			return x
		}
		switch node := x.(type) {
		case *ir.Unwrap:
			x = node.X
		case *ir.FieldRef:
			x = node.X
		case *ir.Index:
			x = node.X
		default:
			return nil
		}
	}
}

func (c *checker) optionalLoanOrigins(x ir.Expr) []loan {
	_, loans := c.viewOf(x)
	if ref, ok := x.(*ir.VarRef); ok && !ref.Var.OptionalReadView {
		return append(slices.Clone(loans), loan{v: ref.Var, mode: "&"})
	}
	return loans
}

func (c *checker) optionalLoanCopy(x ir.Expr, p syntax.Pos) ir.Expr {
	if ir.IsCopy(x.Type()) {
		return x
	}
	if !ir.IsCloneable(x.Type()) {
		c.errf(p, "borrowed result cannot be cloned; check the optional and use the borrowed value")
		return x
	}
	return c.needClone(x, p, "borrowed optional needs an owned value here")
}
