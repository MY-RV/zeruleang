package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func containsOwner(t ir.Type) bool {
	return containsOwnedType(t, func(t ir.Type) bool { return t.Kind() == ir.KOwner })
}

func (c *checker) memHint(call *syntax.Call, sel *syntax.Selector, receiver ir.Type, types []*syntax.TypeExpr) ir.Type {
	m, ok := builtinMemMethods[sel.Name]
	if !ok {
		return ir.Invalid
	}
	if m.array && len(types) == 1 {
		return m.result(receiver, c.resolveType(types[0]))
	}
	if !m.array && len(call.Args) == 1 {
		return m.result(receiver, c.typeHint(call.Args[0]))
	}
	return ir.Invalid
}

func (c *checker) memCall(call *syntax.Call, sel *syntax.Selector, receiver ir.Expr, types []*syntax.TypeExpr) ir.Expr {
	m, ok := builtinMemMethods[sel.Name]
	if !ok {
		c.errf(sel.Pos, "%s no tiene el método %s", receiver.Type(), sel.Name)
		return bad
	}
	if m.array {
		return c.memAlloc(call, sel, receiver, types, m)
	}
	if len(types) != 0 || len(call.Args) != 1 {
		c.errf(call.Pos, "%s pide un valor e infiere su tipo; usa %s.%s(valor)", sel.Name, receiver.Type(), sel.Name)
		return bad
	}
	arg := call.Args[0]
	value := c.ownedExpr(arg, ir.Invalid)
	t := value.Type()
	if t == ir.Invalid {
		return bad
	}
	if t == ir.Void || t == ir.Never || containsStoredGroup(t) {
		c.errf(arg.ExprPos(), "%s necesita un valor que se pueda guardar", sel.Name)
		return bad
	}
	value = c.consume(value, callArgument(sel.Name), arg.ExprPos())
	// También se destruye dentro del runtime si falla la reserva.
	out := &ir.MemCreate{Receiver: receiver, Value: value, T: m.result(receiver.Type(), t), Try: m.try}
	c.recordCleanup(out.T, call.Pos)
	return out
}

func (c *checker) memAlloc(call *syntax.Call, sel *syntax.Selector, receiver ir.Expr, types []*syntax.TypeExpr, m memMethod) ir.Expr {
	if len(types) != 1 || len(call.Args) < 1 || len(call.Args) > 2 {
		c.errf(call.Pos, "usa %s.%s<T>(n) con un tipo y una capacidad; puedes añadir { fill: valor } o { map: función }", receiver.Type(), sel.Name)
		return bad
	}
	elem := c.resolveType(types[0])
	if elem == ir.Invalid {
		return bad
	}
	if containsStoredGroup(elem) {
		c.errf(types[0].Pos, "un space no se guarda en arrays; usa un struct")
		return bad
	}
	n := c.expr(call.Args[0], ir.Usize)
	c.assignable(n, ir.Usize, call.Args[0].ExprPos())
	out := &ir.MemAlloc{Receiver: receiver, Capacity: n, Elem: elem, T: m.result(receiver.Type(), elem), Try: m.try}
	// Tanto el prefijo en construcción como el array completo se sueltan
	// sin esperar, incluso si se llama a dispose de forma explícita.
	c.recordCleanup(out.T, call.Pos)
	if len(call.Args) == 1 {
		return out
	}
	options := c.optionFields(call.Args[1])
	if len(options) != 1 {
		c.errf(call.Args[1].ExprPos(), "%s necesita una sola opción: { fill: valor } o { map: función }", sel.Name)
		return bad
	}
	f := options[0]
	if f.Value == nil {
		f.Value = &syntax.Selector{Pos: f.Pos, Name: f.Name, X: call.Args[1]}
	}
	switch f.Name {
	case "fill":
		if !ir.IsCloneable(elem) {
			c.errf(f.Pos, "fill necesita elementos que se puedan clonar, llegó %s", elem)
			return bad
		}
		if !c.checkTaskClone(elem, f.Pos) {
			return bad
		}
		out.Fill = c.expr(f.Value, elem)
		c.assignable(out.Fill, elem, f.Pos)
		out.Fill = c.consume(out.Fill, transferPurpose{kind: moveFill}, f.Pos)
	case "map":
		expected := ir.FunctionOf([]*ir.Var{{Type: ir.Usize}}, elem, "&")
		out.Map = c.expr(f.Value, expected)
		ft, ok := out.Map.Type().(*ir.Function)
		if !ok || !functionFits(ft, expected) {
			c.errf(f.Pos, "map necesita una función que reciba usize y devuelva %s", elem)
			return bad
		}
		if ft.Mode == "&" {
			c.mutable(out.Map, f.Pos)
		}
		c.borrowArrow(out.Map, f.Pos)
	default:
		c.errf(f.Pos, "%s no tiene la opción %s; usa fill o map", sel.Name, f.Name)
		return bad
	}
	return out
}
