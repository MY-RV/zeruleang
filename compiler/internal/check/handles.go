package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) handleComparison(op string, x, y ir.Expr, p syntax.Pos) ir.Expr {
	left, right := ir.HandleName(x.Type()), ir.HandleName(y.Type())
	if left == "" && right == "" {
		return nil
	}
	if op == "===" {
		if x.Type() != y.Type() {
			c.errf(p, "=== necesita manijas del mismo tipo; llegaron %s y %s", x.Type(), y.Type())
			return bad
		}
	} else if !compatibleHandleBoxes(x.Type(), y.Type(), left, right) {
		c.errf(p, "no se comparan %s y %s con %s", x.Type(), y.Type(), op)
		return bad
	}
	return &ir.Binary{Op: op, X: x, Y: y, T: ir.Bool}
}

func compatibleHandleBoxes(x, y ir.Type, left, right string) bool {
	if left == "" || right == "" || (left == "RefLock") != (right == "RefLock") {
		return false
	}
	a, b := x.(*ir.Struct).Args[0], y.(*ir.Struct).Args[0]
	if left == "RefLock" {
		a, b = ir.ProjectedType(a), ir.ProjectedType(b)
	}
	return a == b
}

func cloneHandle(x ir.Expr) ir.Expr {
	// La promoción del contexto va por fuera de la copia de la manija.
	switch x := x.(type) {
	case *ir.Some:
		if cloned := cloneHandle(x.X); cloned != nil {
			return &ir.Some{X: cloned}
		}
	case *ir.UnionValue:
		if x.X != nil {
			if cloned := cloneHandle(x.X); cloned != nil {
				return &ir.UnionValue{Union: x.Union, Index: x.Index, X: cloned}
			}
		}
	case *ir.InterfaceValue:
		if cloned := cloneHandle(x.X); cloned != nil {
			return &ir.InterfaceValue{Interface: x.Interface, X: cloned}
		}
	}
	if ir.IsHandleType(x.Type()) {
		return &ir.Clone{X: x}
	}
	return nil
}

// El tipo pertenece al preludio. Solo la construcción y los permisos
// necesitan reglas que no tiene un struct ordinario.
func (c *checker) handleOwner(sel *syntax.Selector) (*ir.Struct, []*syntax.TypeExpr) {
	if !sel.Associated || sel.Name != "new" {
		return nil, nil
	}
	x := sel.X
	var args []*syntax.TypeExpr
	if app, ok := x.(*syntax.TypeApply); ok {
		x, args = app.X, app.Args
	}
	name := c.languageName(x)
	switch name {
	case "Ref", "IRef", "VRef", "RefLock":
		return c.namedStruct(name), args
	}
	return nil, nil
}

func (c *checker) handleCall(call *syntax.Call, base *ir.Struct, args []*syntax.TypeExpr, want ir.Type) ir.Expr {
	if base.Name == "RefLock" {
		c.errf(call.Pos, "RefLock se obtiene por la portilla read o write de una manija")
		return bad
	}
	if len(call.Args) != 1 || len(args) > 1 {
		c.errf(call.Pos, "%s:new recibe un solo valor y admite un tipo", base.Name)
		return bad
	}
	elem := ir.Invalid
	if len(args) == 1 {
		elem = c.resolveType(args[0])
	} else if st, ok := want.(*ir.Struct); ok && st.Base == base {
		elem = st.Args[0]
	}
	var x ir.Expr
	if base.Name == "VRef" {
		x = c.expr(call.Args[0], ir.Invalid)
		if x.Type() == ir.Invalid {
			return bad
		}
		if name := ir.HandleName(x.Type()); name != "Ref" && name != "IRef" {
			c.errf(call.Pos, "VRef:new necesita un Ref o un IRef, llegó %s", x.Type())
			return bad
		}
		source := x.Type().(*ir.Struct).Args[0]
		if elem != ir.Invalid && elem != source {
			c.errf(call.Pos, "VRef:new esperaba una manija de %s, llegó %s", elem, x.Type())
			return bad
		}
		elem = source
	} else {
		arg := call.Args[0]
		if call.RefWord && c.legacyAutolock(arg) {
			return bad
		}
		x = c.expr(arg, elem)
		if call.RefWord {
			switch ir.HandleName(x.Type()) {
			case "Ref":
				return &ir.Clone{X: x}
			case "IRef", "VRef":
				c.errf(call.Pos, "ref no acepta %s; usa clone para pedir otra manija de la misma clase", x.Type())
				return bad
			}
		}
		if base.Name == "Ref" && !c.checkRefValue(x.Type(), call.Pos) {
			return bad
		}
		if task, ok := x.Type().(*ir.Async); ok && !c.st.dead && !ir.RepeatableTaskResult(task.Elem) {
			c.pendingTaskReceipts(x, call.Pos)
		}
		if x.Type() == ir.Invalid {
			return bad
		}
		if elem == ir.Invalid {
			elem = x.Type()
		}
		c.assignable(x, elem, arg.ExprPos())
		if elem == ir.Void || elem == ir.Never || containsStoredGroup(elem) || ir.ContainsExclusive(elem) {
			c.errf(call.Pos, "%s:new necesita un valor propio", base.Name)
			return bad
		}
		if ir.IsOwned(x.Type()) {
			v := root(x)
			view, _ := c.viewOf(x)
			if view != nil || v != nil && (v.Borrowed || v.Param && v.Mode != "*") {
				c.errf(arg.ExprPos(), "%s:new no puede mover un préstamo; usa clone para guardar una copia", base.Name)
				return bad
			}
		}
		name := base.Name + ":new"
		if call.RefWord {
			name = "ref"
		}
		x = c.consume(x, transferPurpose{kind: moveRef, name: name}, arg.ExprPos())
	}
	return &ir.HandleNew{X: x, T: ir.Instantiate(base, []ir.Type{elem})}
}

func (c *checker) needsLock(st *ir.Struct, p syntax.Pos) bool {
	if ir.HandleName(st) != "RefLock" {
		return false
	}
	c.errf(p, "el campo v de RefLock requiere lock porque la portilla cumple MustLock")
	return true
}

func projectionName(f *ir.FieldRef) string {
	if f.Field.Name == "v" {
		return "IRef.v"
	}
	return "la portilla " + f.Field.Name
}
