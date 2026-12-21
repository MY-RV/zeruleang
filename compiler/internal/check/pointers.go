package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) address(e *syntax.AddressExpr) ir.Expr {
	x := c.expr(e.X, ir.Invalid)
	if x.Type() == ir.Invalid {
		return bad
	}
	if !addressable(x) {
		c.errf(e.Pos, "@ necesita un lugar: una variable, un campo o un elemento de array")
		return bad
	}
	if ref, ok := x.(*ir.VarRef); ok && pointerToView(ref.Var) {
		v := ref.Var
		if v.Param && !v.Variadic && v.Mode == "" && c.arrow == nil &&
			(v.Type.Kind() == ir.KString || v.Type.Kind() == ir.KArray) {
			// Un parámetro que necesita la dirección de todo el texto o array
			// debe recibir el dueño prestado, no solo el tramo de sus elementos.
			v.AddressParam = true
		} else {
			c.errf(e.Pos, "la vista de %s no da acceso a la dirección del dueño; usa clone antes de tomar su dirección", v.Name)
			return bad
		}
	}
	// Una dirección cruda no conserva un préstamo del dueño.
	if v := root(x); v != nil && !v.Borrowed && !v.IsView && sharedAccessOf(x) == nil {
		byValue := !v.Generic && ir.IsCopy(v.Type) && v.Type.Kind() != ir.KStruct
		if !v.Param || v.Mode != "" || byValue {
			v.Reassigned = true
			c.capturePlace(x, "&")
		}
	}
	return &ir.Address{X: x}
}

// Una vista de texto o array puede representar solo una parte del original.
// Sus elementos sí tienen lugar propio.
func pointerToView(v *ir.Var) bool {
	if v.Generic || v.Borrowed {
		return false
	}
	if v.Param && v.Mode == "&" {
		return v.Type.Kind() == ir.KInterface && v.Type != ir.UTF || v.Type.Kind() == ir.KFunction
	}
	if !v.IsView && (!v.Param || v.Mode != "") {
		return false
	}
	return ir.IsText(v.Type) || v.Type.Kind() == ir.KArray && !ir.IsFixedArray(v.Type) || v.Type.Kind() == ir.KInterface || v.Type.Kind() == ir.KFunction
}

func (c *checker) deref(e *syntax.DerefExpr) ir.Expr {
	x := c.expr(e.X, ir.Invalid)
	if x.Type() == ir.Invalid {
		return bad
	}
	if _, ok := x.Type().(*ir.Pointer); !ok {
		c.errf(e.Pos, "solo se sigue una dirección @T, llegó %s", x.Type())
		return bad
	}
	c.requireUnsafe(ir.UnsafeStructured, e.Pos, "una dirección solo se sigue")
	return &ir.Deref{X: x}
}

func (c *checker) pointerAssign(s *syntax.AssignStmt, target *syntax.DerefExpr) ir.Stmt {
	op := assignOps[s.Op]
	var value ir.Expr
	if op == "=" {
		// Al igual que al asignar a un índice, el valor se evalúa primero.
		value = c.expr(s.Value, c.typeHint(target))
		value = c.consume(value, assignmentTo("la dirección"), s.Value.ExprPos())
	}
	x, ok := c.deref(target).(*ir.Deref)
	if !ok {
		if value == nil {
			c.expr(s.Value, ir.Invalid)
		}
		return nil
	}
	t := x.Type()
	want := c.compoundWant(t, op)
	if op == "=" {
		c.recordCleanup(t, s.Pos)
	} else {
		value = c.expr(s.Value, want)
		if c.method(t, operatorProtocol[op[:len(op)-1]], false) == nil && !(ir.IsNumeric(t) || t == ir.String && op == "+=") {
			c.errf(s.Pos, "%s no aplica a %s", op, t)
		}
	}
	c.assignable(value, want, s.Value.ExprPos())
	value = c.compoundValue(t, op, value, s.Value.ExprPos())
	return &ir.PointerAssign{Target: x, Op: op, Value: value, Protocol: c.compoundProtocol(t, op, value, s.Pos)}
}
