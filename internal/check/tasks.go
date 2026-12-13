package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) task(s *syntax.TaskExpr, want ir.Type) ir.Expr {
	if c.taskPositions == nil {
		c.taskPositions = map[ir.Expr]syntax.Pos{}
	}
	if s.Options != nil {
		for _, field := range c.optionFields(s.Options) {
			c.errf(field.Pos, "opción desconocida %s; quita la opción", field.Name)
		}
	}
	elem := ir.Invalid
	if a, ok := want.(*ir.Async); ok {
		elem = a.Elem
	}
	if s.Type != nil {
		elem = c.resolveType(s.Type)
	}
	bodySyntax := s.Body
	if s.Call != nil {
		bodySyntax = &syntax.Block{Pos: s.Pos, End: s.Call.Pos, Rescue: s.Rescue}
		if c.isOutputCall(s.Call) {
			bodySyntax.Stmts = []syntax.Stmt{&syntax.ExprStmt{Pos: s.Call.Pos, X: s.Call}}
		} else {
			bodySyntax.Stmts = []syntax.Stmt{&syntax.ReturnStmt{Pos: s.Call.Pos, Value: s.Call}}
		}
	} else if bodySyntax == nil {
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
	ctx.directTask = s.Call != nil
	inner.taskReturn = ctx
	body := inner.block(bodySyntax)
	inner.closeReturn(ctx)
	inner.finishValue(ctx, body, elem, s.Pos, "la tarea puede terminar sin valor", true)
	out := &ir.Task{T: ir.AsyncOf(ctx.want), Thread: s.Thread, Body: body, Label: ctx.label}
	if s.Call != nil && !c.isOutputCall(s.Call) && len(ctx.returns) > 0 {
		switch call := ctx.returns[0].Value.(type) {
		case *ir.Call:
			fn := call.Func
			for fn.Origin != nil {
				fn = fn.Origin
			}
			out.Direct = fn
		case *ir.Invoke:
			arrows := inner.closureValues(call.Fun)
			out.Handled = len(arrows) > 0
			for _, arrow := range arrows {
				out.Handled = out.Handled && arrow.Func.Body.Rescue != nil
			}
		}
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
		c.capture(v, "")
		if out.CaptureValues == nil {
			out.CaptureValues = map[*ir.Var]ir.Expr{}
		}
		ref := &ir.VarRef{Var: v}
		out.CaptureValues[v] = c.ownCapture(ref, "la tarea", s.Pos)
		c.st.receipts(ref)
		for location, receipts := range c.st.taskReceipts {
			if location.v == v {
				for _, receipt := range receipts {
					if consumes, waits := inner.taskReceiptWaits[receipt]; waits {
						c.recordTaskWait(receipt, consumes)
					}
				}
			}
		}
		if s.Thread && !c.threadTransferValue(out.CaptureValues[v]) {
			c.errf(s.Pos, "todavía no: thread no puede trasladar %s de tipo %s; usa async o un valor concreto", v.Name, v.Type)
		}
	}
	if s.Thread && !threadTransfer(ctx.want, map[ir.Type]bool{}, true) {
		c.errf(s.Pos, "todavía no: thread no puede devolver %s; usa async o un valor concreto", ctx.want)
	}
	return out
}

// An explicit clone of T also constrains concrete instantiations of the
// enclosing function. Propagate this through forwarding generic calls.
type clonedParameter struct {
	fn    *ir.Func
	param *ir.TypeParam
}

func (c *checker) checkTaskClone(t ir.Type, pos syntax.Pos) bool {
	if containsOwnedType(t, func(member ir.Type) bool {
		if param, ok := member.(*ir.TypeParam); ok {
			c.clonedParams[clonedParameter{c.cloneOwner, param}] = true
		}
		return member.Kind() == ir.KAsync
	}) {
		c.errf(pos, "una tarea no se clona: para otra fachada escribe ref(t)")
		return false
	}
	return true
}

func (c *checker) checkCloneArguments(fn *ir.Func, pos syntax.Pos) {
	if fn.Origin == nil || len(c.clonedParams) == 0 {
		return
	}
	sub := map[*ir.TypeParam]ir.Type{}
	if fn.Owner != nil {
		inferType(selfType(fn.Origin.Owner), selfType(fn.Owner), sub)
	}
	for i, arg := range fn.TypeArgs {
		sub[fn.Origin.TypeParams[i]] = arg
	}
	for param, arg := range sub {
		if c.clonedParams[clonedParameter{fn.Origin, param}] && !c.checkTaskClone(arg, pos) {
			return
		}
	}
}

func (c *checker) taskJoin(call *syntax.Call, sel *syntax.Selector, recv ir.Expr) ir.Expr {
	if sel.Name != "wait" {
		c.errf(sel.Pos, "Async no tiene el método %s; usa wait()", sel.Name)
		return bad
	}
	if len(call.Args) > 0 {
		var fields []syntax.FieldValue
		options := false
		if len(call.Args) == 1 {
			fields = c.optionFields(call.Args[0])
			_, literal := unparen(call.Args[0]).(*syntax.GroupLit)
			_, bound := c.groupBinding(call.Args[0])
			options = literal || bound
		}
		if !options {
			c.errf(call.Pos, "wait() no recibe argumentos; llama wait()")
		}
		for _, field := range fields {
			c.errf(field.Pos, "opción desconocida %s; llama wait() sin argumentos", field.Name)
		}
	}
	repeat := ir.RepeatableTaskResult(recv.Type().(*ir.Async).Elem)
	c.observeTaskArgument(recv, call.Pos)
	view, _ := c.viewOf(recv)
	if !repeat {
		if v := root(recv); v != nil && !ir.IsCopy(v.Type) && (v.Borrowed || v.Param && v.Mode != "*") {
			c.errf(call.Pos, "wait() necesita el Async por valor; usa un parámetro *Async<T>")
		}
		if view == nil {
			recv = c.consume(recv, "wait()", call.Pos)
		}
	}
	return &ir.TaskJoin{X: recv, Repeat: repeat, Borrowed: view != nil}
}

func (c *checker) optionFields(value syntax.Expr) []syntax.FieldValue {
	if space, ok := unparen(value).(*syntax.GroupLit); ok {
		return space.Fields
	}
	var fields []syntax.FieldValue
	if binding, bound := c.groupBinding(value); bound {
		for _, name := range binding.T.Names {
			fields = append(fields, syntax.FieldValue{Pos: value.ExprPos(), Name: name})
		}
	}
	return fields
}

func (c *checker) taskCombine(call *syntax.Call, sel *syntax.Selector, want ir.Type) ir.Expr {
	if sel.Name != "all" && sel.Name != "race" && sel.Name != "any" && sel.Name != "allSettled" {
		c.errf(sel.Pos, "Async no tiene la función %s; usa all, race, any o allSettled", sel.Name)
		return bad
	}
	if len(call.Args) != 1 {
		c.errf(call.Pos, "Async:%s pide un array de tareas; todavía no: opciones", sel.Name)
		return bad
	}
	hint := ir.Invalid
	if a, ok := want.(*ir.Async); ok {
		t := a.Elem
		if sel.Name == "all" || sel.Name == "allSettled" {
			if arr, ok := t.(*ir.Array); ok {
				t = arr.Elem
			}
		}
		if sel.Name == "allSettled" {
			if result, ok := t.(*ir.Result); ok {
				t = result.Elem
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
	c.observeTaskArgument(x, call.Pos)
	t := a.Elem
	if sel.Name == "all" {
		t = ir.ArrayOf(t)
	} else if sel.Name == "allSettled" {
		t = ir.ArrayOf(ir.ResultOf(t))
	}
	return &ir.TaskCombine{X: c.consume(x, "Async:"+sel.Name, call.Pos), Name: sel.Name, T: ir.AsyncOf(t)}
}

// Local erased values and unconstrained generic parameters cannot cross an OS thread.
func threadTransfer(t ir.Type, seen map[ir.Type]bool, functions bool) bool {
	if t == nil || seen[t] {
		return true
	}
	seen[t] = true
	switch t := t.(type) {
	case *ir.Function:
		return functions
	case *ir.Interface, *ir.Iterator, *ir.TypeParam, *ir.Yield:
		return false
	case *ir.Ref:
		return threadTransfer(t.Elem, seen, functions)
	case *ir.Async:
		return threadTransfer(t.Elem, seen, functions)
	case *ir.Result:
		return threadTransfer(t.Elem, seen, functions)
	case *ir.Array:
		return threadTransfer(t.Elem, seen, functions)
	case *ir.Optional:
		return threadTransfer(t.Elem, seen, functions)
	case *ir.Tuple:
		for _, e := range t.Elems {
			if !threadTransfer(e, seen, functions) {
				return false
			}
		}
	case *ir.Group:
		for _, e := range t.Types {
			if !threadTransfer(e, seen, functions) {
				return false
			}
		}
	case *ir.Struct:
		for _, f := range t.Fields {
			if !threadTransfer(f.Type, seen, functions) {
				return false
			}
		}
	case *ir.Union:
		for _, m := range t.Members {
			if !threadTransfer(m.Type, seen, functions) {
				return false
			}
		}
	}
	return true
}

// Local function values can keep their Send bound when every possible binding
// is an owning closure with transferable captures, or a named function.
func (c *checker) threadTransferValue(x ir.Expr) bool {
	marked := map[*bool]bool{}
	var check func(ir.Expr) bool
	check = func(x ir.Expr) bool {
		if x.Type().Kind() != ir.KFunction {
			return threadTransfer(x.Type(), map[ir.Type]bool{}, true)
		}
		switch x := x.(type) {
		case *ir.Arrow:
			if marked[&x.ThreadSafe] {
				return true
			}
			marked[&x.ThreadSafe] = true
			if !x.Own {
				return false
			}
			for _, cap := range x.Captures {
				if !check(&ir.VarRef{Var: cap.Var}) {
					return false
				}
			}
			return true
		case *ir.VarRef:
			v := x.Var
			if marked[&v.ThreadSafe] {
				return true
			}
			marked[&v.ThreadSafe] = true
			bindings := c.closureBindings[v]
			for _, binding := range bindings {
				if !check(binding) {
					return false
				}
			}
			return len(bindings) > 0
		case *ir.FuncRef:
			marked[&x.ThreadSafe] = true
			return true
		case *ir.Cond:
			return check(x.A) && check(x.B)
		}
		return false
	}
	if !check(x) {
		return false
	}
	for mark := range marked {
		*mark = true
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
	inner.taskReceiptWaits = map[taskReceipt]bool{}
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

type deferredCall struct {
	Take     ir.Expr
	Inputs   []*ir.Let
	Captures []*ir.Var
	Stmt     ir.Stmt
}

// prepareDeferCall evaluates each input once when registering the defer.
func (c *checker) prepareDeferCall(source *syntax.Call) *deferredCall {
	out := &deferredCall{}
	var stage func(ir.Expr, string, syntax.Pos) ir.Expr
	stage = func(x ir.Expr, mode string, pos syntax.Pos) ir.Expr {
		if pack, ok := x.(*ir.VariadicArgs); ok {
			copy := *pack
			copy.Prepare = nil
			for _, input := range pack.Prepare {
				binding := *input
				binding.Value = stage(input.Value, input.Param.Mode, pos)
				copy.Prepare = append(copy.Prepare, &binding)
			}
			return &copy
		}

		if mode == "&" && (!ir.IsCopy(x.Type()) || x.Type().Kind() == ir.KStruct) {
			switch x.(type) {
			case *ir.VarRef, *ir.FieldRef:
				if v := root(x); v != nil {
					out.Captures = append(out.Captures, v)
					c.capturePlace(x, "&")
					return x
				}
			}
			c.errf(pos, "todavía no: defer de llamada con préstamo mutable de una expresión; usa defer { … }")
		}
		if temporary, ok := x.(*ir.MutableTemp); ok {
			x = temporary.X
		}
		if mode != "*" {
			x = c.consume(x, "defer", pos)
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
			if stringify, ok := print.Arg.(*ir.Stringify); ok {
				copy := *stringify
				copy.X = stage(stringify.X, "", source.Pos)
				print.Arg = &copy
			} else {
				print.Arg = stage(print.Arg, "", source.Pos)
			}
		}
		out.Stmt = print
	} else {
		prior := c.deferringCall
		c.deferringCall = source
		expr := c.call(source, ir.Invalid)
		c.deferringCall = prior
		switch call := expr.(type) {
		case *ir.TaskJoin:
			copy := *call
			recv := copy.X
			if copy.Repeat {
				recv = &ir.Clone{X: recv}
			}
			copy.X = stage(recv, "*", source.Pos)
			out.Stmt = &ir.ExprStmt{X: &copy}
		case *ir.ReadLine:
			out.Stmt = &ir.ExprStmt{X: call}
		case *ir.YieldNext:
			copy := *call
			copy.X = stage(call.X, "", source.Pos)
			out.Stmt = &ir.ExprStmt{X: &copy}
		case *ir.Call:
			copy := *call
			copy.Prepare = nil
			copy.ArgTemps = nil
			stagedDefaults := map[*ir.Var]*ir.Var{}
			if call.Func.Name == "[dispose]" && root(call.Receiver) != nil {
				out.Take = call.Receiver
				out.Captures = append(out.Captures, root(call.Receiver))
			} else if call.Receiver != nil {
				copy.Receiver = stage(call.Receiver, call.Func.Receiver.Mode, source.Pos)
			}
			copy.Args = nil
			for i, arg := range call.Args {
				for _, input := range call.Prepare {
					if input.At == i {
						out.Inputs = append(out.Inputs, input.Binding)
					}
				}
				ir.Walk(arg, func(n any) bool {
					if r, ok := n.(*ir.VarRef); ok {
						if v := stagedDefaults[r.Var]; v != nil {
							r.Var = v
						}
					}
					return true
				})
				staged := stage(arg, call.Func.Params[i].Mode, source.Pos)
				if temp := call.ArgTemps[i]; temp != nil {
					if ref, ok := staged.(*ir.VarRef); ok {
						stagedDefaults[temp] = ref.Var
					} else {
						// A shared argument keeps its key for the deferred call.
						// Evaluate an owned snapshot for any defaults read now.
						v := &ir.Var{Name: c.freshName("default_arg"), Type: staged.Type()}
						out.Inputs = append(out.Inputs, &ir.Let{Var: v, Value: &ir.Clone{X: staged}})
						stagedDefaults[temp] = v
					}
				}
				copy.Args = append(copy.Args, staged)
			}
			for _, input := range call.Prepare {
				if input.At == len(call.Args) {
					out.Inputs = append(out.Inputs, input.Binding)
				}
			}
			out.Stmt = &ir.ExprStmt{X: &copy}
		case *ir.Invoke:
			copy := *call
			mode := call.Mode
			if mode == "&" {
				mode = ""
			}
			copy.Fun = stage(call.Fun, mode, source.Pos)
			copy.Args = nil
			for i, arg := range call.Args {
				copy.Args = append(copy.Args, stage(arg, call.T.Params[i].Mode, source.Pos))
			}
			out.Stmt = &ir.ExprStmt{X: &copy}
		default:
			if expr.Type() != ir.Invalid {
				c.errf(source.Pos, "todavía no: escribe esta operación dentro de defer { … }")
			}
			return nil
		}
	}
	return out
}

func (c *checker) taskWarnings(funcs []*ir.Func) {
	handled := map[ir.Expr]bool{}
	launched := map[ir.Expr]bool{}
	var scope func(any, map[*ir.Var][]ir.Expr)
	scope = func(body any, inherited map[*ir.Var][]ir.Expr) {
		values := make(map[*ir.Var][]ir.Expr, len(inherited))
		for variable, tasks := range inherited {
			values[variable] = append([]ir.Expr(nil), tasks...)
		}
		var tasks func(ir.Expr) []ir.Expr
		tasks = func(x ir.Expr) []ir.Expr {
			switch x := x.(type) {
			case *ir.Task:
				return []ir.Expr{x}
			case *ir.Call, *ir.Invoke:
				if x.Type().Kind() == ir.KAsync {
					inputs, own := borrowedTaskInputs(x)
					var out []ir.Expr
					for _, input := range inputs {
						out = append(out, tasks(input)...)
					}
					if own {
						out = append(out, x)
					}
					return out
				}
			case *ir.ViewValue:
				return tasks(x.X)
			case *ir.VarRef:
				return values[x.Var]
			case *ir.Transfer:
				return tasks(x.X)
			case *ir.Clone:
				return tasks(x.X)
			case *ir.Some:
				return tasks(x.X)
			case *ir.Cond:
				return append(tasks(x.A), tasks(x.B)...)
			case *ir.TupleValue:
				var out []ir.Expr
				for _, e := range x.Elems {
					out = append(out, tasks(e)...)
				}
				return out
			case *ir.GroupValue:
				var out []ir.Expr
				for _, e := range x.Elems {
					out = append(out, tasks(e)...)
				}
				return out
			case *ir.StructLit:
				var out []ir.Expr
				for _, f := range x.Fields {
					out = append(out, tasks(f.Value)...)
				}
				return out
			case *ir.ArrayLit:
				var out []ir.Expr
				for _, e := range x.Elems {
					out = append(out, tasks(e)...)
				}
				return out
			}
			return nil
		}
		markHandled := func(x ir.Expr) {
			for _, task := range tasks(x) {
				handled[task] = true
			}
		}
		var visit func(any) bool
		visit = func(node any) bool {
			switch n := node.(type) {
			case *ir.Arrow:
				scope(n.Func.Body, values)
				return false
			case *ir.Task:
				launched[n] = true
				scope(n.Body, values)
				return false
			case *ir.Let:
				ir.Walk(n.Value, visit)
				values[n.Var] = tasks(n.Value)
				if n.Var.Name == "_" {
					for _, origin := range values[n.Var] {
						launched[origin] = true
					}
				}
				return false
			case *ir.Assign:
				ir.Walk(n.Value, visit)
				values[n.Var] = tasks(n.Value)
				return false
			case *ir.Return:
				markHandled(n.Value)
			case *ir.ExprStmt:
				if call, ok := n.X.(*ir.Call); ok && call.Type().Kind() == ir.KAsync {
					launched[call] = true
				}
			case *ir.Call:
				params := c.taskParams(n.Func)
				for i, arg := range n.Args {
					if params[i] {
						markHandled(arg)
					}
				}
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
				markHandled(n.X)
			case *ir.TaskCombine:
				markHandled(n.X)
			}
			return true
		}
		ir.Walk(body, visit)
	}
	for _, fn := range funcs {
		scope(fn.Body, nil)
	}
	warn := func(expr ir.Expr) {
		pos, present := c.taskPositions[expr]
		if !present {
			return
		}
		if !c.unhandledTask(expr, map[*ir.Func]bool{}) {
			return
		}
		c.warnf(pos, "tarea huérfana sin manejo de error; agrega rescue(e) { } o llama .wait()")
	}
	for task := range launched {
		if !handled[task] {
			warn(task)
		}
	}
}

func (c *checker) unwaitedTaskOrigins(value ir.Expr) []ir.Expr {
	var origins []ir.Expr
	for _, receipt := range c.st.receipts(value) {
		if receipt.origin == nil || c.st.waitedReceipts[receipt] {
			continue
		}
		if branches, ok := c.blockTasks[receipt.origin]; ok {
			origins = append(origins, branches...)
		} else {
			origins = append(origins, receipt.origin)
		}
	}
	return origins
}

func (c *checker) unhandledTask(x ir.Expr, active map[*ir.Func]bool) bool {
	switch x := x.(type) {
	case *ir.Task:
		return x.Body.Rescue == nil && !x.Handled && (x.Direct == nil || x.Direct.Body == nil || x.Direct.Body.Rescue == nil)
	case *ir.Call:
		fn := methodOrigin(x.Func)
		if active[fn] {
			return false
		}
		active[fn] = true
		defer delete(active, fn)
		for _, origin := range c.taskReturns[fn] {
			if c.unhandledTask(origin, active) {
				return true
			}
		}
	}
	return false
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
