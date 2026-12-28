package check

import (
	"fmt"
	"go/constant"
	"math"
	"math/big"
	"strconv"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

// limitType reconoce i32:MAX y los demás límites de un tipo numérico.
func limitType(e *syntax.Selector) ir.Type {
	id, ok := e.X.(*syntax.Ident)
	if !ok || !e.Associated || e.Name != "MAX" && e.Name != "MIN" {
		return nil
	}
	if t, ok := ir.Lookup(id.Name); ok && ir.IsNumeric(t) {
		return t
	}
	return nil
}

func (c *checker) numberLimit(e *syntax.Selector) ir.Expr {
	t := limitType(e)
	if t == nil {
		return nil
	}
	lower := e.Name == "MIN"
	if ir.IsFloat(t) {
		n := math.MaxFloat64
		if t == ir.F32 {
			n = math.MaxFloat32
		}
		return c.floatLit(e.Pos, strconv.FormatFloat(n, 'g', -1, 64), "", lower, t)
	}
	bits := ir.Bits(t)
	n := new(big.Int)
	switch {
	case !ir.IsSigned(t) && !lower:
		n.Lsh(big.NewInt(1), bits).Sub(n, big.NewInt(1))
	case ir.IsSigned(t):
		n.Lsh(big.NewInt(1), bits-1)
		if !lower {
			n.Sub(n, big.NewInt(1))
		}
	}
	return c.intLit(e.Pos, n.String(), "", lower && ir.IsSigned(t), t)
}

func (c *checker) checkShift(t ir.Type, value ir.Expr, pos syntax.Pos) {
	if !ir.IsBitInteger(value.Type()) {
		if value.Type() != ir.Invalid {
			c.errf(pos, "la cantidad del corrimiento debe ser un entero, hay %s", value.Type())
		}
		return
	}
	if n := c.integerConstant(value, pos); n != nil {
		types := []ir.Type{t}
		if param, ok := t.(*ir.TypeParam); ok {
			// Una cantidad constante debe servir para cada miembro de la lista.
			types = param.ListMembers()
		}
		count, ok := constant.Uint64Val(constantValue(n))
		for _, typ := range types {
			if !ok || count >= uint64(ir.Bits(typ)) {
				c.errf(pos, "corrimiento de %s bits en un %s", n.Text, typ)
				return
			}
		}
	}
}

func (c *checker) checkDivisor(value ir.Expr, pos syntax.Pos) {
	if !ir.IsInt(value.Type()) {
		return
	}
	n := c.integerConstant(value, pos)
	if n != nil && constant.Sign(constantValue(n)) == 0 {
		c.errf(pos, "división por cero; usa un divisor distinto de cero")
	}
}

func (c *checker) integerConstant(value ir.Expr, pos syntax.Pos) *ir.Const {
	if !ir.IsInt(value.Type()) {
		return nil
	}
	return c.numberConstant(value, pos)
}

func (c *checker) numberConstant(value ir.Expr, pos syntax.Pos) *ir.Const {
	expr := c.constantNumberTree(value)
	if expr == nil {
		return nil
	}
	// El plegado modifica el árbol. La copia conserva la evaluación original.
	probe := checker{module: c.module}
	var folded ir.Expr
	if ir.IsFloat(value.Type()) {
		folded = probe.conditionLiteral(expr)
	} else {
		folded = probe.foldConstant(expr, pos)
	}
	n, _ := folded.(*ir.Const)
	if n == nil || n.T != value.Type() || len(probe.errs) != 0 {
		return nil
	}
	return n
}

func (c *checker) checkIndexSign(x ir.Expr, p syntax.Pos) {
	if k := c.integerConstant(x, p); k != nil {
		if n := constantValue(k); n != nil && n.Kind() == constant.Int && constant.Sign(n) < 0 {
			c.errf(p, "un índice no puede ser negativo (%s); usa una posición desde cero", k.Text)
		}
	}
}

func (c *checker) constantNumberTree(x ir.Expr) ir.Expr {
	if !ir.IsNumeric(x.Type()) {
		return nil
	}
	switch n := x.(type) {
	case *ir.VarRef:
		if vi := c.lookup(n.Var.Name); vi != nil && vi.v == n.Var && vi.fixedNumber != nil {
			return vi.fixedNumber
		}
		return nil
	case *ir.Const:
		return x
	case *ir.ConstantRef:
		if v, ok := n.Decl.Value.(*ir.Const); ok {
			return v
		}
	case *ir.NumberWiden:
		if operand := c.constantNumberTree(n.X); operand != nil {
			return &ir.NumberWiden{X: operand, T: n.T}
		}
	case *ir.Unary:
		if operand := c.constantNumberTree(n.X); operand != nil {
			return &ir.Unary{X: operand, Op: n.Op}
		}
	case *ir.Binary:
		if n.Protocol == nil {
			left, right := c.constantNumberTree(n.X), c.constantNumberTree(n.Y)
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

// Un T se compara con un T? como si trajera su valor.
func liftOperands(x, y ir.Expr) (ir.Expr, ir.Expr) {
	xo, xOpt := x.Type().(*ir.Optional)
	yo, yOpt := y.Type().(*ir.Optional)
	if xOpt && !yOpt {
		if ir.CanWiden(y.Type(), xo.Elem) {
			y = widenNumber(y, xo.Elem)
		}
		if y.Type() == xo.Elem {
			y = &ir.Some{X: y}
		}
	} else if yOpt && !xOpt {
		if ir.CanWiden(x.Type(), yo.Elem) {
			x = widenNumber(x, yo.Elem)
		}
		if x.Type() == yo.Elem {
			x = &ir.Some{X: x}
		}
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
	x := c.expr(e.X, ir.Invalid)
	from := x.Type()
	if from == ir.Invalid {
		return bad
	}
	if ir.IsText(from) || ir.IsInt(from) || from == ir.Rune && ir.IsInt(target) || ir.IsFloat(from) && ir.IsInt(target) || from == ir.F64 && target == ir.F32 || ir.CanWiden(from, target) {
		return &ir.NumberLookup{X: x, T: target}
	}
	if from == ir.Bool && target == ir.I32 {
		c.errf(e.Pos, "bool no se convierte a i32 con as; usa b ? 1 : 0")
		return bad
	}
	c.errf(e.Pos, "no hay conversión de %s a %s con as", from, target)
	return bad
}

func (c *checker) numberCall(call *syntax.Call, sel *syntax.Selector, recv ir.Expr, method builtinMethod) ir.Expr {
	arity := len(method.params)
	if len(call.Args) != arity {
		c.errf(call.Pos, "%s() pide %d argumento(s), recibió %d", sel.Name, arity, len(call.Args))
		return bad
	}
	fn := method.numberSignature(recv.Type(), sel.Name)
	out := &ir.Call{Func: fn, Receiver: recv}
	for i, param := range fn.Params {
		arg := call.Args[i]
		x := c.expr(arg, param.Type)
		c.assignable(x, param.Type, arg.ExprPos())
		out.Args = append(out.Args, x)
	}
	return out
}
