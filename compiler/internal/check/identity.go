package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) identity(e *syntax.Binary) ir.Expr {
	x := c.identityOperand(e.X)
	defer c.hold(x)()
	y := c.identityOperand(e.Y)
	if x.Type() == ir.Invalid || y.Type() == ir.Invalid {
		return bad
	}
	if x.Type() != y.Type() {
		c.errf(e.Pos, "=== necesita lugares del mismo tipo; llegaron %s y %s", x.Type(), y.Type())
		return bad
	}
	return &ir.Binary{Op: "===", X: x, Y: y, T: ir.Bool}
}

func (c *checker) identityOperand(e syntax.Expr) ir.Expr {
	// nil por sí solo no designa ningún lugar, aunque el otro operando sea opcional.
	var x ir.Expr = bad
	if _, nilLiteral := unparen(e).(*syntax.NilLit); !nilLiteral {
		x = c.expr(e, ir.Invalid)
		if x.Type() == ir.Invalid || identityPlace(x) {
			return x
		}
	}
	c.errf(e.ExprPos(), "=== compara direcciones; guarda el valor temporal en una variable")
	return bad
}

func identityPlace(x ir.Expr) bool {
	switch x := x.(type) {
	case *ir.FieldRef:
		return identityPlace(x.X)
	case *ir.Unwrap:
		return identityPlace(x.X)
	case *ir.Index:
		return (x.X.Type().Kind() == ir.KArray || ir.IsText(x.X.Type())) && identityPlace(x.X)
	default:
		return addressable(x)
	}
}
