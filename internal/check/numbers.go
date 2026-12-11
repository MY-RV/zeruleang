package check

import (
	"fmt"
	"go/constant"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) checkDivisor(value ir.Expr, pos syntax.Pos) {
	if c.checkedBody == nil || c.checkedBody != c.fn || !ir.IsInt(value.Type()) {
		return
	}
	expr := constantIntegerTree(value)
	if expr == nil {
		return
	}
	// Folding mutates its input. Fold the copy and leave argument evaluation
	// and diagnostics for runtime limitations in the original expression.
	probe := checker{}
	folded := probe.foldConstant(expr, pos)
	if n := constantValue(folded); n != nil && n.Kind() == constant.Int && constant.Sign(n) == 0 {
		c.errf(pos, "división por cero; usa un divisor distinto de cero")
	}
}

func constantIntegerTree(x ir.Expr) ir.Expr {
	if !ir.IsInt(x.Type()) {
		return nil
	}
	switch n := x.(type) {
	case *ir.Const, *ir.ConstantRef:
		return x
	case *ir.NumberWiden:
		if operand := constantIntegerTree(n.X); operand != nil {
			return &ir.NumberWiden{X: operand, T: n.T}
		}
	case *ir.Unary:
		if operand := constantIntegerTree(n.X); operand != nil {
			return &ir.Unary{X: operand, Op: n.Op}
		}
	case *ir.Binary:
		if n.Protocol == nil {
			left, right := constantIntegerTree(n.X), constantIntegerTree(n.Y)
			if left != nil && right != nil {
				return &ir.Binary{Op: n.Op, X: left, Y: right, T: n.T}
			}
		}
	}
	return nil
}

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
	if ir.IsText(from) || ir.IsInt(from) && ir.IsInt(target) || ir.CanWiden(from, target) {
		return &ir.NumberLookup{X: x, T: target}
	}
	c.errf(e.Pos, "todavía no: as de %s a %s", from, target)
	return bad
}
