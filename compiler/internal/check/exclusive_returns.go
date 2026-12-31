package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

// El préstamo conserva el receptor completo aunque cada return elija otra parte.
func (c *checker) exclusiveReturn(x ir.Expr, pos syntax.Pos) {
	if x.Type() == ir.Invalid || x.Type() == ir.Never {
		return
	}
	if cond, ok := x.(*ir.Cond); ok {
		c.exclusiveReturn(cond.A, pos)
		c.exclusiveReturn(cond.B, pos)
		return
	}
	if x.Type() != c.fn.Ret {
		c.errf(pos, "exclusive return expected &%s, got %s", c.fn.Ret, x.Type())
		return
	}
	if ir.OptionalMutableLoan(x) {
		c.errf(pos, "exclusive return needs to borrow the whole optional; return a place in this")
		return
	}
	if !c.fromReceiver(x) {
		if c.fn.Ret == c.fn.Receiver.Type {
			c.errf(pos, "exclusive return must return this or a part of this")
		} else {
			c.errf(pos, "exclusive return must be &%s or a part of this of type %s", c.fn.Receiver.Type, c.fn.Ret)
		}
		return
	}
	c.mutable(x, pos)
}

// Solo un método que también presta en exclusiva conserva el origen de una
// llamada. Un método que fabrica otro valor no sirve, aunque reciba this.
func (c *checker) fromReceiver(x ir.Expr) bool {
	switch x := x.(type) {
	case *ir.VarRef:
		if x.Var == c.fn.Receiver {
			return true
		}
		// Al volver a prestar se conservan los orígenes y también los
		// nombres intermedios. Todas las ramas deben partir de this.
		receiver := false
		for _, l := range c.st.viewLoans[x.Var] {
			if l.mode != "&" || l.v == nil || l.v != c.fn.Receiver && !l.v.MutableView {
				return false
			}
			receiver = receiver || l.v == c.fn.Receiver
		}
		return x.Var.MutableView && receiver
	case *ir.FieldRef:
		return c.fromReceiver(x.X)
	case *ir.Index:
		return x.X.Type().Kind() == ir.KArray && c.fromReceiver(x.X)
	case *ir.Unwrap:
		return c.fromReceiver(x.X)
	case *ir.Call:
		return x.Func.ReturnBorrow != nil && x.Func.ReturnBorrow.Mutable && c.fromReceiver(x.Receiver)
	case *ir.OptionalCall:
		return x.Exclusive && c.fromReceiver(x.X)
	}
	return false
}
