package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) task(s *syntax.TaskExpr, want ir.Type) ir.Expr {
	if c.taskPositions == nil {
		c.taskPositions = map[ir.Expr]syntax.Pos{}
	}
	token := c.taskOptions(s.Options)
	elem := ir.Invalid
	if a, ok := want.(*ir.Async); ok {
		elem = a.Elem
	}
	if s.Type != nil {
		elem = c.resolveType(s.Type)
	}
	if s.Call != nil {
		out := c.taskCall(s, elem, token)
		if task, ok := out.(*ir.TaskCall); ok {
			task.Token = token
		}
		return out
	}
	bodySyntax := s.Body
	if bodySyntax == nil {
		bodySyntax = &syntax.Block{Pos: s.Pos, End: s.Pos}
		if lock, ok := s.Value.(*syntax.LockExpr); ok && lock.Type == nil {
			bodySyntax.Stmts = []syntax.Stmt{&syntax.ExprStmt{Pos: s.Pos, X: lock}}
		} else if s.Value != nil {
			bodySyntax.Stmts = []syntax.Stmt{&syntax.ReturnStmt{Pos: s.Pos, Value: s.Value}}
		}
		switch target := s.Target.(type) {
		case *syntax.SwitchExpr:
			hint := c.switchHint(target)
			if hint == ir.Void || hint == ir.Invalid && !taskSwitchHasValue(target) {
				bodySyntax.Stmts = []syntax.Stmt{target}
			} else {
				bodySyntax.Stmts = []syntax.Stmt{&syntax.ReturnStmt{Pos: target.Pos, Value: target}}
			}
		case *syntax.IfStmt:
			if hint := c.ifHint(target); target.Label != "" && hint != ir.Invalid && hint != ir.Void {
				bodySyntax.Stmts = []syntax.Stmt{&syntax.ReturnStmt{Pos: target.Pos, Value: &syntax.IfExpr{Pos: target.Pos, If: c.taskIf(target)}}}
			} else {
				bodySyntax.Stmts = []syntax.Stmt{c.taskIf(target)}
			}
		case *syntax.ForStmt:
			bodySyntax.Stmts = []syntax.Stmt{c.taskFlow(target)}
		}
	}
	if s.Body != nil && s.Body.Rescue == nil && s.Label == "" && s.Options == nil && len(s.Body.Stmts) == 1 {
		var call *syntax.Call
		switch statement := s.Body.Stmts[0].(type) {
		case *syntax.ExprStmt:
			call, _ = statement.X.(*syntax.Call)
		case *syntax.ReturnStmt:
			if !statement.Function && statement.Label == "" {
				call, _ = statement.Value.(*syntax.Call)
			}
		}
		if call != nil && c.directTaskCallable(call) {
			word := "async"
			if s.Thread {
				word = "thread"
			}
			c.warnf(s.Pos, "bloque innecesario: escribe %s f(…)", word)
		}
	}
	inner, visible := c.taskChecker()
	inner.escaping = inner.arrowEscapes(bodySyntax)
	ctx := inner.returnContext(s.Label, elem, true, false, s.Pos)
	ctx.explicit = elem != ir.Invalid
	inner.taskReturn = ctx
	body := inner.block(bodySyntax)
	inner.closeReturn(ctx)
	inner.finishValue(ctx, body, elem, s.Pos, "la tarea puede terminar sin valor", true)
	out := &ir.Task{Token: token, T: ir.AsyncOf(ctx.want), Thread: s.Thread, Body: body, Label: ctx.label}
	if v, ok := token.(*ir.VarRef); ok {
		out.TokenBorrow = v.Var
	}
	switch target := s.Target.(type) {
	case *syntax.SwitchExpr:
		out.Handled = target.Rescue != nil
	case *syntax.ForStmt:
		out.Handled = target.Body.Rescue != nil
	case *syntax.IfStmt:
		out.Handled = taskIfHandled(target)
	}
	if block, ok := s.Value.(*syntax.BlockExpr); ok {
		out.Handled = block.Body.Rescue != nil
	}
	c.errs, c.serial = inner.errs, inner.serial
	c.taskPositions[out] = s.Pos
	seen := map[*ir.Var]bool{}
	for _, cap := range inner.arrow.captures {
		v := cap.Var
		if seen[v] || !visible[v] {
			continue
		}
		seen[v] = true
		out.Captures = append(out.Captures, v)
		if s.Thread && !threadTransfer(v.Type, map[ir.Type]bool{}) {
			c.errf(s.Pos, "todavía no: thread no puede trasladar %s de tipo %s; usa async o un valor concreto", v.Name, v.Type)
		}
		c.capture(v, "")
		if v != out.TokenBorrow {
			if out.CaptureValues == nil {
				out.CaptureValues = map[*ir.Var]ir.Expr{}
			}
			out.CaptureValues[v] = c.ownCapture(&ir.VarRef{Var: v}, "la tarea", s.Pos)
		}
	}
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
	var timeout ir.Expr
	if sel.Name == "wait" && len(call.Args) == 1 {
		for _, field := range c.optionFields(call.Args[0], "wait") {
			if field.Name != "timeout" {
				c.errf(field.Pos, "opción desconocida %s; usa timeout", field.Name)
				continue
			}
			timeout = c.expr(field.Value, ir.Duration)
			c.assignable(timeout, ir.Duration, field.Pos)
		}
	} else if len(call.Args) != 0 {
		if sel.Name == "result" {
			c.errf(call.Pos, "todavía no: opciones de result(); llama sin argumentos")
		} else {
			c.errf(call.Pos, "wait() recibe un space de opciones { timeout }")
		}
	}
	if sel.Name == "result" {
		if v := root(recv); v != nil && !ir.IsCopy(v.Type) && (v.Borrowed || v.Param && v.Mode != "*") {
			c.errf(call.Pos, "result() necesita el Async por valor; usa un parámetro *Async<T>")
		}
		recv = c.consume(recv, "result()", call.Pos)
	}
	return &ir.TaskJoin{Timeout: timeout, X: recv, Result: sel.Name == "result"}
}
func (c *checker) taskCombine(call *syntax.Call, sel *syntax.Selector, want ir.Type) ir.Expr {
	if sel.Name != "all" && sel.Name != "race" && sel.Name != "any" {
		c.errf(sel.Pos, "todavía no: Async:%s; usa all, race o any", sel.Name)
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
			c.errf(call.Pos, "Async:%s necesita Async<T>[]", sel.Name)
		}
		return bad
	}
	a, ok := arr.Elem.(*ir.Async)
	if !ok {
		c.errf(call.Pos, "Async:%s necesita Async<T>[]", sel.Name)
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
	case *ir.Interface, *ir.Iterator, *ir.TypeParam, *ir.Function:
		return false
	case *ir.Ref:
		return threadTransfer(t.Elem, seen)
	case *ir.Sync:
		return t.Flavor != "Yield" && threadTransfer(t.Elem, seen)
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

func (c *checker) taskChecker() (*checker, map[*ir.Var]bool) {
	// Each task isolates control flow and cleanup but retains lexical names.
	inner := *c
	inner.locks, inner.refPrelude = nil, nil
	inner.yieldElem = nil
	inner.st = c.st.copy()
	inner.st.fields = nil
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

	inner.arrow = &captureContext{outer: visible}
	inner.ownArrow = false
	inner.escaping = nil
	return &inner, visible
}

func taskSwitchHasValue(s *syntax.SwitchExpr) bool {
	for _, branch := range s.Branches {
		if branch.Body != nil {
			for _, statement := range branch.Body.Stmts {
				if r, ok := statement.(*syntax.ReturnStmt); ok && r.Value != nil {
					return true
				}
			}
		}
	}
	return false
}

func (c *checker) taskFlow(st syntax.Stmt) syntax.Stmt {
	switch s := st.(type) {
	case *syntax.IfStmt:
		return c.taskIf(s)
	case *syntax.ForStmt:
		copy := *s
		copy.Body = c.taskEffect(s.Body)
		return &copy
	}
	return st
}
func (c *checker) taskEffect(b *syntax.Block) *syntax.Block {
	copy := *b
	copy.Stmts = append([]syntax.Stmt{}, b.Stmts...)
	if b.Arrow && len(b.Stmts) == 1 {
		r := b.Stmts[0].(*syntax.ReturnStmt)
		if call, ok := r.Value.(*syntax.Call); ok && (c.typeHint(call) == ir.Void || c.isOutputCall(call)) {
			copy.Stmts = []syntax.Stmt{&syntax.ExprStmt{Pos: r.Pos, X: call}}
			return &copy
		}
	}
	for i, st := range copy.Stmts {
		copy.Stmts[i] = c.taskFlow(st)
	}
	return &copy
}
func (c *checker) taskIf(s *syntax.IfStmt) *syntax.IfStmt {
	copy := *s
	copy.Then = c.taskEffect(s.Then)
	switch other := s.Else.(type) {
	case *syntax.Block:
		copy.Else = c.taskEffect(other)
	case *syntax.IfStmt:
		copy.Else = c.taskIf(other)
	}
	return &copy
}
func (c *checker) isOutputCall(call *syntax.Call) bool {
	if sel, ok := call.Fun.(*syntax.Selector); ok && !sel.Associated {
		name := c.languageName(sel.X)
		return (name == "stdo" || name == "stde") && (sel.Name == "line" || sel.Name == "write")
	}
	return false
}

func (c *checker) taskCall(s *syntax.TaskExpr, elem ir.Type, token ir.Expr) ir.Expr {
	oldLocks := c.locks
	c.locks = nil
	var tokenBorrow *ir.Var
	if v, ok := token.(*ir.VarRef); ok {
		tokenBorrow = v.Var
	}
	out := c.prepareCall(s.Call, elem, "la tarea", s.Thread, tokenBorrow)
	c.locks = oldLocks
	if out == nil {
		return bad
	}
	if elem != ir.Invalid {
		c.assignable(&ir.Const{T: out.T.Elem}, elem, s.Pos)
		out.T = ir.AsyncOf(elem)
	}
	if s.Thread && !threadTransfer(out.T.Elem, map[ir.Type]bool{}) {
		c.errf(s.Pos, "todavía no: thread no puede devolver %s; usa async o un valor concreto", out.T.Elem)
	}
	if s.Rescue != nil {
		inner, visible := c.taskChecker()
		inner.escaping = inner.arrowEscapes(s.Rescue.Body)
		ctx := inner.returnContext(s.Label, out.T.Elem, true, false, s.Pos)
		ctx.explicit = elem != ir.Invalid
		inner.taskReturn = ctx
		inner.push()
		variable := inner.declare(s.Rescue.Name, s.Rescue.Pos, ir.Error, true)
		body := inner.block(s.Rescue.Body)
		inner.pop()
		inner.finishValue(ctx, body, elem, s.Pos, "rescue de la tarea puede terminar sin valor", true)
		out.T = ir.AsyncOf(ctx.want)
		inner.closeReturn(ctx)
		out.Rescue = &ir.Rescue{Error: variable, Body: body}
		out.Label = ctx.label
		c.errs, c.serial = inner.errs, inner.serial
		seen := map[*ir.Var]bool{}
		for _, cap := range inner.arrow.captures {
			v := cap.Var
			if !visible[v] || seen[v] {
				continue
			}
			seen[v] = true
			if s.Thread && !threadTransfer(v.Type, map[ir.Type]bool{}) {
				c.errf(s.Pos, "todavía no: thread no puede trasladar %s; usa async o un valor concreto", v.Type)
			}
			out.Captures = append(out.Captures, v)
			c.capture(v, "")
			if v != out.TokenBorrow {
				if out.CaptureValues == nil {
					out.CaptureValues = map[*ir.Var]ir.Expr{}
				}
				out.CaptureValues[v] = c.ownCapture(&ir.VarRef{Var: v}, "la tarea", s.Pos)
			}
		}
	}
	c.taskPositions[out] = s.Pos
	return out
}

// prepareCall evaluates each input once now; the call itself remains a named block.
func (c *checker) prepareCall(source *syntax.Call, elem ir.Type, owner string, thread bool, tokenBorrow *ir.Var) *ir.TaskCall {
	out := &ir.TaskCall{Thread: thread, TokenBorrow: tokenBorrow}
	var stage func(ir.Expr, string, syntax.Pos, bool) ir.Expr
	stage = func(x ir.Expr, mode string, pos syntax.Pos, explicitClone bool) ir.Expr {
		if pack, ok := x.(*ir.VariadicArgs); ok {
			copy := *pack
			copy.Prepare = nil
			for _, input := range pack.Prepare {
				binding := *input
				binding.Value = stage(input.Value, input.Param.Mode, pos, explicitClone)
				copy.Prepare = append(copy.Prepare, &binding)
			}
			return &copy
		}
		if access, ok := x.(*ir.SharedAccess); ok && owner == "la tarea" && mode != "*" && (!ir.IsCopy(x.Type()) || x.Type().Kind() == ir.KStruct) {
			if v := root(access.Key); v != nil && (v.Borrowed || v.Param && v.Mode != "*") {
				c.errf(pos, "la tarea no puede capturar el préstamo %s; crea ref(%s) antes de lanzarla", v.Name, v.Name)
			}
			key := c.consume(access.Key, owner, pos)
			variable := &ir.Var{Name: c.freshName("task_key"), Type: key.Type()}
			out.Inputs = append(out.Inputs, &ir.Let{Var: variable, Value: &ir.Clone{X: key}})
			copy := *access
			copy.Key = &ir.VarRef{Var: variable}
			return &copy
		}

		if owner == "defer" && mode == "&" && (!ir.IsCopy(x.Type()) || x.Type().Kind() == ir.KStruct) {
			if ref, ok := x.(*ir.VarRef); ok {
				out.Captures = append(out.Captures, ref.Var)
				c.capture(ref.Var, "&")
				return x
			}
			c.errf(pos, "todavía no: defer de llamada con préstamo mutable de una expresión; usa defer { … }")
		}
		if temporary, ok := x.(*ir.MutableTemp); ok {
			x = temporary.X
		}
		original := x
		if clone, ok := x.(*ir.Clone); ok && !explicitClone {
			original = clone.X
		}
		controlView := tokenBorrow != nil && root(original) == tokenBorrow && original.Type() == ir.SyncOf("CancelToken", ir.Void) && mode != "*" && !explicitClone
		if controlView {
			x = &ir.SyncCall{X: original, Name: "task_key", T: original.Type()}
		}
		if v := root(original); !controlView && owner == "la tarea" && v != nil && !ir.IsCopy(v.Type) && (v.Borrowed || v.Param && v.Mode != "*") {
			c.errf(pos, "la tarea no puede capturar el préstamo %s; crea clone %s antes de lanzarla o usa un parámetro *", v.Name, v.Name)
		}
		if mode != "*" && !controlView {
			if owner == "la tarea" {
				x = c.consumeCall(x, owner, pos)
			} else {
				x = c.consume(x, owner, pos)
			}
		}
		if thread && !threadTransfer(x.Type(), map[ir.Type]bool{}) {
			c.errf(pos, "todavía no: thread no puede trasladar %s; usa async o un valor concreto", x.Type())
		}
		variable := &ir.Var{Name: c.freshName("task_arg"), Type: x.Type()}
		out.Inputs = append(out.Inputs, &ir.Let{Var: variable, Value: x})
		return &ir.VarRef{Var: variable}
	}
	if statement := c.printStmt(source); statement != nil {
		print, ok := statement.(*ir.Print)
		if !ok {
			return nil
		}
		if print.Arg != nil {
			explicitClone := false
			if len(source.Args) == 1 {
				_, explicitClone = unparen(source.Args[0]).(*syntax.CloneExpr)
			}
			if stringify, ok := print.Arg.(*ir.Stringify); ok {
				copy := *stringify
				copy.X = stage(stringify.X, "", source.Pos, explicitClone)
				print.Arg = &copy
			} else {
				print.Arg = stage(print.Arg, "", source.Pos, explicitClone)
			}
		}
		out.Print, out.T = print, ir.AsyncOf(ir.Void)
	} else {
		expr := c.call(source, elem)
		switch call := expr.(type) {
		case *ir.SyncCall:
			copy := *call
			copy.X = stage(call.X, "", source.Pos, false)
			copy.Args = nil
			for i, arg := range call.Args {
				_, explicit := unparen(source.Args[i]).(*syntax.CloneExpr)
				copy.Args = append(copy.Args, stage(arg, "*", source.Pos, explicit))
			}
			out.Sync, out.T = &copy, ir.AsyncOf(call.Type())
		case *ir.Call:
			copy := *call
			copy.Prepare = nil
			if call.Receiver != nil {
				copy.Receiver = stage(call.Receiver, call.Func.Receiver.Mode, source.Pos, false)
			}
			copy.Args = nil
			clones := c.taskArgumentClones(source, call.Func)
			for i, arg := range call.Args {
				for _, input := range call.Prepare {
					if input.At == i {
						out.Inputs = append(out.Inputs, input.Binding)
					}
				}
				explicit := i < len(clones) && clones[i]
				copy.Args = append(copy.Args, stage(arg, call.Func.Params[i].Mode, source.Pos, explicit))
			}
			for _, input := range call.Prepare {
				if input.At == len(call.Args) {
					out.Inputs = append(out.Inputs, input.Binding)
				}
			}
			out.Call, out.T = &copy, ir.AsyncOf(call.Type())
		case *ir.Invoke:
			arrows := c.closureValues(call.Fun)
			out.Handled = len(arrows) > 0
			for _, arrow := range arrows {
				out.Handled = out.Handled && arrow.Func.Body.Rescue != nil
			}
			copy := *call
			mode := call.Mode
			if mode == "&" {
				mode = ""
			}
			copy.Fun = stage(call.Fun, mode, source.Pos, false)
			copy.Args = nil
			for i, arg := range call.Args {
				explicit := false
				if i < len(source.Args) {
					_, explicit = unparen(source.Args[i]).(*syntax.CloneExpr)
				}
				copy.Args = append(copy.Args, stage(arg, call.T.Params[i].Mode, source.Pos, explicit))
			}
			out.Invoke, out.T = &copy, ir.AsyncOf(call.Type())
		default:
			if expr.Type() != ir.Invalid {
				block := "async"
				if owner == "defer" {
					block = "defer"
				}
				c.errf(source.Pos, "todavía no: escribe esta operación dentro de %s { … }", block)
			}
			return nil
		}
	}
	return out
}

func (c *checker) taskWarnings(funcs []*ir.Func) {
	joined := map[ir.Expr]bool{}
	launched := map[ir.Expr]bool{}
	var scope func(any)
	scope = func(body any) {
		values := map[*ir.Var][]ir.Expr{}
		var tasks func(ir.Expr) []ir.Expr
		tasks = func(x ir.Expr) []ir.Expr {
			switch x := x.(type) {
			case *ir.Task, *ir.TaskCall:
				return []ir.Expr{x}
			case *ir.VarRef:
				return values[x.Var]
			case *ir.Transfer:
				return tasks(x.X)
			case *ir.Clone:
				return tasks(x.X)
			case *ir.TaskCombine:
				return tasks(x.X)
			case *ir.ArrayLit:
				var out []ir.Expr
				for _, e := range x.Elems {
					out = append(out, tasks(e)...)
				}
				return out
			}
			return nil
		}
		var visit func(any) bool
		visit = func(node any) bool {
			switch n := node.(type) {
			case *ir.Arrow:
				scope(n.Func.Body)
				return false
			case *ir.Task:
				launched[n] = true
				scope(n.Body)
				return false
			case *ir.TaskCall:
				launched[n] = true
				// Inputs run in the caller; the rescue runs inside the launched task.
				caller := *n
				caller.Rescue = nil
				ir.Walk(caller, visit)
				scope(n.Rescue)
				return false
			case *ir.Let:
				ir.Walk(n.Value, visit)
				values[n.Var] = tasks(n.Value)
				return false
			case *ir.Assign:
				ir.Walk(n.Value, visit)
				values[n.Var] = tasks(n.Value)
				return false
			case *ir.Push:
				if ref, ok := n.X.(*ir.VarRef); ok {
					values[ref.Var] = append(values[ref.Var], tasks(n.Value)...)
				}
			case *ir.ArrayCall:
				if ref, ok := n.X.(*ir.VarRef); ok && (n.Name == "push" || n.Name == "pushStart" || n.Name == "pushAt") {
					for _, arg := range n.Args {
						values[ref.Var] = append(values[ref.Var], tasks(arg)...)
					}
				}
			case *ir.TaskJoin:
				for _, task := range tasks(n.X) {
					joined[task] = true
				}
			}
			return true
		}
		ir.Walk(body, visit)
	}
	for _, fn := range funcs {
		scope(fn.Body)
	}
	warn := func(expr ir.Expr) {
		pos, present := c.taskPositions[expr]
		if !present {
			return
		}
		switch task := expr.(type) {
		case *ir.Task:
			if task.Body.Rescue != nil || task.Handled {
				return
			}
		case *ir.TaskCall:
			if task.Rescue != nil || task.Handled {
				return
			}
			if task.Call != nil {
				fn := task.Call.Func
				for fn.Origin != nil {
					fn = fn.Origin
				}
				if fn.Body != nil && fn.Body.Rescue != nil {
					return
				}
			}
		default:
			return
		}
		c.warnf(pos, "tarea huérfana sin manejo de error; agrega rescue(e) { } o guarda el Async y llama .wait()")
	}
	for task := range launched {
		if !joined[task] {
			warn(task)
		}
	}

}

func (c *checker) taskArgumentClones(call *syntax.Call, fn *ir.Func) []bool {
	var out []bool
	for i, slot := range c.slots[fn] {
		if i >= len(call.Args) {
			break
		}
		arg := unparen(call.Args[i])
		if slot.group == nil {
			_, clone := arg.(*syntax.CloneExpr)
			out = append(out, clone)
			continue
		}
		fields := map[string]syntax.Expr{}
		if literal, ok := arg.(*syntax.GroupLit); ok {
			for _, field := range literal.Fields {
				fields[field.Name] = field.Value
			}
		}
		for _, name := range slot.group.Names {
			value := fields[name]
			clone := false
			if value != nil {
				_, clone = unparen(value).(*syntax.CloneExpr)
			}
			out = append(out, clone)
		}
	}
	return out
}

func (c *checker) directTaskCallable(call *syntax.Call) bool {
	if c.isOutputCall(call) {
		return true
	}
	fun := call.Fun
	if apply, ok := fun.(*syntax.TypeApply); ok {
		fun = apply.X
	}
	switch fun := fun.(type) {
	case *syntax.Ident:
		if v := c.lookup(fun.Name); v != nil {
			_, ok := v.v.Type.(*ir.Function)
			return ok
		}
		return c.funcs[fun.Name] != nil
	case *syntax.Selector:
		if fun.Associated {
			if id, ok := fun.X.(*syntax.Ident); ok {
				return c.structs[id.Name] != nil || c.enums[id.Name] != nil
			}
			return false
		}
		t := c.typeHint(fun.X)
		if t == ir.Invalid || t.Kind() == ir.KAsync {
			return false
		}
		return c.method(t, fun.Name, false) != nil
	}
	return false
}

func taskIfHandled(s *syntax.IfStmt) bool {
	if s.Then.Rescue == nil {
		return false
	}
	switch other := s.Else.(type) {
	case *syntax.Block:
		return other.Rescue != nil
	case *syntax.IfStmt:
		return taskIfHandled(other)
	}
	return true
}
