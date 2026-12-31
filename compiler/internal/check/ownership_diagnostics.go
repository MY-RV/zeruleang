package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

func (c *checker) cloneValueError(t ir.Type, p syntax.Pos) {
	switch {
	case t.Kind() == ir.KYield:
		c.errf(p, "Yield cannot be cloned; create another iterator from the same source")
	case containsOwnedYield(t):
		c.errf(p, "%s contains a Yield that cannot be cloned; create another iterator from the same source", t)
	case ir.ContainsOwned(t, func(t ir.Type) bool { return t.Kind() == ir.KFunction }):
		c.errf(p, "%s stores a function whose signature does not guarantee cloneable captures; construct another value with an owned function", t)
	default:
		c.errf(p, "%s cannot be cloned; use the original value", t)
	}
}

func (c *checker) borrowedOwnershipError(x ir.Expr, p syntax.Pos) {
	switch {
	case indexed(x):
		c.errf(p, "cannot take ownership of a borrowed element of type %s; extract it with an operation that moves it out", x.Type())
	case x.Type().Kind() == ir.KFunction:
		c.errf(p, "cannot take ownership of a borrowed function; take it with `*` if you need to keep it")
	default:
		c.errf(p, "cannot take ownership of a borrowed %s; take it with `*` or use it directly from its owner", x.Type())
	}
}
