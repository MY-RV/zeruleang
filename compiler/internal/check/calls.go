package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/adapter"
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

func (c *checker) call(e *syntax.Call, want ir.Type) ir.Expr {
	if x := c.specialCall(e, want); x != nil {
		return x
	}
	fun := e.Fun
	var explicit []*syntax.TypeExpr
	if app, ok := fun.(*syntax.TypeApply); ok {
		fun = app.X
		explicit = app.Args
	}
	if c.printStmt(e) != nil {
		c.errf(e.Pos, "this call returns nothing; use it as a statement")
		return bad
	}
	if x, ok := c.enumCall(e); ok {
		return x
	}
	loanCount := len(c.loans)
	defer func() { c.loans = c.loans[:loanCount] }()
	switch f := fun.(type) {
	case *syntax.Ident:
		return c.callIdent(e, f, explicit, want)
	case *syntax.Selector:
		return c.callSelector(e, f, explicit, want)
	default:
		recv := c.expr(fun, ir.Invalid)
		if x := c.invoke(recv, e.Args, e.Pos); x != nil {
			return x
		}
		fn := c.method(recv.Type(), "[call]", false)
		if fn == nil {
			c.errf(e.Pos, "this value cannot be called; add [call]")
		}
		return c.callFunction(e, fn, recv, explicit, want)
	}
}

func (c *checker) specialCall(e *syntax.Call, want ir.Type) ir.Expr {
	if id, ok := e.Fun.(*syntax.Ident); ok && id.Name == "release" {
		if vi := c.lookup(id.Name); vi != nil && vi.v.Type == ir.ActiveLock {
			return c.releaseActive(e, c.ident(id))
		}
	}
	if call, _ := c.externNew(e); call != nil {
		c.errf(e.Pos, externPlacement)
		return bad
	}
	if sel, app := optionalSelector(e.Fun); sel != nil {
		return c.optionalCall(e, sel, app, want)
	}
	if x, handled := c.inputCall(e); handled {
		return x
	}
	if c.languageName(e.Fun) == "error" {
		if len(e.Args) != 1 {
			c.errf(e.Pos, "error() takes a text message")
			return bad
		}
		msg := c.expr(e.Args[0], ir.String)
		c.assignable(msg, ir.String, e.Args[0].ExprPos())
		return &ir.ErrorValue{Msg: msg, T: c.errorType}
	}

	if sel, ok := e.Fun.(*syntax.Selector); ok && sel.Associated {
		if x, handled := c.yieldConstructor(e, sel, want); handled {
			return x
		}
	}
	return nil
}

func (c *checker) callIdent(e *syntax.Call, f *syntax.Ident, explicit []*syntax.TypeExpr, want ir.Type) ir.Expr {
	if c.fn != nil && c.fn.Receiver != nil {
		if method := c.method(c.fn.Owner, f.Name, false); method != nil {
			if c.funcs[f.Name] != nil || c.lookup(f.Name) != nil {
				c.errf(f.Pos, "ambiguous: %s also names a method; use this.%s(…)", f.Name, f.Name)
				return bad
			}
			copy := *e
			copy.Fun = &syntax.Selector{Pos: f.Pos, X: &syntax.Ident{Pos: f.Pos, Name: "this"}, Name: f.Name}
			return c.call(&copy, want)
		}
	}
	var recv ir.Expr
	fn := c.funcs[f.Name]
	if fn == nil {
		if local := c.lookup(f.Name); local != nil {
			recv = c.callable(f, local.v.Type)
			if x := c.invoke(recv, e.Args, e.Pos); x != nil {
				return x
			}
			fn = c.method(recv.Type(), "[call]", false)
			if fn == nil {
				c.errf(f.Pos, "%s is not a function; add [call]", f.Name)
			}
		} else if c.fn == nil || c.fn.Receiver == nil || !c.conditionalMethodError(c.fn.Owner, f.Name, f.Pos) {
			if !c.nameHint(f.Pos, f.Name) {
				c.errf(f.Pos, "function %s does not exist", f.Name)
			}
		}
	} else if fn == c.entry {
		c.errf(f.Pos, "main() is the entry point and cannot be called")
	}
	return c.callFunction(e, fn, recv, explicit, want)
}

func (c *checker) callSelector(e *syntax.Call, f *syntax.Selector, explicit []*syntax.TypeExpr, want ir.Type) ir.Expr {
	if direct, ok := c.externMethod(f); ok {
		if direct == nil {
			c.errf(f.Pos, "C interface does not declare %s()", f.Name)
		}
		return c.callFunction(e, direct, nil, explicit, want)
	}
	if fn, call := c.looseCall(e, f); fn != nil {
		if len(explicit) != 0 && !f.Associated {
			c.errf(f.Pos, "%s infers its types; remove <…>", f.Name)
			return bad
		}
		return c.callFunction(call, fn, nil, explicit, want)
	}
	if f.Associated {
		if x := c.associatedBuiltin(e, f, explicit, want); x != nil {
			return x
		}
	}
	if x := c.hintedBuiltin(e, f); x != nil {
		return x
	}
	if f.Associated {
		return c.callAssociated(e, f, explicit, want)
	}
	return c.callMethod(e, f, explicit, want)
}

func (c *checker) callAssociated(e *syntax.Call, f *syntax.Selector, explicit []*syntax.TypeExpr, want ir.Type) ir.Expr {
	id, ok := f.X.(*syntax.Ident)
	var ownerArgs []*syntax.TypeExpr
	if app, yes := f.X.(*syntax.TypeApply); yes {
		id, ok = app.X.(*syntax.Ident)
		ownerArgs = app.Args
	}
	if !ok || (c.namedStruct(id.Name) == nil && c.enums[id.Name] == nil) {
		if ok && c.nameHint(id.Pos, id.Name) {
			return c.unresolvedCall(e)
		}
		c.errf(f.Pos, "call an associated function with Type:%s(…)", f.Name)
		return c.unresolvedCall(e)
	}
	owner := c.ownerType(id.Name)
	if st, yes := owner.(*ir.Struct); yes && len(ownerArgs) > 0 {
		var ts []ir.Type
		for _, a := range ownerArgs {
			ts = append(ts, c.valueTypeArg(a))
		}
		if len(ts) != len(st.TypeParams) {
			c.errf(e.Pos, "%s takes %d types", st.Name, len(st.TypeParams))
			return bad
		}
		c.checkConstraints(st.TypeParams, ts, e.Pos)
		owner = ir.Instantiate(st, ts)
	}
	if owner == ir.CancelToken {
		return c.cancelCall(e, f, nil, explicit)
	}
	fn := c.method(owner, f.Name, true)
	if fn == nil {
		c.errf(f.Pos, "%s has no associated function %s", owner, f.Name)
	}
	return c.callFunction(e, fn, nil, explicit, want)
}

func (c *checker) callMethod(e *syntax.Call, f *syntax.Selector, explicit []*syntax.TypeExpr, want ir.Type) ir.Expr {
	if t, ok := c.typeHint(f).(*ir.Function); ok {
		fun := c.callable(f, t)
		if fun.Type() == ir.Invalid {
			return bad
		}
		return c.invoke(fun, e.Args, e.Pos)
	}
	var recv ir.Expr
	before := len(c.errs)
	hint := c.typeHint(f.X)
	if c.invocableField(hint, f.Name) != nil && c.method(hint, f.Name, false) == nil {
		// Leer un campo no requiere que los demás campos sigan presentes.
		recv = c.placeExpr(f.X)
	} else {
		recv = c.expr(f.X, ir.Invalid)
	}
	if ir.IsCollection(recv.Type()) && len(c.errs) != before {
		return bad
	}
	if x := c.receiverBuiltin(e, f, recv, explicit); x != nil {
		return x
	}
	var fn *ir.Func
	if owner := recv.Type(); owner != ir.Invalid {
		name := f.Name
		if name == "[-]" && len(e.Args) == 0 {
			name = "[-u]"
		}
		fn = c.method(owner, name, false)
		if fn == nil {
			if raw := rawTextType(owner); raw != nil && (name == "toUpper" || name == "toLower") {
				c.errf(f.Pos, "%s has no method %s; convert to %s first", owner, name, raw)
				return bad
			} else if name == "next" && compilerSequence(owner) {
				c.errf(f.Pos, "use a for loop with a value of type %s: %s", owner, iteratorMissingEndValue)
			} else if c.methodAmbiguities[methodKey{owner, name}] {
				c.errf(f.Pos, "multiple %s extensions apply to %s; import with an alias", name, owner)
			} else if c.legacyMathMethod(owner, name, f) {
				return c.unresolvedCall(e)
			} else if family, method := lookupBuiltinMethod(owner, name); family == builtinNumber {
				if len(explicit) != 0 {
					c.errf(e.Pos, "%s is not generic; remove <…>", name)
					return bad
				}
				return c.numberCall(e, f, recv, method)
			} else if !c.conditionalMethodError(owner, name, f.Pos) {
				field := c.invocableField(owner, name)
				if field == nil {
					c.errf(f.Pos, "%s has no method %s%s", owner.String(), f.Name, handleHint(owner)+timeHint(owner, f.Name, len(e.Args)))
					return c.unresolvedCall(e)
				}
				if mustLockArg(owner.(*ir.Struct)) != nil && !c.hasCustomLock(recv) {
					c.errf(f.Pos, "field %s of %s requires lock because it implements MustLock", field.Name, owner)
					return bad
				}
				recv = c.structField(recv, owner.(*ir.Struct), field, f.Pos, true)
				if recv.Type().Kind() == ir.KOptional {
					c.emptyError(recv, f.Pos)
					return c.unresolvedCall(e)
				}
				if x := c.invoke(recv, e.Args, e.Pos); x != nil {
					return x
				}
				fn = c.method(recv.Type(), "[call]", false)
				if fn == nil {
					c.errf(f.Pos, "%s is not a function; add [call]", f.Name)
				}
			}
		}
	} else if recv.Type() != ir.Invalid {
		c.errf(f.Pos, "%s has no methods", recv.Type())
	}
	return c.callFunction(e, fn, recv, explicit, want)
}

func (c *checker) unresolvedCall(e *syntax.Call) ir.Expr {
	// Sin resolver la llamada no conocemos el nivel que exige.
	if frame := c.unsafeFrame; frame != nil && frame.site.level != ir.UnsafeNone {
		c.unsafeUses[frame.site] = frame.site.level
	}
	for _, a := range e.Args {
		c.expr(a, ir.Invalid)
	}
	return bad
}

func (c *checker) callFunction(e *syntax.Call, fn *ir.Func, recv ir.Expr, explicit []*syntax.TypeExpr, want ir.Type) ir.Expr {
	if fn == nil {
		return c.unresolvedCall(e)
	}
	if fn.IsMathDeclaration() {
		return c.mathCall(e, fn, explicit, want)
	}
	c.checkUnsafeCall(fn, e.Pos)
	if fn.Name == "[clone]" && c.recursiveClone(recv, e.Pos) {
		return bad
	}
	if len(fn.ReceiverParams) > 0 && recv != nil {
		origin := methodOrigin(fn)
		sub := map[*ir.TypeParam]ir.Type{}
		if _, ok := origin.Owner.(*ir.Interface); ok {
			inferType(origin.Owner, fn.Owner, sub)
		} else {
			inferType(origin.Owner, recv.Type(), sub)
		}
		var args []ir.Type
		for _, p := range fn.ReceiverParams {
			args = append(args, sub[p])
		}
		c.checkConstraints(fn.ReceiverParams, args, e.Pos)
	}
	fn = c.inferOwner(fn, e.Args, want, e.Pos)
	callName := fn.Name
	fn, concrete := c.genericCall(fn, explicit, e.Args, want, e.Pos)
	c.checkParameterUses(fn, e.Pos)
	c.checkTaskArguments(fn, e.Pos)
	if fn.Owner == nil && fn.Origin != nil {
		needsHelper := concrete || needsConcreteCallableArgs(fn.TypeArgs)
		for _, param := range fn.Params {
			needsHelper = needsHelper || param.NeedsCallbackAdapter()
		}
		if needsHelper {
			fn = c.concreteFunction(fn)
		}
	}
	if fn.Owner != nil {
		c.memberVisible(fn.Vis, fn.Owner, e.Pos, "method "+fn.Name)
		if fn.Module != c.module {
			c.signatureVisible(fn, e.Pos)
		}
	}
	out := c.checkCallArguments(e, fn, recv, callName)
	if out == nil {
		return bad
	}
	if ir.IsCollection(fn.Owner) && !fn.Extension && fn.Name == "get" {
		elem := fn.Owner.(*ir.Struct).Args[1]
		return c.finishGet(e, &ir.IterableCall{Name: "get", X: recv, Arg: out.Args[0], Elem: elem, T: ir.OptionalOf(elem)})
	}
	return c.finishCall(e, out)
}

func (c *checker) checkCallArguments(e *syntax.Call, fn *ir.Func, recv ir.Expr, callName string) *ir.Call {
	variadic := len(fn.Params) > 0 && fn.Params[len(fn.Params)-1].Variadic
	slots := c.slots[fn]
	if ir.IsCollection(fn.Owner) && !fn.Extension {
		for _, p := range fn.Params {
			slots = append(slots, paramSlot{name: p.Name, vars: []*ir.Var{p}})
		}
	}
	fixed := len(slots)
	if variadic {
		fixed--
	}
	required := fixed
	for required > 0 && slots[required-1].group == nil && slots[required-1].defaultValue != nil {
		required--
	}
	if !variadic && len(e.Args) > fixed || len(e.Args) < required {
		hidden := 0
		if fn.Loose && len(fn.Params) > 0 && fn.Params[0].Name == "this" {
			hidden = 1 // el receptor llegó como primer argumento
		}
		c.errf(e.Pos, "%s() takes %d argument(s), got %d", callName, len(slots)-hidden, len(e.Args)-hidden)
		return nil
	}

	out := &ir.Call{Func: fn, Receiver: recv}
	native, inline := fn.Bridge.(*adapter.Call)
	if inline {
		pos := e.Fun.ExprPos()
		out.Site, out.File = ir.SourcePos{Line: pos.Line, Col: pos.Col}, c.module.Path
	}
	argument := func(x ir.Expr, mode string, p syntax.Pos) ir.Expr {
		return c.prepareArgument(fn, callName, x, mode, p)
	}
	if recv != nil && fn.Name == "[dispose]" {
		if builtinDispose(recv.Type()) {
			c.recordCleanup(recv.Type(), e.Pos)
		}
		out.Receiver = c.disposeReceiver(recv, e.Pos)
	} else if recv != nil {
		out.Receiver = argument(recv, fn.Receiver.Mode, e.Fun.ExprPos())
	}
	for i, slot := range slots {
		if len(slot.vars) == 1 && slot.vars[0].Variadic {
			out.Args = append(out.Args, c.variadicArgs(e.Args[min(i, len(e.Args)):], slot.vars[0], callArgument(callName)))
			break
		}
		if i >= len(e.Args) {
			param := slot.vars[0]
			x := c.parameterDefault(fn, i, 0, slot.defaultValue, param.Type, out)
			if param.Mode == "&" {
				x = &ir.MutableTemp{X: x}
			}
			out.Args = append(out.Args, argument(x, param.Mode, e.Pos))
			continue
		}
		a := e.Args[i]
		if slot.group != nil {
			c.groupCallArgs(a, i, out, argument)
			continue
		}

		param := slot.vars[0]
		genericInput := inline && i < len(native.Inputs) && native.Inputs[i].Generic
		wantParam := param.Type
		if genericInput {
			wantParam = ir.Invalid
		}
		if ft, ok := wantParam.(*ir.Function); ok {
			wantParam = ir.FunctionWithResult(ft.Params, ft.Ret, param.Mode, ft.BorrowedReturn)
		}
		var x ir.Expr
		if param.Mode == "*" {
			x = c.ownedExpr(a, wantParam)
		} else if param.Mode == "&" {
			x = c.mutableExpr(a, wantParam)
		} else {
			x = c.expr(a, wantParam)
		}
		if param.Mode == "&" {
			if some, ok := x.(*ir.Some); ok {
				if u, ok := some.X.(*ir.Unwrap); ok && u.X.Type() == param.Type {
					x = u.X
				}
			}
		}
		if inline && x.Type().Kind() == ir.KFunction {
			if ref, ok := x.(*ir.FuncRef); ok {
				ref.RustCallback = true
			} else {
				c.escapeClosure(x, false, a.ExprPos())
				if ft := x.Type().(*ir.Function); ft.Mode != "" {
					c.errf(a.ExprPos(), "%s needs a callback that can be called repeatedly without exclusive or consumed captures", native.Path)
				} else if !c.threadTransferValue(x) {
					c.errf(a.ExprPos(), "%s callback must own its captures and be transferable to another thread", native.Path)
				}
			}
		}
		c.checkCallbackView(x, param.CallbackPattern, a.ExprPos())
		if !genericInput {
			x = c.arrayArgumentView(x, param, a.ExprPos())
			c.assignable(x, wantParam, a.ExprPos())
		}
		if inline && native.ReturnInput == param.Name {
			out.NativeResult = x.Type()
		}
		if ref, ok := x.(*ir.FuncRef); ok && ref.RustCallback {
			out.Args = append(out.Args, ref)
		} else {
			out.Args = append(out.Args, argument(x, param.Mode, a.ExprPos()))
		}
	}
	return out
}

func (c *checker) prepareArgument(fn *ir.Func, callName string, x ir.Expr, mode string, p syntax.Pos) ir.Expr {
	if mode != "*" && root(x) == nil {
		c.recordCleanup(x.Type(), p)
	}
	if _, ok := x.(*ir.MutableTemp); ok {
		return x
	}
	if field := structField(x); field != nil && field.Field.Optional && mode == "*" {
		return c.consume(x, callArgument(callName), p)
	}
	if mode != "&" && ir.IsCopy(x.Type()) && (x.Type().Kind() != ir.KStruct || mode == "*") {
		return x
	}
	if mode == "&" {
		if _, literal := x.(*ir.Const); literal && ir.IsCopy(x.Type()) {
			return &ir.MutableTemp{X: x}
		}
		before := len(c.errs)
		c.mutable(x, p)
		if ir.IsCollection(fn.Owner) && len(c.errs) != before {
			return x
		}
		c.forgetTaskReceipts(x)
		if ref, ok := x.(*ir.VarRef); ok && ref.Type().Kind() == ir.KOptional {
			c.invalidate(ref.Var)
		}
	}
	if mode != "*" {
		c.borrowArrow(x, p)
	}
	if mode == "*" {
		return c.consume(x, callArgument(callName), p)
	}
	if ref, ok := x.(*ir.VarRef); ok && ir.BorrowedVariadic(ref.Var) {
		c.needClone(x, p, "argument array contains borrows")
	}
	if fn.Bridge == nil || !isPointerOption(x) {
		c.borrowArgument(x, mode, p)
	}
	return x
}

func (c *checker) finishCall(e *syntax.Call, out *ir.Call) ir.Expr {
	fn := out.Func
	if printArrayView(out) || c.specializeView(out) {
		fn = c.concreteFunction(fn)
		out.Func = fn
	}
	c.checkTokenArgs(out.Args, fn.Params, e.Pos)
	for i, x := range out.Args {
		if x.Type().Kind() == ir.KFunction {
			c.callbackRelease(x, directReleaseCallback(fn, i), e.Pos)
		}
		if x.Type() == ir.ActiveLock && i < len(fn.Params) {
			v := root(x)
			releases := directReleaseCallback(fn, i)
			if a, ok := c.st.manual[v]; ok && a.status != held && !releases {
				c.errf(e.Pos, "cannot pass a permit that may have been released by release")
			}
			if fn.Params[i].Mode == "&" {
				c.callbackActive(v, releases, e.Pos)
			}
		}
	}
	if fn.Owner == nil && fn.Origin != nil && fn.ReturnBorrow != nil {
		for _, source := range fn.ReturnBorrow.Sources {
			if source >= 0 && source < len(out.Args) && erasedUTFSource(fn, source) {
				// El cuerpo se comprobó contra el contrato genérico. Revisarlo
				// otra vez como UTF perdería las operaciones sobre sus unidades.
				continue
			}
			if source >= 0 && source < len(out.Args) && fn.Params[source].Generic && (genericViewTemporary(out.Args[source]) || !ir.IsCloneable(out.Args[source].Type())) {
				// Pasar directamente el slice concreto o el objeto de trait.
				out.Func = c.concreteFunction(fn)
				fn = out.Func
				break
			}
		}
	}

	waitsFor := c.taskParams(out.Func)
	for i, arg := range out.Args {
		if consumes, waits := waitsFor[i]; waits {
			c.observeTaskArgument(arg, e.Pos, consumes)
		}
	}
	if len(out.Prepare) > 0 && borrowsCallTemporary(out, fn.ReturnBorrow) && c.cloning != e {
		return c.needClone(out, e.Pos, "result outlives the temporary argument")
	}
	if _, async := out.Type().(*ir.Async); async && c.taskPositions != nil {
		c.taskPositions[out] = e.Pos
	}
	return out
}
