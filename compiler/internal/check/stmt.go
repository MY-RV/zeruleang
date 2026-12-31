package check

import (
	"fmt"
	"slices"
	"strconv"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

func (c *checker) block(b *syntax.Block) *ir.Block {
	return c.blockWithUnsafe(b, c.unsafeFrame)
}

func (c *checker) blockWithUnsafe(b *syntax.Block, frame *unsafeFrame) *ir.Block {
	outerUnsafe := c.unsafeFrame
	c.unsafeFrame = frame
	defer func() { c.unsafeFrame = outerUnsafe }()

	out := &ir.Block{Label: c.freshName("scope"), EnterSelection: c.selectionBodies[b]}
	previousCleanup := c.cleanupBlock
	c.cleanupBlock = out
	c.push()
	defer func() {
		c.pop()
		c.cleanupBlock = previousCleanup
	}()
	c.blockScopes = append(c.blockScopes, out.Label)
	defer func() {
		c.st.releaseBlock(out.Label)
		c.finishDeferred(out.Label)
		c.blockScopes = c.blockScopes[:len(c.blockScopes)-1]
		for v, targets := range c.deferred {
			delete(targets, out.Label)
			if len(targets) == 0 {
				delete(c.deferred, v)
			}
		}
	}()
	if c.viewScopeExits != nil {
		c.viewScopeExits[out.Label] = c.liveViewAfter
		defer delete(c.viewScopeExits, out.Label)
	}
	var failed *flowState
	if b.Rescue != nil {
		failed = c.st.liveCopy()
		c.failureFrames = append(c.failureFrames, failed)
	}
	after, reads := c.liveViewAfter, c.liveViewReads
	defer func() { c.liveViewAfter, c.liveViewReads = after, reads }()
	next := make([]liveViews, len(b.Stmts)+1)
	next[len(b.Stmts)] = after
	if b.Rescue != nil {
		next[len(b.Stmts)] = joinLiveViews(after, liveBeforeViewBlock(b.Rescue.Body, after, c.liveViewLoop))
	}
	for i := len(b.Stmts) - 1; i >= 0; i-- {
		next[i] = liveBeforeViewStmt(b.Stmts[i], next[i+1], c.liveViewLoop)
	}
	for i, s := range b.Stmts {
		c.liveViewAfter = next[i+1]
		c.liveViewReads = joinLiveViews(next[i+1], viewReads(s))
		if b.Arrow && (c.blockReturn == nil || !c.blockReturn.valueRequired) {
			if r, ok := s.(*syntax.ReturnStmt); ok {
				if call, ok := r.Value.(*syntax.Call); ok && (c.isOutputCall(call) || c.typeHint(call) == ir.Void) {
					s = &syntax.ExprStmt{Pos: r.Pos, X: call}
				}
			}
		}
		region := c.manualRegion(s)
		st := c.stmt(s)
		if region != nil && st != nil {
			if out.Manual == nil {
				out.Manual = map[ir.Stmt]*ir.ManualRegion{}
			}
			out.Manual[st] = region
		}

		if st != nil {
			out.Stmts = append(out.Stmts, st)
		}
	}
	if b.Rescue != nil {
		c.unsafeFrame = outerUnsafe
		c.liveViewAfter = after
		normal := c.st
		c.failureFrames = c.failureFrames[:len(c.failureFrames)-1]
		c.st = failed
		bodyScope := c.scope
		c.scope = bodyScope.parent
		restore := c.enterLockRescue()
		c.push()
		e := c.declare(b.Rescue.Name, b.Rescue.Pos, c.errorType, true)
		out.Rescue = &ir.Rescue{Error: e, Body: c.block(b.Rescue.Body)}
		c.pop()
		restore()
		c.scope = bodyScope
		c.st = merge(normal, c.st)
	}
	c.closeActive(out.Label)
	out.Diverges = c.st.dead
	return out
}

var assignOps = map[syntax.Kind]string{
	syntax.ASSIGN: "=", syntax.ADD_ASSIGN: "+=", syntax.SUB_ASSIGN: "-=",
	syntax.MUL_ASSIGN: "*=", syntax.QUO_ASSIGN: "/=", syntax.REM_ASSIGN: "%=", syntax.AND_ASSIGN: "&=", syntax.OR_ASSIGN: "|=", syntax.XOR_ASSIGN: "^=", syntax.SHL_ASSIGN: "<<=", syntax.SHR_ASSIGN: ">>=",
}

func (c *checker) checkedStmt(s syntax.Stmt) ir.Stmt {
	switch s := s.(type) {
	case *syntax.YieldStmt:
		if c.inLock() {
			c.errf(s.Pos, "cannot yield inside lock; release the permit first")
			return nil
		}
		if c.yieldElem == nil || c.deferDepth > 0 {
			c.errf(s.Pos, "yield is only allowed in a Yield<T> body outside defer")
			return nil
		}
		x := c.ownedExpr(s.Value, c.yieldElem)
		c.assignable(x, c.yieldElem, s.Pos)
		return &ir.YieldStmt{Value: c.consume(x, transferPurpose{kind: moveYield}, s.Pos)}
	case *syntax.SwitchExpr:
		if s.Type != nil && c.blockReturn != nil && c.blockReturn.implicit && c.blockReturn.want != ir.Void {
			t := c.resolveType(s.Type)
			ctx := c.blockReturn
			if ctx.want == ir.Invalid {
				ctx.want = t
			} else {
				c.assignable(&ir.Const{T: t}, ctx.want, s.Pos)
			}
			copy := *s
			copy.Type = nil
			out := c.switchExpr(&copy, ir.Void, false).(*ir.Switch)
			if !c.st.dead && !nullableValue(t) {
				c.errf(s.Pos, "missing return: typed match has a case without a value; use %s?", t)
			}
			return out
		}
		return c.switchExpr(s, ir.Void, s.Type != nil).(*ir.Switch)
	case *syntax.DeclStmt:
		want := ir.Invalid
		if s.Type != nil {
			want = c.resolveType(s.Type)
		}
		if s.Value == nil {
			c.errf(s.Pos, "a variable declaration needs a value; add = … to the declaration of %s", s.Name)
			c.declare(s.Name, s.Pos, want, s.Fixed)
			return nil
		}
		opened := c.openGet
		if s.Name == "_" {
			c.openGet = unparen(s.Value)
		}
		var val ir.Expr
		if c.escaping[s.Name] {
			val = c.ownedExpr(s.Value, want)
		} else {
			val = c.expr(s.Value, want)
		}
		c.openGet = opened
		if get := openedGet(val); get != nil && s.Name == "_" {
			return &ir.ExprStmt{X: get, Discard: true}
		}
		rename := c.renameSource(s, val)
		if want != val.Type() {
			val = c.openVoidResult(val)
		}
		if g, ok := val.Type().(*ir.Group); ok {
			if s.Type != nil {
				c.assignable(val, want, s.Value.ExprPos())
			}
			return c.groupLocal(s, val, g)
		}
		t := want
		if s.Type == nil {
			t = val.Type()
		} else {
			if lending, ok := lendingBinding(t, val); ok {
				t = lending
			}
			c.assignable(val, t, s.Value.ExprPos())
		}
		if val.Type() == ir.Void {
			c.errf(s.Value.ExprPos(), "this expression returns nothing; there is no value to store in %s", s.Name)
			t = ir.Invalid
		}

		if m, ok := val.(*ir.ManualLock); ok && s.Name == "_" {
			v := c.declare(s.Name, s.Pos, t, s.Fixed)
			c.bindActive(m, v, nil, &syntax.MultiStmt{Pos: s.Pos, Define: true})
			return &ir.Let{Var: v, Value: val}
		}
		receipts := c.st.timedReceipts(val)
		partners := c.pairPartners(val)
		if _, ok := t.(*ir.Function); ok {
			if _, ok := val.(*ir.Arrow); !ok {
				val = c.consume(val, transferPurpose{kind: moveLocalArrow}, s.Value.ExprPos())
			}
		} else if ir.LazyCursorElem(t) != nil || t == ir.TextRunes {
			val = c.consumeCursor(val, assignmentTo(s.Name), s.Value.ExprPos())
		} else if view, _ := c.viewOf(val); view == nil {
			val = c.consume(val, assignmentTo(s.Name), s.Value.ExprPos())
		}
		v := c.declare(s.Name, s.Pos, t, s.Fixed)
		if rename != "" {
			c.lookup(s.Name).rename = rename
		}
		v.TargetArch = s.Fixed && ir.IsTargetArch(val)
		if s.Name != "_" && t.Kind() == ir.KPointer {
			c.lookup(s.Name).pointerTarget = c.pointerTarget(val)
		}
		if s.Fixed && s.Name != "_" && ir.IsNumeric(t) {
			c.lookup(s.Name).fixedNumber = c.numberConstant(val, s.Pos)
		}
		c.bindOptionField(v, val, s.Pos)
		c.bindKeys(v, val, s.Pos)
		c.recordOptionalWrite(v, val)
		for _, other := range partners {
			c.linkPair(v, other)
		}
		val = c.keepReturnedView(v, val, s.Value.ExprPos())
		c.bindView(v, val, s.Value.ExprPos())
		c.bindContainer(v, val)
		c.bindOwner(v, val, s.Pos, true)
		c.bindClosure(v, val, s.Pos)
		c.st.bindTaskReceipts(&ir.VarRef{Var: v}, val)
		c.st.bindTimedWait(receipts, []*ir.Var{v})
		c.st.bindTimedTest(v, val)
		return &ir.Let{Var: v, Value: val}

	case *syntax.MultiStmt:
		return c.multi(s)
	case *syntax.AssignStmt:
		return c.assign(s)

	case *syntax.ExprStmt:
		return c.exprStmt(s, false)

	case *syntax.DeferStmt:
		return c.deferStmt(s)
	case *syntax.ReturnStmt:
		if s.Composed {
			_, checked := s.Value.(*syntax.CheckedExpr)
			_, task := s.Value.(*syntax.TaskExpr)
			if c.blockReturn == nil || c.blockReturn.want == ir.Void || !c.deferAllows(c.blockReturn) || (checked || task) && c.blockReturn == c.taskReturn {
				if _, ok := s.Value.(*syntax.BlockExpr); ok {
					return &ir.ExprStmt{X: c.expr(s.Value, ir.Invalid)}
				}
				return c.stmt(&syntax.ExprStmt{Pos: s.Pos, X: s.Value})
			}
		}
		if s.Function && c.taskReturn != nil {
			if !c.deferAllows(c.taskReturn) {
				c.errf(s.Pos, "return cannot cross the defer boundary; defer runs on scope exit")
			}
			prior := c.blockReturn
			c.blockReturn = c.taskReturn
			r := c.blockExit(s)
			c.blockReturn = prior
			return r
		}
		if !s.Function && (s.Label == "" || s.Label != c.fn.Label || c.taskReturn != nil) {
			for ctx := c.blockReturn; ctx != nil; ctx = ctx.outer {
				if s.Label != "" && ctx.name == s.Label || s.Label == "" && ctx.implicit {
					if ctx.deferBody && s.Value != nil {
						c.errf(s.Pos, "return cannot cross the defer boundary; defer runs on scope exit")
						return nil
					}
					if !c.deferAllows(ctx) {
						c.errf(s.Pos, "return cannot cross the defer boundary; defer runs on scope exit")
					}
					prior := c.blockReturn
					c.blockReturn = ctx
					r := c.blockExit(s)
					c.blockReturn = prior
					return r
				}
			}
			if s.Label != "" {
				c.errf(s.Pos, "no enclosing scope with label #%s", s.Label)
				return nil
			}
		}
		if c.deferDepth > 0 {
			c.errf(s.Pos, "return cannot cross the defer boundary; defer runs on scope exit")
		}
		for ctx := c.blockReturn; ctx != nil; ctx = ctx.outer {
			ctx.escaped = true
		}
		defer c.warnActiveExit()
		r := &ir.Return{}
		if c.arrow != nil && c.fn.Ret == ir.Invalid {
			if s.Value == nil {
				c.fn.Ret = ir.Void
			} else {
				r.Value = c.ownedExpr(s.Value, ir.Invalid)
				c.fn.Ret = r.Value.Type()
				if ir.LazyCursorElem(r.Value.Type()) != nil {
					r.Value = c.cursorReturn(r.Value, s.Pos)
				} else if len(c.memoryDeps(r.Value)) != 0 {
					r.Value = c.memoryReturn(r.Value, s.Pos)
				} else {
					r.Value = c.consume(r.Value, transferPurpose{kind: moveReturn}, s.Pos)
				}
				c.checkCleanup(nil)
				c.st.dead = true
				return r
			}
		}
		switch {
		case s.Value == nil && c.fn.Ret != ir.Void && c.fn.Ret != ir.Invalid:
			c.errf(s.Pos, "%s() must return %s", c.fn.Name, c.fn.Ret)
		case s.Value != nil && c.fn.Ret == ir.Void:
			c.errf(s.Value.ExprPos(), "%s() returns nothing; remove the value or declare the type: %s(): T", c.fn.Name, c.fn.Name)
		case s.Value != nil:
			closeViewExpr := c.openViewExpr(s.Value, c.fn.Ret, c.arrow == nil)
			r.Value = c.returnResult(c.ownedReturnExpr(s.Value, c.fn.Ret), c.fn.Ret, s.Pos)
			closeViewExpr()
			if lending, ok := lendingBinding(c.fn.Ret, r.Value); ok && c.arrow == nil {
				c.fn.Ret = lending
				c.concreteChanged = true
			}
			if b := c.fn.ReturnBorrow; b != nil && b.Mutable {
				r.Value = c.returnView(r.Value, s.Value.ExprPos())
			} else if len(c.memoryDeps(r.Value)) != 0 {
				c.assignable(r.Value, c.fn.Ret, s.Value.ExprPos())
				r.Value = c.memoryReturn(r.Value, s.Value.ExprPos())
			} else if ir.LazyCursorElem(r.Value.Type()) != nil {
				r.Value = c.cursorReturn(r.Value, s.Value.ExprPos())
				c.assignable(r.Value, c.fn.Ret, s.Value.ExprPos())
			} else {
				c.assignable(r.Value, c.fn.Ret, s.Value.ExprPos())
				if _, tuple := r.Value.(*ir.TupleValue); !tuple && c.arrow == nil {
					r.Value = c.returnView(r.Value, s.Value.ExprPos())
				} else if c.arrow != nil {
					r.Value = c.arrowResult(r.Value, s.Value.ExprPos())
				}
			}
		}
		if _, async := c.fn.Ret.(*ir.Async); async && !c.st.dead && r.Value != nil {
			c.taskReturns[c.fn] = append(c.taskReturns[c.fn], c.unwaitedTaskOrigins(r.Value)...)
		}
		c.checkCleanup(nil)
		c.st.dead = true
		return r

	case *syntax.IfStmt:
		return c.ifStmt(s)

	case *syntax.ForStmt:
		return c.forStmt(s)

	case *syntax.BranchStmt:
		if s.Tok == syntax.BREAK {
			for ctx := c.blockReturn; ctx != nil; ctx = ctx.outer {
				if ctx.switchScope && (s.Label != "" && ctx.name == s.Label || s.Label == "" && ctx.loopDepth == len(c.loops)) {
					if !c.deferAllows(ctx) {
						c.errf(s.Pos, "break cannot exit a defer")
					}

					c.checkCleanup(ctx.scope)
					ctx.exits = append(ctx.exits, c.st.liveCopy())
					c.st.dead = true
					if ctx.valueRequired {
						c.errf(s.Pos, "missing return: match with a result does not allow break; return a value")
					}
					if ctx.want != ir.Void {
						ctx.empty = true
						r := &ir.Return{Label: ctx.label}
						ctx.returns = append(ctx.returns, r)
						return r
					}
					return &ir.Break{Label: ctx.label}
				}
			}
		}
		if s.Tok == syntax.BREAK && s.Label != "" && c.findLoop(s.Label) == nil {
			for ctx := c.blockReturn; ctx != nil; ctx = ctx.outer {
				if ctx.name != s.Label {
					continue
				}
				if !c.deferAllows(ctx) {
					c.errf(s.Pos, "break cannot exit a defer")
				}
				c.checkCleanup(ctx.scope)
				ctx.exits = append(ctx.exits, c.st.copy())
				c.st.dead = true
				if ctx.want != ir.Void {
					ctx.empty = true
					r := &ir.Return{Label: ctx.label}
					ctx.returns = append(ctx.returns, r)
					return r
				}
				return &ir.Break{Label: ctx.label}
			}
		}
		word := "break"
		if s.Tok == syntax.CONTINUE {
			word = "continue"
		}

		lc := c.findLoop(s.Label)
		if lc == nil {
			if s.Label != "" {
				c.errf(s.Pos, "no enclosing for loop with label #%s", s.Label)
			} else {
				c.errf(s.Pos, "%s outside a for loop", word)
			}
			return nil
		}
		if c.deferDepth > 0 && lc.depth <= c.deferLoops[len(c.deferLoops)-1] {
			c.errf(s.Pos, "break and continue cannot exit a defer")
		}
		c.checkCleanup(lc.scope)
		if s.Tok == syntax.BREAK {
			if lc.unreachable && lc.result != nil && lc.result.valueRequired {
				c.st.dead = true
				return nil
			}
			if result := lc.result; result != nil && result.valueRequired && !c.st.dead {
				msg := "break leaves the for loop without a value; use return to provide one"
				if result.explicit && !nullableValue(result.want) {
					c.errf(s.Pos, "%s", msg)
				} else {
					c.warnf(s.Pos, "%s", msg)
				}
			}
			lc.breaks = append(lc.breaks, c.st.copy())
		} else {
			lc.conts = append(lc.conts, c.st.copy())
		}
		c.st.dead = true
		branchLabel := s.Label
		if c.blockReturn != nil && lc.depth <= c.blockReturn.loopDepth {
			if lc.out.Label == "" {
				lc.out.Label = c.freshName("loop")
			}
			branchLabel = lc.out.Label
		}
		if s.Tok == syntax.BREAK {
			return &ir.Break{Label: branchLabel}
		}
		return &ir.Continue{Label: branchLabel}

	case *syntax.Block:
		want := ir.Void
		if s.Label != "" {
			want = ir.Invalid
		}
		ctx := c.returnContext(s.Label, want, false, false, s.Pos)
		body := c.block(s)
		if s.Label != "" {
			c.finishValue(ctx, body, ir.Invalid, s.Pos, "block can finish without a value", true)
		}
		c.closeReturn(ctx)
		c.st = merge(append(ctx.exits, c.st)...)
		return &ir.ExprStmt{X: &ir.BlockExpr{T: ctx.want, Body: body, Label: ctx.label}}
	}
	panic(fmt.Sprintf("unknown statement %T", s))
}

const noEffectMessage = "this expression has no effect; store it (x := …) or remove it"

func (c *checker) exprStmt(s *syntax.ExprStmt, arrow bool) ir.Stmt {
	if e, ok := unparen(s.X).(*syntax.UnsafeExpr); ok {
		return &ir.ExprStmt{X: c.unsafeBlock(e, ir.Void, false)}
	}
	if lock, ok := unparen(s.X).(*syntax.LockExpr); ok {
		x := c.lockExpr(lock, ir.Void, false)
		c.warnIgnoredResult(x, arrow, lock.Pos)
		return &ir.ExprStmt{X: x}
	}
	if task, ok := s.X.(*syntax.TaskExpr); ok {
		return &ir.ExprStmt{X: c.task(task, ir.Invalid)}
	}
	if _, ok := s.X.(*syntax.RaiseExpr); ok {
		c.activeFailure()
		return &ir.ExprStmt{X: c.expr(s.X, ir.Invalid)}
	}
	if e, ok := unparen(s.X).(*syntax.CheckedExpr); ok {
		before := len(c.errs)
		var x ir.Expr
		if e.Call == nil && returnedCall(e.Body) == nil {
			x = c.checkedStatement(e)
		} else {
			x = c.checkedValue(e, ir.Invalid, false)
		}
		if !slices.ContainsFunc(c.errs[before:], func(d syntax.Error) bool { return d.Severity != syntax.Warning }) {
			c.warnIgnoredResult(x, arrow, e.Pos)
		}
		return &ir.ExprStmt{X: x}
	}
	if sw, ok := unparen(s.X).(*syntax.SwitchExpr); ok {
		return c.switchExpr(sw, ir.Void, false).(*ir.Switch)
	}
	if call, ok := unparen(s.X).(*syntax.Call); ok {
		if p := c.printStmt(call); p != nil {
			return p
		}
		x := c.expr(call, ir.Invalid)
		c.recordCleanup(x.Type(), s.Pos)
		if m, ok := x.(*ir.ManualLock); ok {
			c.bindActive(m, &ir.Var{Name: "_", Type: m.Type()}, nil, &syntax.MultiStmt{Pos: s.Pos, Define: true})
		}
		c.warnIgnoredResult(x, arrow, s.X.ExprPos())
		return &ir.ExprStmt{X: x}
	}
	want := ir.Invalid
	if _, nilLit := unparen(s.X).(*syntax.NilLit); s.Discard && nilLit {
		want = ir.OptionalOf(ir.Never)
	}
	x := c.expr(s.X, want)
	if _, cast := unparen(s.X).(*syntax.AsExpr); s.Discard || cast && x.Type().Kind() == ir.KResult {
		c.warnIgnoredResult(x, arrow, s.Pos)
		return &ir.ExprStmt{X: x, Discard: s.Discard}
	}
	if !arrow {
		c.errf(s.Pos, noEffectMessage)
	}
	return nil
}

func (c *checker) findLoop(label string) *loopCtx {
	for i := len(c.loops) - 1; i >= 0; i-- {
		if label == "" || c.loops[i].label == label {
			return c.loops[i]
		}
	}
	return nil
}

func (c *checker) assign(s *syntax.AssignStmt) ir.Stmt {
	if target, ok := unparen(s.Target).(*syntax.DerefExpr); ok {
		return c.pointerAssign(s, target)
	}
	if target, ok := unparen(s.Target).(*syntax.Index); ok {
		defer c.writing(target)()
		// La asignación simple evalúa el valor antes del lugar de destino.
		var v ir.Expr
		if s.Op == syntax.ASSIGN {
			v = c.expr(s.Value, c.typeHint(target))
			v = c.containerElement(v, transferPurpose{kind: moveElement}, s.Value.ExprPos())
		}
		x := c.index(target)
		base := x
		if index, ok := x.(*ir.Index); ok {
			base = index.X
			if ir.IsText(base.Type()) {
				c.errf(target.Pos, "cannot assign to text by index; use push, pop, or a copy of its code units")
				return nil
			}
			if base.Type() == ir.TextRunes {
				c.errf(target.Pos, "rune view is read-only; use toRunes() to modify a copy")
				return nil
			}
			c.mutablePlace(base, target.Pos, "[]")
		} else if exclusiveResult(x) == nil {
			if x.Type() != ir.Invalid {
				c.errf(target.Pos, "assignment target must be a single element")
			}
			if v == nil {
				c.expr(s.Value, ir.Invalid)
			}
			return nil
		}
		if s.Op == syntax.ASSIGN {
			c.recordCleanup(x.Type(), s.Pos)
		}
		return c.assignPlace(s, x, base, v)
	}
	if target, ok := unparen(s.Target).(*syntax.Call); ok && s.Op != syntax.ASSIGN {
		// f() += v escribe en lo que f presta con &, igual que x := f(); x += v.
		x := c.expr(target, ir.Invalid)
		if call, ok := x.(*ir.Call); ok && exclusiveResult(call) != nil {
			return c.assignPlace(s, x, x, nil)
		}
		if x.Type() != ir.Invalid {
			c.errf(target.Pos, "%s needs something it can modify; a call lends that only if it is a method with & in front and & on its return type", assignOps[s.Op])
		}
		c.expr(s.Value, ir.Invalid)
		return nil
	}
	if sel, ok := unparen(s.Target).(*syntax.Selector); ok {
		defer c.writing(sel)()
		return c.fieldAssign(s, sel)
	}
	id, ok := unparen(s.Target).(*syntax.Ident)
	if !ok {
		c.errf(s.Target.ExprPos(), "assignment target must be a mutable place, such as a variable, field, or array element")
		return nil
	}
	vi := c.lookup(id.Name)
	if vi == nil && c.fn != nil && c.fn.Receiver != nil {
		if st, ok := c.fn.Owner.(*ir.Struct); ok && st.FieldByName(id.Name) != nil {
			return c.fieldAssign(s, &syntax.Selector{Pos: id.Pos, X: &syntax.Ident{Pos: id.Pos, Name: "this"}, Name: id.Name})
		}
	}
	if vi == nil {
		if c.constants[id.Name] != nil {
			c.errf(id.Pos, "%s is a constant and cannot be reassigned", id.Name)
		} else if c.funcs[id.Name] != nil {
			c.errf(id.Pos, "%s is a function and cannot be assigned to", id.Name)
		} else {
			c.errf(id.Pos, "%s does not exist; declare it with %s := …", id.Name, id.Name)
		}
		c.expr(s.Value, ir.Invalid)
		return nil
	}
	if vi.v.KeyValue && s.Op == syntax.ASSIGN {
		c.checkKeyValue(vi.v, id.Pos)
	}
	if containsActive(vi.v.Type) {
		c.errf(s.Pos, "cannot reassign an ActiveLock")
		return nil
	}
	if ir.IsKeyType(vi.v.Type) {
		c.errf(id.Pos, "declare new lock keys to change the targets of %s", vi.v.Name)
		return nil
	}
	init := c.st.initialization[vi.v]
	if vi.group != nil {
		return c.groupAssign(s, vi)
	}
	op := assignOps[s.Op]
	switch {
	case vi.v.LockValue && vi.v.Mode == "":
		c.errf(id.Pos, "read permit in lock does not allow mutation or borrowing with &")
	case vi.v.Param && !c.replaceParam(vi.v):
		c.errf(id.Pos, "%s is a borrowed parameter and cannot be reassigned", id.Name)
	case vi.fixed && !vi.v.Param && (op != "=" || init != unassigned):
		c.errf(id.Pos, "%s is fixed (!) and cannot be reassigned", id.Name)
	case c.borrowed(vi.v):
		c.errf(id.Pos, "%s has an active borrow; modify it after the borrow ends", id.Name)
	}
	if op != "=" {
		c.use(vi, id.Pos)
	}
	if op == "=" {
		c.globalAccess(vi, id.Pos)
		c.releaseReturnedViews(vi.v, "")
	}
	c.capture(vi.v, "&")
	c.checkLoans(vi.v, "", "&", id.Pos)
	if op != "=" && c.method(vi.v.Type, operatorProtocol[op[:len(op)-1]], false) != nil {
		defer c.hold(&ir.VarRef{Var: vi.v})()
	}
	var val ir.Expr
	if vi.v.Type.Kind() == ir.KFunction && len(c.blockScopes) > 0 && c.varScopes[vi.v] != c.blockScopes[len(c.blockScopes)-1] {
		val = c.ownedExpr(s.Value, c.compoundWant(vi.v.Type, op))
	} else {
		val = c.expr(s.Value, c.compoundWant(vi.v.Type, op))
	}
	if op == "=" && vi.v.Type == ir.OptionalOf(c.errorType) {
		val = c.openVoidResult(val)
	}
	c.assignable(val, c.compoundWant(vi.v.Type, op), s.Value.ExprPos())
	t := vi.v.Type
	val = c.compoundValue(t, op, val, s.Value.ExprPos())
	receipts := c.st.timedReceipts(val)
	if op != "=" && t != ir.Invalid {
		if c.method(t, operatorProtocol[op[:len(op)-1]], false) == nil && !builtinOperator(t, op) {
			c.errf(s.Pos, "%s does not apply to %s%s", op, t, handleHint(t))
		}
	}
	if op == "=" {
		val = c.keepReturnedView(vi.v, val, s.Value.ExprPos())
		view, _ := c.viewOf(val)
		// Option<&T> no se representa como un préstamo del Option<T> entero.
		optionalRead := ir.OptionalReadLoan(val)
		if !vi.v.LockValue && vi.v.Global == nil && !vi.v.IsView && view != nil && !view.Mutable && !vi.v.Param && !optionalRead {
			vi.v.InitiallyOwned, vi.v.MixedView = true, true
		}
		if vi.v.Global != nil && view != nil {
			if !ir.IsCloneable(t) {
				c.errf(s.Value.ExprPos(), "module variable needs an owned value; cannot copy %s", t)
			} else {
				val = c.needClone(val, s.Value.ExprPos(), "module variable needs an owned value")
			}
		} else if vi.v.InitiallyOwned {
			if c.bindView(vi.v, val, s.Value.ExprPos()) {
				val = &ir.ViewValue{X: val, Mixed: view.Mixed}
			} else {
				c.st.releaseView(vi.v)
				val = c.consume(val, assignmentTo(id.Name), s.Value.ExprPos())
			}
		} else if vi.v.IsView || init == unassigned && optionalRead {
			if !c.bindView(vi.v, val, s.Value.ExprPos()) {
				_, cloned := val.(*ir.Clone)
				call, _ := val.(*ir.Call)
				if cloned || call != nil && call.Func.Name == "[clone]" {
					vi.v.MixedView = true
				}
				var loans []loan
				if v, path := place(val); v != nil {
					loans = []loan{{v: v, path: path, mode: ""}}
				}
				c.st.viewLoans[vi.v] = loans
			}
		} else if t.Kind() == ir.KFunction {
			val = c.consume(val, transferPurpose{kind: moveLocalArrow}, s.Value.ExprPos())
			c.bindClosure(vi.v, val, s.Pos)
		} else if ir.LazyCursorElem(t) != nil || t == ir.TextRunes {
			val = c.consumeCursor(val, assignmentTo(id.Name), s.Value.ExprPos())
			c.bindOwner(vi.v, val, s.Pos, false)
		} else {
			val = c.consume(val, assignmentTo(id.Name), s.Value.ExprPos())
			if len(c.st.ownerLoans[vi.v]) != 0 || len(c.memoryDeps(val)) != 0 {
				c.bindOwner(vi.v, val, s.Pos, false)
			}
		}
	}
	if op == "=" {
		c.recordLocalCleanup(vi.v, s.Pos, false)
		delete(c.st.moved, vi.v)
		for _, move := range c.st.holes[vi.v] {
			c.checkCleanupReplacement(move, "")
		}
		delete(c.st.holes, vi.v)
		c.markInitialized(vi.v)
		c.invalidate(vi.v)
		c.bindOptionField(vi.v, val, s.Pos)
		c.recordOptionalWrite(vi.v, val)
		c.bindContainer(vi.v, val)
		delete(c.st.holes, vi.v)
		c.st.bindTaskReceipts(&ir.VarRef{Var: vi.v}, val)
		c.st.bindTimedWait(receipts, []*ir.Var{vi.v})
		c.st.bindTimedTest(vi.v, val)
	} else if t == ir.Bool {
		c.invalidate(vi.v)
	}
	vi.v.Reassigned = true
	return &ir.Assign{Var: vi.v, Op: op, Value: val, Protocol: c.compoundProtocol(t, op, val, s.Pos)}
}

// assignPlace escribe en un elemento o en lo que una llamada presta con &.
func (c *checker) assignPlace(s *syntax.AssignStmt, x, base, v ir.Expr) ir.Stmt {
	defer c.hold(base)()
	if v == nil {
		v = c.expr(s.Value, c.compoundWant(x.Type(), assignOps[s.Op]))
	}
	c.assignable(v, c.compoundWant(x.Type(), assignOps[s.Op]), s.Value.ExprPos())
	op := assignOps[s.Op]
	if op != "=" && x.Type() != ir.Invalid && c.method(x.Type(), operatorProtocol[op[:len(op)-1]], false) == nil && !builtinOperator(x.Type(), op) {
		c.errf(s.Pos, "%s does not apply to %s%s", op, x.Type(), handleHint(x.Type()))
	}
	v = c.compoundValue(x.Type(), op, v, s.Value.ExprPos())
	c.usePlace(base, s.Pos)
	return &ir.IndexAssign{Target: x, Op: op, Value: v, Protocol: c.compoundProtocol(x.Type(), op, v, s.Pos)}
}

func (c *checker) ifStmt(s *syntax.IfStmt) ir.Stmt {
	if s.Type != nil && s.Then.Effect {
		c.resolveType(s.Type)
		copy := *s
		copy.Type = nil
		s = &copy
	} else if s.Type != nil {
		if c.blockReturn != nil && c.blockReturn.want != ir.Void {
			t := c.resolveType(s.Type)
			ctx := c.blockReturn
			if ctx.want == ir.Invalid {
				ctx.want = t
			} else {
				c.assignable(&ir.Const{T: t}, ctx.want, s.Pos)
			}
			copy := *s
			copy.Type = nil
			out := c.ifStmt(&copy)
			if !c.st.dead && !nullableValue(t) {
				c.errf(s.Pos, "missing return: typed if has a branch or else without a value; use %s?", t)
			}
			return out
		}
		return &ir.ExprStmt{X: c.ifExpr(&syntax.IfExpr{Pos: s.Pos, If: s}, ir.Invalid)}
	}
	if s.Label != "" {
		return &ir.ExprStmt{X: c.ifValue(&syntax.IfExpr{Pos: s.Pos, If: s}, ir.Invalid, false)}
	}
	if s.Rescue != nil {
		return c.selectionBlock(s)
	}

	out := &ir.If{Cond: c.cond(s.Cond)}
	before := c.st.copy()
	c.facts(s.Cond, true)
	truth, known := c.constantTruth(out.Cond)
	restore := c.unreachableBreaks(known && !truth)
	out.Then = c.block(s.Then)
	restore()
	afterThen := c.st
	c.st = before
	c.facts(s.Cond, false)
	restore = c.unreachableBreaks(known && truth)
	defer restore()
	switch e := s.Else.(type) {
	case *syntax.Block:
		if e.Label != "" {
			parent := c.blockReturn
			result := c.blockValue(&syntax.BlockExpr{Pos: e.Pos, Body: e}, ir.Invalid, false)
			out.Else = &ir.Block{Stmts: []ir.Stmt{c.flowValueStmt(result, parent, e.Pos)}}
		} else {
			out.Else = c.block(e)
		}
	case *syntax.IfStmt:
		parent := c.blockReturn
		region := c.manualRegion(e)
		other := c.ifStmt(e)
		if e.Label != "" {
			if expr, ok := other.(*ir.ExprStmt); ok {
				other = c.flowValueStmt(expr.X, parent, e.Pos)
			}
		}
		if region != nil && other != nil {
			out.Else = &ir.Block{Stmts: []ir.Stmt{other}, Manual: map[ir.Stmt]*ir.ManualRegion{other: region}}
		} else if chain, ok := other.(*ir.If); ok {
			out.Else = chain
		} else {
			out.Else = &ir.Block{Stmts: []ir.Stmt{other}}
		}
	}
	c.st = merge(afterThen, c.st)
	return out
}

func (c *checker) forStmt(s *syntax.ForStmt) ir.Stmt { return c.forLoop(s, nil) }

func (c *checker) forLoop(s *syntax.ForStmt, result *blockReturn) ir.Stmt {
	if s.Type != nil && s.Body.Effect {
		c.resolveType(s.Type)
		copy := *s
		copy.Type = nil
		s = &copy
	} else if s.Type != nil {
		if c.blockReturn != nil && c.blockReturn.want != ir.Void {
			t := c.resolveType(s.Type)
			ctx := c.blockReturn
			if ctx.want == ir.Invalid {
				ctx.want = t
			} else {
				c.assignable(&ir.Const{T: t}, ctx.want, s.Pos)
			}
			copy := *s
			copy.Type = nil
			out := c.forStmt(&copy)
			if !c.st.dead && !nullableValue(t) {
				c.errf(s.Pos, "missing return: typed for can finish or break without a value; use %s?", t)
			}
			return out
		}
		return &ir.ExprStmt{X: c.forExpr(&syntax.ForExpr{Pos: s.Pos, For: s}, ir.Invalid)}
	}
	if hint := c.switchHint(&syntax.SwitchExpr{Label: s.Label, Branches: []*syntax.SwitchBranch{{Body: s.Body}}}); s.Label != "" && hint != ir.Invalid && hint != ir.Void && result == nil {
		return &ir.ExprStmt{X: c.forValue(&syntax.ForExpr{Pos: s.Pos, For: s}, ir.Invalid, false)}
	}
	var named *blockReturn
	if s.Label != "" && result == nil {
		named = c.returnContext(s.Label, ir.Void, !s.Body.Effect, false, s.Pos)
		named.depth--
		defer func() { c.closeReturn(named) }()
	}
	lc := &loopCtx{label: s.Label, depth: len(c.loops) + 1, lexicalDepth: len(c.blockScopes), result: result, scope: c.scope}
	out := &ir.Loop{Label: s.Label}
	if named != nil {
		named.label = s.Label
	}
	lc.out = out
	c.invalidateLoop(s.Body)
	c.invalidateLoopExpr(s.Cond)
	entry := c.st.copy()
	c.push()
	switch s.Kind {
	case syntax.ForInfinite:
		out.Kind = ir.LoopInfinite
	case syntax.ForCond:
		out.Kind = ir.LoopWhile
		out.Cond = c.cond(s.Cond)
	case syntax.ForIn:
		c.loops = append(c.loops, lc)
		t := ir.Invalid
		if rng, ok := unparen(s.Iter).(*syntax.RangeExpr); ok {
			out.Kind = ir.LoopRange
			var lo, hi ir.Expr
			if rng.Hi == nil {
				lo = c.expr(rng.Lo, ir.Invalid)
				hi = lo
			} else {
				lo, hi = c.operands(rng.Lo, rng.Hi, ir.Invalid)
			}
			t = lo.Type()
			if _, ok := lo.Type().(*ir.Optional); ok {
				c.emptyError(lo, rng.Lo.ExprPos())
				t = ir.Invalid
			}
			if _, ok := hi.Type().(*ir.Optional); ok {
				c.emptyError(hi, rng.Pos)
				t = ir.Invalid
			}
			if t != ir.Invalid && hi.Type() != ir.Invalid {
				if t != hi.Type() {
					c.errf(rng.Pos, "range mixes %s and %s", t, hi.Type())
				} else if !ir.IsInt(t) {
					c.errf(rng.Pos, "range bounds must be integers, got %s", t)
				} else if rng.Hi != nil {
					c.warnEmptyRange(lo, hi, rng.Pos)
				}
			}
			out.Lo, out.Hi, out.Incl = lo, hi, rng.Incl
			if rng.Hi == nil {
				out.Hi = nil
			}
		} else {
			out.Kind = ir.LoopArray
			if id, ok := unparen(s.Iter).(*syntax.Ident); ok && c.enums[id.Name] != nil {
				out.Iter = &ir.EnumValues{Enum: c.enums[id.Name]}
			} else {
				out.Iter = c.expr(s.Iter, ir.Invalid)
			}
			if out.Iter.Type() == ir.UTF {
				out.Iter = &ir.StringCall{X: out.Iter, Name: "runes", T: ir.TextRunes, Pos: ir.SourcePos{Line: s.Pos.Line, Col: s.Pos.Col}}
			}
			a, ok := out.Iter.Type().(*ir.Array)
			if ok {
				t = a.Elem
			} else if elem := ir.CollectionElement(out.Iter.Type()); elem != nil {
				t = elem
			} else if ir.IsText(out.Iter.Type()) {
				t = ir.TextUnit(out.Iter.Type())
			} else if out.Iter.Type() != ir.Invalid {
				if factory := c.method(out.Iter.Type(), "[iterator]", false); factory != nil {
					out.Iter = c.protocolCall(factory, out.Iter, nil, s.Pos)
				}
				t = c.iterElement(out.Iter.Type(), false)
				if t == nil {
					if !c.invalidIteratorNext(out.Iter.Type(), s.Iter.ExprPos()) {
						c.errf(s.Iter.ExprPos(), "for … in needs an array, Iterator<T>, or [iterator], got %s", out.Iter.Type())
					}
					t = ir.Invalid
				} else {
					out.Kind = ir.LoopIterator
					lc.cursorLoans = c.cursorDeps(out.Iter)
					for _, dep := range lc.cursorLoans {
						if dep.v == nil && directCursorCall(out.Iter) {
							continue
						}
						c.cursorSourceVisible(dep, c.scope, s.Pos)
					}
					if view, _ := c.viewOf(out.Iter); view != nil && out.Iter.Type().Kind() == ir.KIterator {
						if !out.Iter.Type().(*ir.Iterator).Iterable {
							out.Iter = c.needClone(out.Iter, s.Pos, "iteration needs an owned cursor to advance")
						}
					} else {
						out.Iter = c.consumeCursor(out.Iter, transferPurpose{kind: moveFor}, s.Pos)
					}
					out.Next = c.method(out.Iter.Type(), "next", false)
					c.checkIteration(out.Iter.Type(), false, s.Pos, "")
				}
			}
			if out.Kind == ir.LoopArray {
				lc.borrowed, lc.borrowedPath = place(out.Iter)
				_, lc.cursorLoans = c.viewOf(out.Iter)
			}
		}
		c.loopBindings(s, out, lc, t)
		c.loops = c.loops[:len(c.loops)-1]
	}
	if s.Kind == syntax.ForIn {
		entry = c.st.copy()
	}
	c.loops = append(c.loops, lc)
	noIteration := entry
	if s.Kind == syntax.ForCond {
		// La primera prueba también se evalúa si el cuerpo nunca se ejecuta.
		noIteration = c.st.copy()
		c.facts(s.Cond, true)
	}
	after, outer := c.liveViewAfter, c.liveViewLoop
	c.liveViewLoop = loopLiveViews(s, after, outer)
	c.liveViewAfter = c.liveViewLoop.repeat
	out.Body = c.block(s.Body)
	c.liveViewAfter, c.liveViewLoop = after, outer
	c.loops = c.loops[:len(c.loops)-1]
	c.pop()

	// Vuelta siguiente: lo movido adentro de algo declarado afuera ya no está.
	paths := append(lc.conts, c.st)
	c.checkTimedIterations(lc, entry, paths, s.Pos)
	back := merge(paths...)
	if !back.dead {
		for key, use := range back.scheduled {
			if use.takesValue() && !entry.scheduled[key].takesValue() {
				c.errf(use.pos, "%s would be registered twice in defer; register dispose() outside the for loop", key.place.v.Name)
			}
		}
		for v, init := range entry.initialization {
			if init&unassigned != 0 && back.initialization[v]&assigned != 0 {
				if binding := c.lookup(v.Name); binding != nil && binding.v == v && binding.fixed {
					c.errf(s.Pos, "%s is fixed (!); assign a value before the for loop or remove !", v.Name)
				}
			}
		}
		for v, hs := range back.holes {
			if c.depth[v] >= lc.depth {
				continue
			}
			for path, m := range hs {
				if _, was := entry.holes[v][path]; !was {
					if m.to.argument {
						c.reusedArgument(m, v.Name+"."+path, s.Pos)
						delete(back.holes[v], path)
						continue
					}
					c.errf(m.pos, "%s.%s is moved inside the for loop and has no value on the next iteration. Use clone", v.Name, path)
				}
			}
		}
		for v, m := range back.moved {
			if _, was := entry.moved[v]; !was && c.depth[v] < lc.depth {
				if m.to.argument {
					c.reusedArgument(m, v.Name, s.Pos)
					delete(back.moved, v)
					continue
				}
				c.errf(m.pos, "%s is moved inside the for loop and has no value on the next iteration. Use clone %s", v.Name, v.Name)
			}
		}
	}
	if s.Kind == syntax.ForInfinite {
		c.st = merge(lc.breaks...)
	} else {
		c.st = merge(append([]*flowState{noIteration, back}, lc.breaks...)...)
	}
	if named != nil {
		c.st = merge(append(named.exits, c.st)...)
	}
	return out
}

func (c *checker) loopBindings(s *syntax.ForStmt, out *ir.Loop, lc *loopCtx, t ir.Type) {
	declare := func(n syntax.Token, typ ir.Type) *ir.Var {
		v := c.declare(n.Text, n.Pos, typ, true)
		c.varIterations[v] = lc
		return v
	}
	if len(s.Value.Elems) == 0 {
		out.Var = declare(s.Value.Name, t)
	} else {
		out.Var = &ir.Var{Name: c.freshName("tuple"), Type: t}
	}
	out.Var.Borrowed = out.Kind == ir.LoopArray
	if v, ok := out.Iter.(*ir.VarRef); ok && v.Var.Variadic && v.Var.VariadicMode != "*" && (!ir.IsCopy(t) || t.Kind() == ir.KStruct) {
		out.Var.ViewElement = true
		if v.Var.VariadicMode == "&" {
			out.Var.Param = true
			out.Var.Mode = "&"
			out.Var.Borrowed = false
		}
	}
	if len(s.Value.Elems) != 0 {
		// El arreglo conserva el elemento. El iterador entrega una tupla propia.
		ok := c.projectTuple(s.Value.Elems, &ir.VarRef{Var: out.Var}, s.Pos, true, func(n syntax.Token, field ir.Expr) {
			if n.Text == "_" {
				if out.Kind == ir.LoopIterator {
					c.recordCleanup(field.Type(), n.Pos)
				}
				return
			}
			v := declare(n, field.Type())
			v.Borrowed = out.Kind == ir.LoopArray
			out.Parts = append(out.Parts, &ir.Let{Var: v, Value: field})
		})
		if !ok {
			// Evita errores de nombre en el cuerpo si la tupla no encaja.
			bindPattern(s.Value, t, func(n syntax.Token, typ ir.Type) {
				if c.lookup(n.Text) == nil {
					declare(n, typ)
				}
			})
		}
	}
	if s.Key.Text != "" {
		out.Key = declare(s.Key, ir.Usize)
	}
}

func (c *checker) findLabel(l string) bool {
	if l != "" && c.fn != nil && c.fn.Label == l {
		return true
	}
	for _, lc := range c.loops {
		if lc.label == l {
			return true
		}
	}
	return false
}

// printStmt: stdo.line(x) · stdo.write(x) · stde.line(x) · stde.write(x).
// Devuelve nil si call no es de stdo/stde.
func (c *checker) printStmt(call *syntax.Call) ir.Stmt {
	sel, ok := call.Fun.(*syntax.Selector)
	if !ok {
		return nil
	}
	name := c.languageName(sel.X)
	if sel.Associated || name != "stdo" && name != "stde" {
		return nil
	}
	p := &ir.Print{Stderr: name == "stde"}
	switch sel.Name {
	case "line":
		p.Newline = true
	case "write":
	default:
		c.errf(sel.Pos, "%s has line and write, not %s", name, sel.Name)
		return &ir.ExprStmt{X: bad}
	}
	switch {
	case len(call.Args) > 1:
		c.errf(call.Args[1].ExprPos(), "%s.%s takes one value; join values with interpolation: \"{a} {b}\"", name, sel.Name)
	case len(call.Args) == 0 && !p.Newline:
		c.errf(call.Pos, "%s.write needs a value", name)
	case len(call.Args) == 1:
		p.Arg = c.expr(call.Args[0], ir.Invalid)
		p.Arg = c.stringValue(p.Arg, call.Args[0].ExprPos(), "print")
	}
	return p
}

func (c *checker) multi(s *syntax.MultiStmt) ir.Stmt {
	opened := c.openGet
	c.openGet = unparen(s.Value)
	val := c.expr(s.Value, ir.Invalid)
	c.openGet = opened
	if get := openedGet(val); get != nil {
		return c.openedMulti(s, get)
	}
	if t, ok := val.Type().(*ir.Result); ok {
		return c.resultDestructure(s, val, t)
	}
	if len(s.Patterns) > 0 {
		return c.tupleDestructure(s.Patterns, val, s.Define, s.Pos)
	}
	return c.multiValue(s, val)
}
func (c *checker) multiValue(s *syntax.MultiStmt, val ir.Expr) ir.Stmt {
	if s.Group {
		return c.groupDestructure(s, val)
	}
	if val.Type().Kind() == ir.KGroup {
		c.errf(s.Pos, "destructure the argument group with { names } := …")
		return nil
	}
	tup, ok := val.Type().(*ir.Tuple)
	if !ok {
		if val.Type() != ir.Invalid {
			c.errf(s.Pos, "destructuring needs multiple return values")
		}
		return nil
	}
	if len(tup.Elems) != len(s.Names) {
		c.errf(s.Pos, "return has %d values, but there are %d names", len(tup.Elems), len(s.Names))
		return nil
	}
	out := &ir.Destructure{Value: c.takeTupleParts(val, s.Names, s.Pos), Declare: s.Define}
	seen := map[string]bool{}
	for i, n := range s.Names {
		if n.Text != "_" && seen[n.Text] {
			c.errf(n.Pos, "%s appears twice; use distinct names", n.Text)
		}
		seen[n.Text] = true
		if s.Define {
			out.Vars = append(out.Vars, c.declare(n.Text, n.Pos, tup.Elems[i], false))
			continue
		}
		if n.Text == "_" {
			c.recordCleanup(tup.Elems[i], n.Pos)
			out.Vars = append(out.Vars, &ir.Var{Name: "_", Type: tup.Elems[i]})
			continue
		}
		vi := c.lookup(n.Text)
		if vi == nil {
			c.errf(n.Pos, "%s does not exist; declare it with :=", n.Text)
			out.Vars = append(out.Vars, &ir.Var{Name: n.Text, Type: ir.Invalid})
			continue
		}
		if vi.v.Param && !c.replaceParam(vi.v) {
			c.errf(n.Pos, "%s is a borrowed parameter and cannot be reassigned", n.Text)
		} else if vi.fixed && !vi.v.Param && c.st.initialization[vi.v] != unassigned {
			c.errf(n.Pos, "%s is fixed (!) and cannot be reassigned", n.Text)
		} else if c.borrowed(vi.v) {
			c.errf(n.Pos, "%s has an active borrow; modify it after the borrow ends", n.Text)
		}
		c.globalAccess(vi, n.Pos)
		c.checkLoans(vi.v, "", "&", n.Pos)
		c.assignable(&ir.Const{T: tup.Elems[i]}, vi.v.Type, n.Pos)
		c.recordLocalCleanup(vi.v, n.Pos, false)
		delete(c.st.moved, vi.v)
		delete(c.st.holes, vi.v)
		c.markInitialized(vi.v)
		c.invalidate(vi.v)
		vi.v.Reassigned = true
		out.Vars = append(out.Vars, vi.v)
	}
	if verifiedPair(val) && len(out.Vars) == 2 && out.Vars[0].Type == tup.Elems[0] && out.Vars[1].Type == tup.Elems[1] {
		c.linkPair(out.Vars[0], out.Vars[1])
	}
	return out
}

// A Rust tuple pattern copies or moves each bound field independently.
func (c *checker) takeTupleParts(value ir.Expr, names []syntax.Token, pos syntax.Pos) ir.Expr {
	v, _ := place(value)
	view, _ := c.viewOf(value)
	if view != nil || indexed(value) || v != nil && (v.Param && v.Mode != "*" || v.Borrowed) {
		for i, typ := range value.Type().(*ir.Tuple).Elems {
			if names[i].Text != "_" && !ir.CopiesAutomatically(typ) {
				if view != nil && !indexed(value) {
					c.errf(pos, "cannot destructure %s from a borrow; use clone to copy it", value.Type())
					return value
				}
				return c.consume(value, transferPurpose{kind: moveDestructure}, pos)
			}
		}
		return value
	}
	if v == nil {
		return c.consume(value, transferPurpose{kind: moveDestructure}, pos)
	}
	elems := value.Type().(*ir.Tuple).Elems
	allMoved := true
	for i, typ := range elems {
		allMoved = allMoved && names[i].Text != "_" && !ir.CopiesAutomatically(typ)
	}
	if allMoved {
		return c.consume(value, transferPurpose{kind: moveDestructure}, pos)
	}
	for i, typ := range elems {
		if names[i].Text == "_" || ir.CopiesAutomatically(typ) {
			continue
		}
		field := &ir.Field{Name: strconv.Itoa(i), Type: typ}
		c.consume(&ir.FieldRef{X: value, Field: field}, transferPurpose{kind: moveDestructure}, pos)
	}
	return value
}

func (c *checker) tupleDestructure(patterns []*syntax.TuplePattern, value ir.Expr, define bool, pos syntax.Pos) ir.Stmt {
	out := &ir.Sequence{}
	if root(value) == nil || indexed(value) {
		temp := c.declare(c.freshName("tuple"), pos, value.Type(), false)
		out.Stmts = append(out.Stmts, &ir.Let{Var: temp, Value: c.consume(value, transferPurpose{kind: moveDestructure}, pos)})
		value = &ir.VarRef{Var: temp}
	}
	s := &syntax.MultiStmt{Pos: pos, Define: define}
	parts := &ir.TupleValue{}
	ok := c.projectTuple(patterns, value, pos, false, func(n syntax.Token, field ir.Expr) {
		s.Names = append(s.Names, n)
		parts.Elems = append(parts.Elems, field)
	})
	if ok && len(parts.Elems) != 0 {
		out.Stmts = append(out.Stmts, c.multiValue(s, parts))
	}
	return out
}

// Proyecta las hojas sin mover las tuplas intermedias.
func (c *checker) projectTuple(patterns []*syntax.TuplePattern, value ir.Expr, pos syntax.Pos, loop bool, bind func(syntax.Token, ir.Expr)) bool {
	tuple, ok := value.Type().(*ir.Tuple)
	if !ok {
		if value.Type() != ir.Invalid {
			if loop {
				c.errf(pos, "destructuring the for element needs a tuple, got %s", value.Type())
			} else {
				c.errf(pos, "destructuring needs multiple return values")
			}
		}
		return false
	}
	if len(tuple.Elems) != len(patterns) {
		if loop {
			c.errf(pos, "for tuple has %d parts, but there are %d names", len(tuple.Elems), len(patterns))
		} else {
			c.errf(pos, "return has %d values, but there are %d names", len(tuple.Elems), len(patterns))
		}
		return false
	}
	for i, p := range patterns {
		field := &ir.FieldRef{X: value, Field: &ir.Field{Name: strconv.Itoa(i), Type: tuple.Elems[i]}}
		if len(p.Elems) > 0 {
			if !c.projectTuple(p.Elems, field, pos, loop, bind) {
				return false
			}
		} else if loop || p.Name.Text != "_" {
			bind(p.Name, field)
		}
	}
	return true
}

func tuplePatternNames(s *syntax.MultiStmt) []syntax.Token {
	out := append([]syntax.Token{}, s.Names...)
	var walk func([]*syntax.TuplePattern)
	walk = func(ps []*syntax.TuplePattern) {
		for _, p := range ps {
			if len(p.Elems) == 0 {
				out = append(out, p.Name)
			} else {
				walk(p.Elems)
			}
		}
	}
	walk(s.Patterns)
	return out
}
