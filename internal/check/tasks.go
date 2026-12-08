package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) task(s *syntax.TaskExpr, want ir.Type) ir.Expr {
	if s.Options != nil {
		g, ok := s.Options.(*syntax.GroupLit)
		if !ok || len(g.Fields) > 0 {
			c.errf(s.Pos, "todavía no: opciones de tareas; usa async { … } o thread { … }")
		}
	}
	elem := ir.Invalid
	if a, ok := want.(*ir.Async); ok {
		elem = a.Elem
	}
	// A task has its own flow, cleanup and failure boundaries, while names remain lexical.
	inner := *c
	inner.st = c.st.copy()
	inner.blockReturn, inner.taskReturn = nil, nil
	inner.loops, inner.loans, inner.blockScopes, inner.failureFrames = nil, nil, nil, nil
	inner.deferDepth = 0
	inner.deferReturns, inner.deferLoops = nil, nil
	inner.deferred = map[*ir.Var]map[string]bool{}
	inner.deferredMut = map[string]map[*ir.Var]bool{}
	inner.deferViews = map[*ir.Var]bool{}
	inner.varScopes = map[*ir.Var]string{}
	inner.varIterations = map[*ir.Var]*loopCtx{}
	visible := map[*ir.Var]bool{}
	for scope := c.scope; scope != nil; scope = scope.parent {
		for _, info := range scope.vars {
			visible[info.v] = true
		}
	}
	ctx := inner.returnContext(s.Label, elem, true, false, s.Pos)
	inner.taskReturn = ctx
	body := inner.block(s.Body)
	inner.closeReturn(ctx)
	if ctx.want == ir.Invalid {
		ctx.want = ir.Void
	}
	if ctx.want != ir.Void && !inner.st.dead {
		inner.errf(s.Body.End, "falta return: la tarea debe devolver %s en todos los caminos", ctx.want)
	}
	out := &ir.Task{T: ir.AsyncOf(ctx.want), Thread: s.Thread, Body: body, Label: ctx.label}
	c.errs, c.serial = inner.errs, inner.serial
	seen := map[*ir.Var]bool{}
	capture := func(v *ir.Var) {
		if !visible[v] || seen[v] {
			return
		}
		seen[v] = true
		out.Captures = append(out.Captures, v)
		if s.Thread && !threadTransfer(v.Type, map[ir.Type]bool{}) {
			c.errf(s.Pos, "todavía no: thread no puede trasladar %s de tipo %s; usa async o un valor concreto", v.Name, v.Type)
		}
		if !ir.IsCopy(v.Type) && (v.Borrowed || v.Param && v.Mode != "*") {
			c.errf(s.Pos, "la tarea no puede capturar el préstamo %s; crea clone %s antes de lanzarla o usa un parámetro *", v.Name, v.Name)
			return
		}
		c.consume(&ir.VarRef{Var: v}, "la tarea", s.Pos)
	}
	walkIR(body, func(node any) {
		switch x := node.(type) {
		case *ir.VarRef:
			capture(x.Var)
		case *ir.Assign:
			capture(x.Var)
		case *ir.Destructure:
			if !x.Declare {
				for _, v := range x.Vars {
					capture(v)
				}
			}
		}
	})
	if s.Thread && !threadTransfer(ctx.want, map[ir.Type]bool{}) {
		c.errf(s.Pos, "todavía no: thread no puede devolver %s; usa async o un valor concreto", ctx.want)
	}
	return out
}

func (c *checker) taskJoin(call *syntax.Call, sel *syntax.Selector, recv ir.Expr) ir.Expr {
	if sel.Name != "wait" && sel.Name != "result" {
		c.errf(sel.Pos, "Async no tiene el método %s; usa wait() o result()", sel.Name)
		return bad
	}
	if len(call.Args) != 0 {
		c.errf(call.Pos, "todavía no: opciones de %s(); llama sin argumentos", sel.Name)
	}
	if sel.Name == "result" {
		if v := root(recv); v != nil && !ir.IsCopy(v.Type) && (v.Borrowed || v.Param && v.Mode != "*") {
			c.errf(call.Pos, "result() necesita el Async por valor; usa un parámetro *Async<T>")
		}
		recv = c.consume(recv, "result()", call.Pos)
	}
	return &ir.TaskJoin{X: recv, Result: sel.Name == "result"}
}
func (c *checker) taskCombine(call *syntax.Call, sel *syntax.Selector, want ir.Type) ir.Expr {
	if sel.Name != "all" && sel.Name != "race" {
		c.errf(sel.Pos, "todavía no: Async:%s; usa all o race", sel.Name)
		return bad
	}
	if len(call.Args) != 1 {
		c.errf(call.Pos, "Async:%s pide un array de tareas; todavía no: opciones", sel.Name)
		return bad
	}
	hint := ir.Invalid
	if a, ok := want.(*ir.Async); ok {
		t := a.Elem
		if sel.Name == "all" {
			if arr, ok := t.(*ir.Array); ok {
				t = arr.Elem
			}
		}
		hint = ir.ArrayOf(ir.AsyncOf(t))
	}
	x := c.expr(call.Args[0], hint)
	arr, ok := x.Type().(*ir.Array)
	if !ok {
		if x.Type() != ir.Invalid {
			c.errf(call.Pos, "Async:%s necesita [Async<T>]", sel.Name)
		}
		return bad
	}
	a, ok := arr.Elem.(*ir.Async)
	if !ok {
		c.errf(call.Pos, "Async:%s necesita [Async<T>]", sel.Name)
		return bad
	}
	t := a.Elem
	if sel.Name == "all" {
		t = ir.ArrayOf(t)
	}
	return &ir.TaskCombine{X: c.consume(x, "Async:"+sel.Name, call.Pos), Name: sel.Name, T: ir.AsyncOf(t)}
}

// Local erased values and unconstrained generic parameters cannot cross an OS thread.
func threadTransfer(t ir.Type, seen map[ir.Type]bool) bool {
	if t == nil || seen[t] {
		return true
	}
	seen[t] = true
	switch t := t.(type) {
	case *ir.Interface, *ir.Iterator, *ir.TypeParam:
		return false
	case *ir.Async:
		return threadTransfer(t.Elem, seen)
	case *ir.Array:
		return threadTransfer(t.Elem, seen)
	case *ir.Optional:
		return threadTransfer(t.Elem, seen)
	case *ir.Tuple:
		for _, e := range t.Elems {
			if !threadTransfer(e, seen) {
				return false
			}
		}
	case *ir.Group:
		for _, e := range t.Types {
			if !threadTransfer(e, seen) {
				return false
			}
		}
	case *ir.Struct:
		for _, f := range t.Fields {
			if !threadTransfer(f.Type, seen) {
				return false
			}
		}
	case *ir.Union:
		for _, m := range t.Members {
			if !threadTransfer(m.Type, seen) {
				return false
			}
		}
	}
	return true
}
