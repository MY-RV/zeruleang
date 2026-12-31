package check

import (
	"slices"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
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
		c.errf(sel.Pos, "use Atomic<T>:new(v) with a concrete type or one constrained to Integer")
		return bad
	}
	name := sel.Name
	if len(explicit) != 0 {
		c.errf(sel.Pos, "%s is not generic; remove <…>", name)
		return bad
	}
	result := owner
	if recv == nil {
		if name != "new" {
			c.errf(sel.Pos, "%s has no associated function %s", owner, name)
			return bad
		}
	} else {
		result = c.atomicResult(owner, name)
		if result == nil {
			c.errf(sel.Pos, "%s has no method %s", owner, name)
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
			c.errf(call.Pos, "%s() takes no arguments", name)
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
			c.errf(call.Pos, "%s needs an argument of type %s", name, want)
			return bad
		}
		arg := args[0]
		x := c.expr(arg, want)
		c.assignable(x, want, arg.ExprPos())
		out.Arg = c.consume(x, callArgument(name), arg.ExprPos())
		args = args[1:]
	}
	if len(args) > 1 || name == "new" && len(args) != 0 {
		c.errf(call.Pos, "too many arguments to %s", name)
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
		c.errf(options.ExprPos(), "%s needs options { order: \"seqcst\" }", name)
		return ir.SeqCst
	}
	order := ir.SeqCst
	seen := false
	for _, field := range space.Fields {
		if field.Name != "order" {
			c.errf(field.Pos, "unknown option %s; use order", field.Name)
			continue
		}
		if seen {
			c.errf(field.Pos, "duplicate order option; specify it once")
			continue
		}
		seen = true
		lit, ok := unparen(field.Value).(*syntax.StringLit)
		if !ok || len(lit.Parts) != 1 || lit.Parts[0].Expr != nil {
			c.errf(field.Pos, "order needs a text literal")
			continue
		}
		order = ir.MemoryOrder(lit.Parts[0].Lit)
		all := []ir.MemoryOrder{ir.Relaxed, ir.Acquire, ir.Release, ir.AcqRel, ir.SeqCst}
		allowed := all
		switch name {
		case "get", "waitWhileEq":
			allowed = []ir.MemoryOrder{ir.Relaxed, ir.Acquire, ir.SeqCst}
		case "set":
			allowed = []ir.MemoryOrder{ir.Relaxed, ir.Release, ir.SeqCst}
		}
		if !slices.Contains(allowed, order) {
			var choices []string
			for _, o := range allowed[:len(allowed)-1] {
				choices = append(choices, string(o))
			}
			hint := strings.Join(choices, ", ") + ", or " + string(allowed[len(allowed)-1])
			if slices.Contains(all, order) {
				c.errf(field.Pos, "%s does not support order %q; use %s", name, order, hint)
			} else {
				c.errf(field.Pos, "unknown order %q; use %s", order, hint)
			}
		}
	}
	return order
}
