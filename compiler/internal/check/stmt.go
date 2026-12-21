package check

import (
	"fmt"
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
	"strconv"
)

func (c *checker) block(b *syntax.Block) *ir.Block {
	return c.blockWithUnsafe(b, c.unsafeLevel)
}

func (c *checker) blockWithUnsafe(b *syntax.Block, level syntax.UnsafeLevel) *ir.Block {
	outerUnsafe := c.unsafeLevel
	c.unsafeLevel = level
	defer func() { c.unsafeLevel = outerUnsafe }()

	c.push()
	defer c.pop()
	out := &ir.Block{Label: c.freshName("scope")}
	c.blockScopes = append(c.blockScopes, out.Label)
	defer func() {
		for a := range c.st.arrowLoans {
			if a.Scope == out.Label {
				delete(c.st.arrowLoans, a)
			}
		}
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
	before := c.st.copy()
	failed := before.copy()
	failed.dead = false
	if b.Rescue != nil {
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
		prior := c.refPrelude
		c.refPrelude = nil
		st := c.stmt(s)
		out.Stmts = append(out.Stmts, c.refPrelude...)
		c.refPrelude = prior
		if st != nil {
			out.Stmts = append(out.Stmts, st)
		}
	}
	if b.Rescue != nil {
		c.unsafeLevel = outerUnsafe
		c.liveViewAfter = after
		normal := c.st
		c.failureFrames = c.failureFrames[:len(c.failureFrames)-1]
		c.st = failed
		bodyScope := c.scope
		c.scope = bodyScope.parent
		c.push()
		e := c.declare(b.Rescue.Name, b.Rescue.Pos, c.errorType, true)
		out.Rescue = &ir.Rescue{Error: e, Body: c.block(b.Rescue.Body)}
		c.pop()
		c.scope = bodyScope
		c.st = merge(normal, c.st)
	}
	out.Diverges = c.st.dead
	return out
}

var assignOps = map[syntax.Kind]string{
	syntax.ASSIGN: "=", syntax.ADD_ASSIGN: "+=", syntax.SUB_ASSIGN: "-=",
	syntax.MUL_ASSIGN: "*=", syntax.QUO_ASSIGN: "/=", syntax.REM_ASSIGN: "%=", syntax.AND_ASSIGN: "&=", syntax.OR_ASSIGN: "|=", syntax.XOR_ASSIGN: "^=", syntax.SHL_ASSIGN: "<<=", syntax.SHR_ASSIGN: ">>=",
}

func (c *checker) stmt(s syntax.Stmt) ir.Stmt {
	switch s := s.(type) {
	case *syntax.YieldStmt:
		if c.yieldElem == nil || c.deferDepth > 0 {
			c.errf(s.Pos, "yield solo se usa en un cuerpo Yield<T>, fuera de defer")
			return nil
		}
		x := c.ownedExpr(s.Value, c.yieldElem)
		c.assignable(x, c.yieldElem, s.Pos)
		return &ir.YieldStmt{Value: c.consume(x, "yield", s.Pos)}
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
				c.errf(s.Pos, "falta return: el match tipado tiene un caso sin valor; usa %s?", t)
			}
			return out
		}
		return c.switchExpr(s, ir.Void, s.Type != nil).(*ir.Switch)
	case *syntax.DeclStmt:
		previousRef := c.refDeclaration
		c.refDeclaration = nil
		if call, ok := unparen(s.Value).(*syntax.Call); ok && c.isRefCall(call) {
			c.refDeclaration = call
		}
		defer func() { c.refDeclaration = previousRef }()
		want := ir.Invalid
		if s.Type != nil {
			want = c.resolveType(s.Type)
		}
		if s.Value == nil {
			c.errf(s.Pos, "una variable se declara con su valor; agrega = … a la declaración de %s", s.Name)
			c.declare(s.Name, s.Pos, want, s.Fixed)
			return nil
		}
		var val ir.Expr
		if c.escaping[s.Name] {
			val = c.ownedExpr(s.Value, want)
		} else {
			val = c.expr(s.Value, want)
		}
		if s.Type == nil && !s.Fixed && s.Name != "_" && val.Type() != ir.Invalid {
			if id, ok := unparen(s.Value).(*syntax.Ident); ok && id.Name != s.Name {
				if src := c.lookup(id.Name); src != nil && (!src.v.Param || src.v.Mode == "*") && src.v.Type.Kind() != ir.KEnum && !(ir.IsPrimitive(src.v.Type) && !ir.IsText(src.v.Type)) {
					c.warnf(s.Pos, "%s solo renombra %s; usa %s directamente", s.Name, id.Name, id.Name)
				}
			}
		}
		if t, ok := val.Type().(*ir.Result); ok && t.Elem == ir.Void && want != t {
			switch val.(type) {
			case *ir.Lock, *ir.TaskJoin:
				val = &ir.ResultOpen{X: val, T: ir.OptionalOf(c.errorType)}
			}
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
			c.assignable(val, want, s.Value.ExprPos())
		}
		if val.Type() == ir.Void {
			c.errf(s.Value.ExprPos(), "eso no devuelve nada; no hay valor que guardar en %s", s.Name)
			t = ir.Invalid
		}

		partners := c.pairPartners(val)
		if _, ok := t.(*ir.Function); ok {
			if _, ok := val.(*ir.Arrow); !ok {
				val = c.consume(val, "local arrow", s.Value.ExprPos())
			}
		} else if ir.LazyCursorElem(t) != nil || t == ir.TextRunes {
			val = c.consumeCursor(val, s.Name, s.Value.ExprPos())
		} else if view, _ := c.viewOf(val); view == nil {
			val = c.consume(val, s.Name, s.Value.ExprPos())
		}
		v := c.declare(s.Name, s.Pos, t, s.Fixed)
		if s.Fixed && s.Name != "_" && ir.IsInt(t) {
			c.lookup(s.Name).fixedInteger = c.integerConstant(val, s.Pos)
		}
		c.recordOptionalWrite(v, val)
		for _, other := range partners {
			c.linkPair(v, other)
		}
		val = c.keepReturnedView(v, val, s.Value.ExprPos())
		c.bindView(v, val, s.Value.ExprPos())
		c.bindCursor(v, val, s.Pos, true)
		c.bindClosure(v, val, s.Pos)
		c.bindTaskReceipts(&ir.VarRef{Var: v}, val)
		return &ir.Let{Var: v, Value: val}

	case *syntax.MultiStmt:
		return c.multi(s)
	case *syntax.AssignStmt:
		return c.assign(s)

	case *syntax.ExprStmt:
		if e, ok := unparen(s.X).(*syntax.UnsafeExpr); ok {
			return &ir.ExprStmt{X: c.unsafeBlock(e, ir.Void, false)}
		}
		if lock, ok := unparen(s.X).(*syntax.LockExpr); ok {
			return &ir.ExprStmt{X: c.lockExpr(lock, ir.Void, false)}
		}
		if task, ok := s.X.(*syntax.TaskExpr); ok {
			return &ir.ExprStmt{X: c.task(task, ir.Invalid)}
		}
		if _, ok := s.X.(*syntax.RaiseExpr); ok {
			return &ir.ExprStmt{X: c.expr(s.X, ir.Invalid)}
		}
		if e, ok := s.X.(*syntax.CheckedExpr); ok {
			if e.Call == nil {
				return c.checkedStatement(e)
			}
			return &ir.ExprStmt{X: c.checkedValue(e, ir.Invalid, false)}
		}
		if sw, ok := unparen(s.X).(*syntax.SwitchExpr); ok {
			return c.switchExpr(sw, ir.Void, false).(*ir.Switch)
		}
		if call, ok := s.X.(*syntax.Call); ok {
			if p := c.printStmt(call); p != nil {
				return p
			}
			x := c.expr(call, ir.Invalid)
			c.recordCleanup(x.Type(), s.Pos)
			return &ir.ExprStmt{X: x}
		}
		c.expr(s.X, ir.Invalid)
		c.errf(s.Pos, "esta expresión no hace nada: guárdala (x := …) o quítala")
		return nil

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
				c.errf(s.Pos, "defer no puede devolver: corre al salir")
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
						c.errf(s.Pos, "defer no puede devolver: corre al salir")
						return nil
					}
					if !c.deferAllows(ctx) {
						c.errf(s.Pos, "defer no puede devolver: corre al salir")
					}
					prior := c.blockReturn
					c.blockReturn = ctx
					r := c.blockExit(s)
					c.blockReturn = prior
					return r
				}
			}
			if s.Label != "" {
				c.errf(s.Pos, "no hay un scope con #%s alrededor", s.Label)
				return nil
			}
		}
		if c.deferDepth > 0 {
			c.errf(s.Pos, "defer no puede devolver: corre al salir")
		}
		for ctx := c.blockReturn; ctx != nil; ctx = ctx.outer {
			ctx.escaped = true
		}
		r := &ir.Return{}
		if c.arrow != nil && c.fn.Ret == ir.Invalid {
			if s.Value == nil {
				c.fn.Ret = ir.Void
			} else {
				r.Value = c.ownedExpr(s.Value, ir.Invalid)
				c.fn.Ret = r.Value.Type()
				r.Value = c.consume(r.Value, "return", s.Pos)
				c.checkCleanup(nil)
				c.st.dead = true
				return r
			}
		}
		switch {
		case s.Value == nil && c.fn.Ret != ir.Void && c.fn.Ret != ir.Invalid:
			c.errf(s.Pos, "%s() debe devolver %s", c.fn.Name, c.fn.Ret)
		case s.Value != nil && c.fn.Ret == ir.Void:
			c.errf(s.Value.ExprPos(), "%s() no devuelve nada; quita el valor o declara el tipo: %s(): T", c.fn.Name, c.fn.Name)
		case s.Value != nil:
			closeViewExpr := c.openViewExpr(s.Value, c.fn.Ret, c.arrow == nil)
			r.Value = c.returnResult(c.ownedExpr(s.Value, c.fn.Ret), c.fn.Ret, s.Pos)
			closeViewExpr()
			if ir.LazyCursorElem(r.Value.Type()) != nil {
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
						c.errf(s.Pos, "break no sale de un defer")
					}

					c.checkCleanup(ctx.scope)
					st := c.st.copy()
					st.dead = false
					ctx.exits = append(ctx.exits, st)
					c.st.dead = true
					if ctx.valueRequired {
						c.errf(s.Pos, "falta return: un match con resultado no admite break; devuelve un valor")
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
					c.errf(s.Pos, "break no sale de un defer")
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
				c.errf(s.Pos, "no hay un for con #%s alrededor", s.Label)
			} else {
				c.errf(s.Pos, "%s fuera de un for", word)
			}
			return nil
		}
		if c.deferDepth > 0 && lc.depth <= c.deferLoops[len(c.deferLoops)-1] {
			c.errf(s.Pos, "break y continue no salen de un defer")
		}
		c.checkCleanup(lc.scope)
		if s.Tok == syntax.BREAK {
			if lc.unreachable && lc.result != nil && lc.result.valueRequired {
				c.st.dead = true
				return nil
			}
			if result := lc.result; result != nil && result.valueRequired && !c.st.dead {
				msg := "break deja el for sin valor; usa return para entregarlo"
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
			c.finishValue(ctx, body, ir.Invalid, s.Pos, "el bloque puede terminar sin valor", true)
		}
		c.closeReturn(ctx)
		c.st = merge(append(ctx.exits, c.st)...)
		return &ir.ExprStmt{X: &ir.BlockExpr{T: ctx.want, Body: body, Label: ctx.label}}
	}
	panic(fmt.Sprintf("stmt desconocido %T", s))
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
	if op := assignOps[s.Op]; bitOperator(op) {
		c.errf(s.Pos, "el operador %s no está en v0; usa un método normal", op)
		return nil
	}
	if target, ok := unparen(s.Target).(*syntax.Index); ok {
		// La asignación simple evalúa el valor antes del lugar de destino.
		var v ir.Expr
		if s.Op == syntax.ASSIGN {
			v = c.expr(s.Value, c.typeHint(target))
			v = c.consume(v, "el elemento", s.Value.ExprPos())
		}
		checked := c.index(target)
		x, ok := checked.(*ir.Index)
		if !ok {
			if checked.Type() != ir.Invalid {
				c.errf(target.Pos, "todavía no: asignar a un índice de protocolo; usa un método")
			}
			if v == nil {
				c.expr(s.Value, ir.Invalid)
			}
			return nil
		}
		if ir.IsText(x.X.Type()) {
			c.errf(target.Pos, "el texto no se asigna por índice; usa push, pop o una copia de sus unidades")
			return nil
		}
		if x.X.Type() == ir.TextRunes {
			c.errf(target.Pos, "la vista de runas es de lectura; usa toRune() para modificar una copia")
			return nil
		}
		if s.Op == syntax.ASSIGN {
			c.recordCleanup(x.Type(), s.Pos)
		}
		c.mutable(x.X, target.Pos)
		defer c.hold(x.X)()
		if v == nil {
			v = c.expr(s.Value, c.compoundWant(x.Type(), assignOps[s.Op]))
		}
		c.assignable(v, c.compoundWant(x.Type(), assignOps[s.Op]), s.Value.ExprPos())
		op := assignOps[s.Op]
		if op != "=" && x.Type() != ir.Invalid && c.method(x.Type(), operatorProtocol[op[:len(op)-1]], false) == nil && !(ir.IsNumeric(x.Type()) || x.Type() == ir.String && op == "+=") {
			c.errf(s.Pos, "%s no aplica a %s", op, x.Type())
		}
		v = c.compoundValue(x.Type(), op, v, s.Value.ExprPos())
		c.usePlace(x.X, s.Pos)
		return &ir.IndexAssign{Target: x, Op: op, Value: v, Protocol: c.compoundProtocol(x.Type(), op, v, s.Pos)}
	}
	if sel, ok := unparen(s.Target).(*syntax.Selector); ok {
		return c.fieldAssign(s, sel)
	}
	id, ok := unparen(s.Target).(*syntax.Ident)
	if !ok {
		c.errf(s.Target.ExprPos(), "todavía no: asignar a algo que no sea una variable")
		return nil
	}
	vi := c.lookup(id.Name)
	if vi == nil && c.fn != nil && c.fn.Receiver != nil {
		if st, ok := c.fn.Owner.(*ir.Struct); ok && st.FieldByName(id.Name) != nil {
			return c.fieldAssign(s, &syntax.Selector{Pos: id.Pos, X: &syntax.Ident{Pos: id.Pos, Name: "this"}, Name: id.Name})
		}
	}
	if vi == nil {
		if c.funcs[id.Name] != nil {
			c.errf(id.Pos, "%s es una función; no se le asigna", id.Name)
		} else {
			c.errf(id.Pos, "%s no existe; para declararla usa %s := …", id.Name, id.Name)
		}
		c.expr(s.Value, ir.Invalid)
		return nil
	}
	init := c.st.initialization[vi.v]
	if vi.group != nil {
		return c.groupAssign(s, vi)
	}
	if _, ok := vi.v.Type.(*ir.Ref); ok && init != unassigned {
		c.use(vi, id.Pos)
		return c.sharedAssign(s, c.sharedAccess(&ir.VarRef{Var: vi.v}, id.Pos))
	}
	op := assignOps[s.Op]
	switch {
	case vi.v.Param && !(c.fn != nil && vi.v == c.fn.Receiver && vi.v.Mode == "&"):
		c.errf(id.Pos, "%s es un parámetro (préstamo); no se reasigna", id.Name)
	case vi.fixed && (op != "=" || init != unassigned):
		c.errf(id.Pos, "%s es fija (!); no se reasigna", id.Name)
	case c.borrowed(vi.v):
		c.errf(id.Pos, "%s tiene un préstamo activo; modifica después", id.Name)
	}
	if op != "=" {
		c.use(vi, id.Pos)
	}
	if op == "=" {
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
	c.assignable(val, c.compoundWant(vi.v.Type, op), s.Value.ExprPos())
	t := vi.v.Type
	val = c.compoundValue(t, op, val, s.Value.ExprPos())
	if op != "=" && t != ir.Invalid {
		if c.method(t, operatorProtocol[op[:len(op)-1]], false) == nil && !(ir.IsNumeric(t) || (t == ir.String && op == "+=")) {
			c.errf(s.Pos, "%s no aplica a %s", op, t)
		}
	}
	if op == "=" {
		val = c.keepReturnedView(vi.v, val, s.Value.ExprPos())
		view, _ := c.viewOf(val)
		if !vi.v.IsView && view != nil && !view.Mutable && !vi.v.Param {
			vi.v.InitiallyOwned, vi.v.MixedView = true, true
		}
		if vi.v.InitiallyOwned {
			if c.bindView(vi.v, val, s.Value.ExprPos()) {
				val = &ir.ViewValue{X: val, Mixed: view.Mixed}
			} else {
				delete(c.st.viewLoans, vi.v)
				val = c.consume(val, id.Name, s.Value.ExprPos())
			}
		} else if vi.v.IsView {
			if !c.bindView(vi.v, val, s.Value.ExprPos()) {
				var loans []loan
				if v, path := place(val); v != nil {
					loans = []loan{{v: v, path: path, mode: ""}}
				}
				c.st.viewLoans[vi.v] = loans
			}
		} else if t.Kind() == ir.KFunction {
			val = c.consume(val, "local arrow", s.Value.ExprPos())
			c.bindClosure(vi.v, val, s.Pos)
		} else if ir.LazyCursorElem(t) != nil || t == ir.TextRunes {
			val = c.consumeCursor(val, id.Name, s.Value.ExprPos())
			c.bindCursor(vi.v, val, s.Pos, false)
		} else {
			val = c.consume(val, id.Name, s.Value.ExprPos())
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
		c.recordOptionalWrite(vi.v, val)
		delete(c.st.holes, vi.v)
		c.bindTaskReceipts(&ir.VarRef{Var: vi.v}, val)
	}
	vi.v.Reassigned = true
	return &ir.Assign{Var: vi.v, Op: op, Value: val, Protocol: c.compoundProtocol(t, op, val, s.Pos)}
}

// An impossible branch cannot exit a surrounding loop. Nested loops are
// checked independently, even inside a branch known to be unreachable.
func (c *checker) unreachableBreaks(impossible bool) func() {
	var changed []*loopCtx
	if impossible {
		for _, lc := range c.loops {
			if !lc.unreachable {
				lc.unreachable = true
				changed = append(changed, lc)
			}
		}
	}
	return func() {
		for _, lc := range changed {
			lc.unreachable = false
		}
	}
}

func (c *checker) ifStmt(s *syntax.IfStmt) ir.Stmt {
	if s.Type != nil {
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
				c.errf(s.Pos, "falta return: el if tipado tiene una rama o else sin valor; usa %s?", t)
			}
			return out
		}
		return &ir.ExprStmt{X: c.ifExpr(&syntax.IfExpr{Pos: s.Pos, If: s}, ir.Invalid)}
	}
	if s.Rescue != nil {
		copy := *s
		copy.Rescue = nil
		then := *s.Then
		then.Rescue = s.Rescue
		copy.Then = &then
		switch e := s.Else.(type) {
		case *syntax.Block:
			other := *e
			other.Rescue = s.Rescue
			copy.Else = &other
		case *syntax.IfStmt:
			other := *e
			other.Rescue = s.Rescue
			copy.Else = &other
		}
		return c.ifStmt(&copy)
	}
	if s.Label != "" {
		return &ir.ExprStmt{X: c.ifValue(&syntax.IfExpr{Pos: s.Pos, If: s}, ir.Invalid, false)}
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
		other := c.ifStmt(e)
		if e.Label != "" {
			if expr, ok := other.(*ir.ExprStmt); ok {
				other = c.flowValueStmt(expr.X, parent, e.Pos)
			}
		}
		if chain, ok := other.(*ir.If); ok {
			out.Else = chain
		} else {
			out.Else = &ir.Block{Stmts: []ir.Stmt{other}}
		}
	}
	c.st = merge(afterThen, c.st)
	return out
}

// A tagged branch in a value chain returns its result to the waiting parent.
func (c *checker) flowValueStmt(x ir.Expr, parent *blockReturn, pos syntax.Pos) ir.Stmt {
	if parent == nil || !parent.implicit || parent.want == ir.Void || x.Type() == ir.Void {
		return &ir.ExprStmt{X: x}
	}
	if parent.want == ir.Invalid {
		parent.want = x.Type()
	} else if !parent.explicit {
		parent.want = joinValueType(parent.want, x.Type())
	}
	c.assignable(x, parent.want, pos)
	r := &ir.Return{Label: parent.label, Value: x}
	parent.returns = append(parent.returns, r)
	parent.exits = append(parent.exits, c.st.copy())
	parent.hasValue = true
	c.st.dead = true
	return r
}

func (c *checker) forStmt(s *syntax.ForStmt) ir.Stmt { return c.forLoop(s, nil) }

func (c *checker) forLoop(s *syntax.ForStmt, result *blockReturn) ir.Stmt {
	if s.Type != nil {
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
				c.errf(s.Pos, "falta return: el for tipado puede terminar o salir por break; usa %s?", t)
			}
			return out
		}
		return &ir.ExprStmt{X: c.forExpr(&syntax.ForExpr{Pos: s.Pos, For: s}, ir.Invalid)}
	}
	if hint := c.switchHint(&syntax.SwitchExpr{Label: s.Label, Branches: []*syntax.SwitchBranch{{Body: s.Body}}}); s.Label != "" && hint != ir.Invalid && hint != ir.Void && !(c.blockReturn != nil && c.blockReturn.name == s.Label && c.blockReturn.implicit) {
		return &ir.ExprStmt{X: c.forValue(&syntax.ForExpr{Pos: s.Pos, For: s}, ir.Invalid, false)}
	}
	var named *blockReturn
	if s.Label != "" && !(c.blockReturn != nil && c.blockReturn.name == s.Label && c.blockReturn.implicit) {
		named = c.returnContext(s.Label, ir.Void, true, false, s.Pos)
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
		if rng, ok := unparen(s.Iter).(*syntax.RangeExpr); ok {
			out.Kind = ir.LoopRange
			if s.Key != "" {
				c.errf(s.Pos, "for i, v in es para colecciones; en un rango usa for %s in …", s.Value)
			}
			var lo, hi ir.Expr
			if rng.Hi == nil {
				lo = c.expr(rng.Lo, ir.Invalid)
				hi = lo
			} else {
				lo, hi = c.operands(rng.Lo, rng.Hi, ir.Invalid)
			}
			t := lo.Type()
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
					c.errf(rng.Pos, "el rango mezcla %s y %s", t, hi.Type())
				} else if !ir.IsInt(t) {
					c.errf(rng.Pos, "un rango necesita enteros, no %s", t)
				}
			}
			out.Lo, out.Hi, out.Incl = lo, hi, rng.Incl
			if rng.Hi == nil {
				out.Hi = nil
			}
			out.Var = c.declare(s.Value, s.Pos, t, true)
			c.varIterations[out.Var] = lc
		} else {
			out.Kind = ir.LoopArray
			if id, ok := unparen(s.Iter).(*syntax.Ident); ok && c.enums[id.Name] != nil {
				out.Iter = &ir.EnumValues{Enum: c.enums[id.Name]}
			} else {
				out.Iter = c.readShared(c.expr(s.Iter, ir.Invalid), s.Iter.ExprPos())
			}
			if out.Iter.Type() == ir.UTF {
				out.Iter = &ir.StringCall{X: out.Iter, Name: "rune", T: ir.TextRunes, Pos: ir.SourcePos{Line: s.Pos.Line, Col: s.Pos.Col}}
			}
			a, ok := out.Iter.Type().(*ir.Array)
			t := ir.Invalid
			if ok {
				t = a.Elem
			} else if ir.IsText(out.Iter.Type()) {
				t = ir.TextUnit(out.Iter.Type())
			} else if out.Iter.Type() != ir.Invalid {
				if factory := c.method(out.Iter.Type(), "[iterator]", false); factory != nil {
					out.Iter = c.protocolCall(factory, out.Iter, nil, s.Pos)
				}
				t = c.iterElement(out.Iter.Type(), false)
				if t == nil {
					if !c.invalidIteratorNext(out.Iter.Type(), s.Iter.ExprPos()) {
						c.errf(s.Iter.ExprPos(), "for … in necesita un array, Iterator<T> o [iterator], llegó %s", out.Iter.Type())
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
							out.Iter = c.implicitCopy(out.Iter, s.Pos, "el recorrido necesita avanzar un cursor propio")
						}
					} else {
						out.Iter = c.consumeCursor(out.Iter, "el for", s.Pos)
					}
					out.Next = c.method(out.Iter.Type(), "next", false)
					c.iterationVisible(out.Iter.Type(), false, s.Pos)
				}
			}
			if out.Kind == ir.LoopArray {
				lc.borrowed, lc.borrowedPath = place(out.Iter)
				_, lc.cursorLoans = c.viewOf(out.Iter)
			}
			out.Var = c.declare(s.Value, s.Pos, t, true)
			c.varIterations[out.Var] = lc
			out.Var.Borrowed = out.Kind == ir.LoopArray
			if v, ok := out.Iter.(*ir.VarRef); ok && v.Var.Variadic && v.Var.VariadicMode != "*" && (!ir.IsCopy(out.Var.Type) || out.Var.Type.Kind() == ir.KStruct) {
				out.Var.ViewElement = true
				if v.Var.VariadicMode == "&" {
					out.Var.Param = true
					out.Var.Mode = "&"
					out.Var.Borrowed = false
				}
			}
			if s.Key != "" {
				out.Key = c.declare(s.Key, s.Pos, ir.Usize, true)
				c.varIterations[out.Key] = lc
			}
		}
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
	back := merge(append(lc.conts, c.st)...)
	if !back.dead {
		for key, use := range back.scheduled {
			if use.to != "" && entry.scheduled[key].to == "" {
				c.errf(use.pos, "%s quedaría dos veces en defer; registra dispose() fuera del for", key.place.v.Name)
			}
		}
		for v, init := range entry.initialization {
			if init&unassigned != 0 && back.initialization[v]&assigned != 0 {
				if binding := c.lookup(v.Name); binding != nil && binding.v == v && binding.fixed {
					c.errf(s.Pos, "%s es fija (!); asígnale valor antes del for o quita !", v.Name)
				}
			}
		}
		for v, hs := range back.holes {
			if c.depth[v] >= lc.depth {
				continue
			}
			for path, m := range hs {
				if _, was := entry.holes[v][path]; !was {
					if m.copy != nil {
						c.cloneTransfer(m, v.Name+"."+path, s.Pos)
						delete(back.holes[v], path)
						continue
					}
					c.errf(m.pos, "%s.%s se mueve dentro del for: en la siguiente vuelta ya no tiene valor. Usa clone", v.Name, path)
				}
			}
		}
		for v, m := range back.moved {
			if _, was := entry.moved[v]; !was && c.depth[v] < lc.depth {
				if m.copy != nil {
					c.cloneTransfer(m, v.Name, s.Pos)
					delete(back.moved, v)
					continue
				}
				c.errf(m.pos, "%s se mueve dentro del for: en la siguiente vuelta ya no tiene valor. Usa clone %s", v.Name, v.Name)
			}
		}
	}
	if s.Kind == syntax.ForInfinite {
		c.st = merge(lc.breaks...)
	} else {
		c.st = merge(append([]*state{noIteration, back}, lc.breaks...)...)
	}
	if named != nil {
		c.st = merge(append(named.exits, c.st)...)
	}
	return out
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
		c.errf(sel.Pos, "%s tiene line y write, no %s", name, sel.Name)
		return &ir.ExprStmt{X: bad}
	}
	switch {
	case len(call.Args) > 1:
		c.errf(call.Args[1].ExprPos(), "%s.%s recibe un solo valor; para juntar usa interpolación: \"{a} {b}\"", name, sel.Name)
	case len(call.Args) == 0 && !p.Newline:
		c.errf(call.Pos, "%s.write necesita un valor", name)
	case len(call.Args) == 1:
		p.Arg = c.expr(call.Args[0], ir.Invalid)
		if _, ok := p.Arg.Type().(*ir.Ref); ok {
			p.Arg = c.sharedAccess(p.Arg, call.Args[0].ExprPos())
		}
		if t := p.Arg.Type(); t != ir.Invalid && !c.printable(t, call.Args[0].ExprPos()) {
			c.printError(call.Args[0].ExprPos(), t, "imprimir")
		}
		p.Arg = c.stringValue(p.Arg)
	}
	return p
}

func (c *checker) multi(s *syntax.MultiStmt) ir.Stmt {
	val := c.expr(s.Value, ir.Invalid)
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
		c.errf(s.Pos, "desarma el space con { nombres } := …")
		return nil
	}
	tup, ok := val.Type().(*ir.Tuple)
	if !ok {
		if val.Type() != ir.Invalid {
			c.errf(s.Pos, "para desarmar necesitas un retorno múltiple")
		}
		return nil
	}
	if len(tup.Elems) != len(s.Names) {
		c.errf(s.Pos, "el retorno tiene %d valores, hay %d nombres", len(tup.Elems), len(s.Names))
		return nil
	}
	out := &ir.Destructure{Value: c.takeTupleParts(val, s.Names, s.Pos), Declare: s.Define}
	seen := map[string]bool{}
	for i, n := range s.Names {
		if n.Text != "_" && seen[n.Text] {
			c.errf(n.Pos, "%s aparece dos veces; usa nombres distintos", n.Text)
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
			c.errf(n.Pos, "%s no existe; para declararla usa :=", n.Text)
			out.Vars = append(out.Vars, &ir.Var{Name: n.Text, Type: ir.Invalid})
			continue
		}
		if vi.v.Param {
			c.errf(n.Pos, "%s es un parámetro (préstamo); no se reasigna", n.Text)
		} else if vi.fixed && c.st.initialization[vi.v] != unassigned {
			c.errf(n.Pos, "%s es fija (!); no se reasigna", n.Text)
		} else if c.borrowed(vi.v) {
			c.errf(n.Pos, "%s tiene un préstamo activo; modifica después", n.Text)
		}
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

// Los hechos de antes del loop no valen en vueltas posteriores si hay escrituras.
func (c *checker) invalidateLoop(b *syntax.Block) {
	if b == nil {
		return
	}
	for _, s := range b.Stmts {
		switch s := s.(type) {
		case *syntax.DeferStmt:
			c.invalidateLoop(s.Body)
		case *syntax.SwitchExpr:
			c.invalidateLoopExpr(s)
		case *syntax.DeclStmt:
			c.invalidateLoopExpr(s.Value)
		case *syntax.ExprStmt:
			c.invalidateLoopExpr(s.X)
		case *syntax.ReturnStmt:
			c.invalidateLoopExpr(s.Value)
		case *syntax.AssignStmt:
			c.invalidateLoopExpr(s.Target)
			c.invalidateLoopExpr(s.Value)
			if id, ok := s.Target.(*syntax.Ident); ok {
				if v := c.lookup(id.Name); v != nil {
					c.invalidate(v.v)
				}
			} else {
				c.invalidateFieldRoot(s.Target)
			}
		case *syntax.MultiStmt:
			c.invalidateLoopExpr(s.Value)
			if !s.Define {
				for _, n := range tuplePatternNames(s) {
					if v := c.lookup(n.Text); v != nil {
						c.invalidate(v.v)
					}
				}
			}
		case *syntax.IfStmt:
			c.invalidateLoopExpr(s.Cond)
			c.invalidateLoop(s.Then)
			switch e := s.Else.(type) {
			case *syntax.Block:
				c.invalidateLoop(e)
			case *syntax.IfStmt:
				c.invalidateLoop(&syntax.Block{Stmts: []syntax.Stmt{e}})
			}
		case *syntax.ForStmt:
			c.invalidateLoopExpr(s.Cond)
			c.invalidateLoopExpr(s.Iter)
			c.invalidateLoop(s.Body)
		case *syntax.Block:
			c.invalidateLoop(s)
		}
	}
	if b.Rescue != nil {
		c.invalidateLoop(b.Rescue.Body)
	}
}

// Prestar el opcional completo de forma exclusiva también puede cambiar su presencia.
func (c *checker) invalidateLoopExpr(e syntax.Expr) {
	if e == nil {
		return
	}
	switch e := unparen(e).(type) {
	case *syntax.CheckedExpr:
		c.invalidateLoop(e.Body)
	case *syntax.UnsafeExpr:
		c.invalidateLoop(e.Body)
	case *syntax.IfExpr:
		c.invalidateLoop(&syntax.Block{Stmts: []syntax.Stmt{e.If}})
	case *syntax.RaiseExpr:
		c.invalidateLoopExpr(e.X)
	case *syntax.GroupLit:
		for _, f := range e.Fields {
			c.invalidateLoopExpr(f.Value)
		}
	case *syntax.BlockExpr:
		c.invalidateLoop(e.Body)
	case *syntax.SwitchExpr:
		c.invalidateLoopExpr(e.Subject)
		for _, b := range e.Branches {
			c.invalidateLoopExpr(b.Value)
			if b.Body != nil {
				c.invalidateLoop(b.Body)
			}
		}
		if e.Rescue != nil {
			c.invalidateLoop(e.Rescue.Body)
		}
	case *syntax.Call:
		var fn *ir.Func
		switch f := e.Fun.(type) {
		case *syntax.Ident:
			fn = c.funcs[f.Name]
		case *syntax.Selector:
			if f.Associated {
				if id, ok := f.X.(*syntax.Ident); ok {
					fn = c.method(c.ownerType(id.Name), f.Name, true)
				}
			} else if st := c.typeHint(f.X); st.Kind() == ir.KStruct || st.Kind() == ir.KEnum {
				fn = c.method(st, f.Name, false)
			}
		}
		if fn != nil && fn.Receiver != nil && fn.Receiver.Mode == "&" {
			if sel, ok := e.Fun.(*syntax.Selector); ok {
				c.invalidateFieldRoot(sel.X)
			}
		}
		for i, a := range e.Args {
			if fn != nil && i < len(c.slots[fn]) {
				s := c.slots[fn][i]
				if s.group == nil {
					c.invalidatePassed(a, s.vars[0])
				} else if lit, ok := unparen(a).(*syntax.GroupLit); ok {
					for _, f := range lit.Fields {
						for j, n := range s.group.Names {
							if n == f.Name {
								c.invalidatePassed(f.Value, s.vars[j])
							}
						}
					}
				} else if g, ok := c.groupBinding(a); ok {
					for j, n := range s.group.Names {
						for k, got := range g.T.Names {
							if n == got {
								c.invalidatePassedRef(g.Elems[k], s.vars[j])
							}
						}
					}
				}
			}
			c.invalidateLoopExpr(a)
		}

		c.invalidateLoopExpr(e.Fun)
	case *syntax.Binary:
		c.invalidateLoopExpr(e.X)
		c.invalidateLoopExpr(e.Y)
	case *syntax.Unary:
		c.invalidateLoopExpr(e.X)
	case *syntax.CloneExpr:
		c.invalidateLoopExpr(e.X)
	case *syntax.Selector:
		c.invalidateLoopExpr(e.X)
	case *syntax.Index:
		c.invalidateLoopExpr(e.X)
		c.invalidateLoopExpr(e.At)
	case *syntax.Ternary:
		c.invalidateLoopExpr(e.Cond)
		c.invalidateLoopExpr(e.A)
		c.invalidateLoopExpr(e.B)
	case *syntax.StringLit:
		for _, p := range e.Parts {
			c.invalidateLoopExpr(p.Expr)
		}
	case *syntax.ArrayLit:
		for _, x := range e.Elems {
			c.invalidateLoopExpr(x)
		}
	case *syntax.TupleExpr:
		for _, x := range e.Elems {
			c.invalidateLoopExpr(x)
		}
	case *syntax.StructLit:
		for _, f := range e.Fields {
			c.invalidateLoopExpr(f.Value)
		}
	case *syntax.RangeExpr:
		c.invalidateLoopExpr(e.Lo)
		c.invalidateLoopExpr(e.Hi)
	}
}

func (c *checker) invalidateFieldRoot(x syntax.Expr) {
	switch x := unparen(x).(type) {
	case *syntax.Ident:
		if v := c.lookup(x.Name); v != nil {
			c.invalidateFields(v.v, "")
		}
	case *syntax.Selector:
		c.invalidateFieldRoot(x.X)
	case *syntax.Index:
		c.invalidateFieldRoot(x.X)
	}
}

func (c *checker) invalidatePassed(a syntax.Expr, p *ir.Var) {
	if p.Mode == "&" {
		c.invalidateFieldRoot(a)
	}
	if id, ok := unparen(a).(*syntax.Ident); ok {
		if vi := c.lookup(id.Name); vi != nil {
			c.invalidatePassedRef(&ir.VarRef{Var: vi.v}, p)
		}
	} else if sel, ok := unparen(a).(*syntax.Selector); ok {
		if g, ok := c.groupBinding(sel.X); ok {
			for i, n := range g.T.Names {
				if n == sel.Name {
					c.invalidatePassedRef(g.Elems[i], p)
				}
			}
		}
	}
}
func (c *checker) invalidatePassedRef(x ir.Expr, p *ir.Var) {
	if p.Mode == "&" {
		if ref, ok := x.(*ir.VarRef); ok && ref.Var.Type == p.Type {
			if p.Type.Kind() == ir.KOptional {
				c.invalidate(ref.Var)
			} else {
				c.invalidateFields(ref.Var, "")
			}
		}
	}
}

// A Rust tuple pattern copies or moves each bound field independently.
func (c *checker) takeTupleParts(value ir.Expr, names []syntax.Token, pos syntax.Pos) ir.Expr {
	v, _ := place(value)
	if v == nil || v.Param && v.Mode != "*" || v.Borrowed || indexed(value) {
		return c.consume(value, "desarmar", pos)
	}
	elems := value.Type().(*ir.Tuple).Elems
	allMoved := true
	for i, typ := range elems {
		allMoved = allMoved && names[i].Text != "_" && !ir.IsCopy(typ)
	}
	if allMoved {
		return c.consume(value, "desarmar", pos)
	}
	for i, typ := range elems {
		if names[i].Text == "_" || ir.IsCopy(typ) {
			continue
		}
		field := &ir.Field{Name: strconv.Itoa(i), Type: typ}
		c.consume(&ir.FieldRef{X: value, Field: field}, "desarmar", pos)
	}
	return value
}

func (c *checker) tupleDestructure(patterns []*syntax.TuplePattern, value ir.Expr, define bool, pos syntax.Pos) ir.Stmt {
	// Project bound leaves directly. Moving an intermediate tuple here would
	// incorrectly invalidate its primitive siblings and ignored fields.
	out := &ir.Sequence{}
	if root(value) == nil || indexed(value) {
		temp := c.declare(c.freshName("tuple"), pos, value.Type(), false)
		out.Stmts = append(out.Stmts, &ir.Let{Var: temp, Value: c.consume(value, "desarmar", pos)})
		value = &ir.VarRef{Var: temp}
	}
	s := &syntax.MultiStmt{Pos: pos, Define: define}
	parts := &ir.TupleValue{}
	var project func([]*syntax.TuplePattern, ir.Expr) bool
	project = func(patterns []*syntax.TuplePattern, value ir.Expr) bool {
		tuple, ok := value.Type().(*ir.Tuple)
		if !ok {
			if value.Type() != ir.Invalid {
				c.errf(pos, "para desarmar necesitas un retorno múltiple")
			}
			return false
		}
		if len(tuple.Elems) != len(patterns) {
			c.errf(pos, "el retorno tiene %d valores, hay %d nombres", len(tuple.Elems), len(patterns))
			return false
		}
		for i, p := range patterns {
			field := &ir.FieldRef{X: value, Field: &ir.Field{Name: strconv.Itoa(i), Type: tuple.Elems[i]}}
			if len(p.Elems) > 0 {
				if !project(p.Elems, field) {
					return false
				}
			} else if p.Name.Text != "_" {
				s.Names = append(s.Names, p.Name)
				parts.Elems = append(parts.Elems, field)
			}
		}
		return true
	}
	if project(patterns, value) && len(parts.Elems) != 0 {
		out.Stmts = append(out.Stmts, c.multiValue(s, parts))
	}
	return out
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
