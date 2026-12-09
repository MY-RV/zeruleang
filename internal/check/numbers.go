package check

import (
	"fmt"
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func widenNumber(x ir.Expr, want ir.Type) ir.Expr {
	if x.Type() != want && ir.CanWiden(x.Type(), want) {
		return &ir.NumberWiden{X: x, T: want}
	}
	return x
}
func widenOperands(x, y ir.Expr) (ir.Expr, ir.Expr) {
	if ir.CanWiden(x.Type(), y.Type()) {
		x = widenNumber(x, y.Type())
	} else if ir.CanWiden(y.Type(), x.Type()) {
		y = widenNumber(y, x.Type())
	}
	return x, y
}
func numericHint(x ir.Expr, want ir.Type) string {
	name := "<expr>"
	switch x := x.(type) {
	case *ir.VarRef:
		name = x.Var.Name
	case *ir.ConstantRef:
		name = x.Decl.Name
	case *ir.Const:
		name = x.Text
	}
	return fmt.Sprintf("convierte con as: %s as %s", name, want)
}
func (c *checker) numericMismatch(p syntax.Pos, message string, x, y ir.Expr) {
	if ir.IsNumeric(x.Type()) && ir.IsNumeric(y.Type()) {
		c.errf(p, message+"; %s", x.Type(), y.Type(), numericHint(y, x.Type()))
	} else {
		c.errf(p, message, x.Type(), y.Type())
	}
}
func (c *checker) numberAs(e *syntax.AsExpr, target ir.Type) ir.Expr {
	x := c.readShared(c.expr(e.X, ir.Invalid), e.X.ExprPos())
	from := x.Type()
	if from == ir.Invalid {
		return bad
	}
	if from == ir.String || ir.IsInt(from) && ir.IsInt(target) || ir.CanWiden(from, target) {
		return &ir.NumberLookup{X: x, T: target}
	}
	c.errf(e.Pos, "todavía no: as de %s a %s", from, target)
	return bad
}
