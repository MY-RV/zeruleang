package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

var lockTypes = map[string]ir.Type{
	"Lock": ir.LockType, "LockKey": ir.LockKey, "ActiveLock": ir.ActiveLock, "LockOptions": ir.LockOptionsType,
}

func (c *checker) atomicOwner(x syntax.Expr) *syntax.TypeExpr {
	var args []*syntax.TypeExpr
	if app, ok := unparen(x).(*syntax.TypeApply); ok {
		x, args = app.X, app.Args
	}
	if id, ok := unparen(x).(*syntax.Ident); ok && c.structs[id.Name] == ir.Atomic {
		return &syntax.TypeExpr{Pos: id.Pos, Name: id.Name, Args: args}
	}
	return nil
}

// Las extensiones se resuelven con las mismas restricciones de receptor
// que Atomic<T: Integer>.add y Atomic<bool>.and/or en una biblioteca zerulean.
func atomicExtensions(integer *ir.TypeList) map[string]*ir.Func {
	t := &ir.TypeParam{Name: "T", Constraints: []ir.Constraint{{Name: integer.Name, List: integer}}}
	method := func(name string, elem ir.Type, params ...*ir.TypeParam) *ir.Func {
		owner := ir.Instantiate(ir.Atomic, []ir.Type{elem})
		return &ir.Func{Name: name, Owner: owner, Vis: "pub", ConditionalReceiver: true, ReceiverParams: params,
			Receiver: &ir.Var{Name: "this", Type: owner, Param: true}, Ret: elem,
			Params: []*ir.Var{{Name: "v", Type: elem, Param: true}}}
	}
	return map[string]*ir.Func{"add": method("add", t, t), "and": method("and", ir.Bool), "or": method("or", ir.Bool)}
}

func (c *checker) atomicResult(owner ir.Type, name string) ir.Type {
	elem := owner.(*ir.Struct).Args[0]
	switch name {
	case "get":
		return elem
	case "change":
		return ir.Bool
	case "set", "waitWhileEq", "wake", "wakeAll":
		return ir.Void
	case "add", "and", "or":
		if c.atomicMethods == nil {
			c.atomicMethods = atomicExtensions(c.integerList)
		}
		if fn := c.conditionalMethod(c.atomicMethods[name], owner); fn != nil {
			return fn.Ret
		}
	}
	return nil
}

func (c *checker) atomicCall(call *syntax.Call, sel *syntax.Selector, recv ir.Expr, owner ir.Type, explicit []*syntax.TypeExpr) ir.Expr {
	if owner == ir.Invalid {
		return bad
	}
	if !ir.IsAtomic(owner) || owner == ir.Atomic {
		c.errf(sel.Pos, "usa Atomic<T>:new(v) con un tipo concreto o restringido a Integer")
		return bad
	}
	name := sel.Name
	if len(explicit) != 0 {
		c.errf(sel.Pos, "%s no es genérica; quita <…>", name)
		return bad
	}
	result := owner
	if recv == nil {
		if name != "new" {
			c.errf(sel.Pos, "%s no tiene la función asociada %s", owner, name)
			return bad
		}
	} else {
		result = c.atomicResult(owner, name)
		if result == nil {
			c.errf(sel.Pos, "%s no tiene el método %s", owner, name)
			return bad
		}
		defer c.hold(recv)()
	}
	out := &ir.AtomicCall{Name: name, Receiver: recv, T: result, Order: ir.SeqCst}
	if name == "waitWhileEq" {
		out.Blocking = c.blockingThread
	}
	args := call.Args
	if name == "wake" || name == "wakeAll" {
		if len(args) != 0 {
			c.errf(call.Pos, "%s() no recibe argumentos", name)
			return bad
		}
		return out
	}
	if name != "get" {
		want := owner.(*ir.Struct).Args[0]
		if name == "change" {
			want = ir.TupleOf(want, want)
		}
		if len(args) == 0 {
			c.errf(call.Pos, "%s necesita un argumento de tipo %s", name, want)
			return bad
		}
		arg := args[0]
		x := c.expr(arg, want)
		c.assignable(x, want, arg.ExprPos())
		out.Arg = c.consume(x, callArgument(name), arg.ExprPos())
		args = args[1:]
	}
	if len(args) > 1 || name == "new" && len(args) != 0 {
		c.errf(call.Pos, "sobran argumentos en %s", name)
		return bad
	}
	if len(args) == 1 {
		out.Order = c.atomicOrder(name, args[0])
	}
	return out
}

func (c *checker) atomicOrder(name string, options syntax.Expr) ir.MemoryOrder {
	space, ok := unparen(options).(*syntax.GroupLit)
	if !ok {
		c.errf(options.ExprPos(), "%s necesita opciones { order: \"seqcst\" }", name)
		return ir.SeqCst
	}
	order := ir.SeqCst
	seen := false
	for _, field := range space.Fields {
		if field.Name != "order" {
			c.errf(field.Pos, "opción desconocida %s; usa order", field.Name)
			continue
		}
		if seen {
			c.errf(field.Pos, "opción order repetida; déjala una vez")
			continue
		}
		seen = true
		lit, ok := unparen(field.Value).(*syntax.StringLit)
		if !ok || len(lit.Parts) != 1 || lit.Parts[0].Expr != nil {
			c.errf(field.Pos, "order necesita un literal de texto")
			continue
		}
		order = ir.MemoryOrder(lit.Parts[0].Lit)
		switch order {
		case ir.Relaxed, ir.Acquire, ir.Release, ir.AcqRel, ir.SeqCst:
			read := name == "get" || name == "waitWhileEq"
			if read && (order == ir.Release || order == ir.AcqRel) || name == "set" && (order == ir.Acquire || order == ir.AcqRel) {
				c.errf(field.Pos, "%s no admite el orden %q", name, order)
			}
		default:
			c.errf(field.Pos, "orden desconocido %q; usa relaxed, acquire, release, acqrel o seqcst", order)
		}
	}
	return order
}
