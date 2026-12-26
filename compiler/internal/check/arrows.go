package check

import (
	"github.com/my-rv/zeruleang/internal/adapter"
	"reflect"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

type captureContext struct {
	outer    map[*ir.Var]bool
	captures []ir.Capture
	lend     bool // el destino pide una función que puede llamarse varias veces
	lent     bool
	owned    bool
}

func capability(mode string) int {
	if mode == "*" {
		return 2
	}
	if mode == "&" {
		return 1
	}
	return 0
}
func functionFits(got, want *ir.Function) bool {
	if !reflect.DeepEqual(got.MemoryBorrow, want.MemoryBorrow) || got.LendsCapture != want.LendsCapture || got.LendsCapture && got.Mode != want.Mode {
		return false
	}
	if len(got.Params) != len(want.Params) || got.Ret != want.Ret || (got.ReturnBorrow == nil) != (want.ReturnBorrow == nil) || capability(got.Mode) > capability(want.Mode) {
		return false
	}
	for i, p := range got.Params {
		q := want.Params[i]
		if p.Type != q.Type || p.Mode != q.Mode || p.Variadic != q.Variadic || p.Variadic && p.VariadicMode != q.VariadicMode {
			return false
		}
	}
	return true
}
func (c *checker) capture(v *ir.Var, mode string) { c.capturePlace(&ir.VarRef{Var: v}, mode) }
func (c *checker) capturePlace(x ir.Expr, mode string) {
	v, path := place(x)
	if mode == "&" && c.deferWrites != nil {
		c.deferWrites[v] = true
	}
	if c.arrow == nil || !c.arrow.outer[v] {
		return
	}
	for i, cap := range c.arrow.captures {
		if cap.Var == v && overlap(cap.Path, path) {
			if capability(mode) > capability(cap.Mode) {
				c.arrow.captures[i].Mode = mode
			}
			if path == "" || len(path) < len(cap.Path) {
				c.arrow.captures[i].Path = path
				c.arrow.captures[i].Value = x
			}
			return
		}
	}
	c.arrow.captures = append(c.arrow.captures, ir.Capture{Var: v, Path: path, Value: x, Mode: mode})
}
func (c *checker) ownedExpr(e syntax.Expr, want ir.Type) ir.Expr {
	old := c.ownArrow
	c.ownArrow = true
	defer func() { c.ownArrow = old }()
	return c.expr(e, want)
}
func (c *checker) arrowExpr(e *syntax.Arrow, want ir.Type) ir.Expr {
	return c.checkArrow(e, want, c.arrowChecker(), c.ownArrow)
}

func (c *checker) checkArrow(e *syntax.Arrow, want ir.Type, inner *checker, own bool) *ir.Arrow {
	expected, _ := want.(*ir.Function)
	fn := inner.fn
	borrowed := expected != nil && expected.BorrowedReturn
	if e.Ret != nil {
		if inner.borrowedResultType(e.Ret) {
			borrowed = true
			fn.Ret = inner.paramType(e.Ret)
		} else {
			fn.Ret = inner.resolveType(e.Ret)
		}
	} else if expected != nil {
		fn.Ret = expected.Ret
	}
	if expected != nil && len(e.Params) != len(expected.Params) {
		inner.errf(e.Pos, "la arrow necesita %d parámetro(s); recibió %d", len(expected.Params), len(e.Params))
	}
	inner.validateVariadics(e.Params)
	for i, p := range e.Params {
		t, mode := ir.Invalid, ""
		if p.Type != nil {
			t = inner.paramType(p.Type)
			mode = parameterMode(t, p.Type.Mark)
		} else if expected != nil && i < len(expected.Params) {
			t = expected.Params[i].Type
			mode = expected.Params[i].Mode
		} else {
			inner.errf(p.Pos, "no se puede inferir el tipo de %s; escribe %s: T", p.Name, p.Name)
		}
		v := inner.declare(p.Name, p.Pos, t, true)
		v.Param = true
		v.Mode = mode
		if p.Variadic {
			v.Variadic, v.VariadicMode = true, mode
			v.Mode = ""
			if mode == "&" {
				v.Mode = "&"
			}
		}
		normalizeVariadic(v)
		_, v.Generic = t.(*ir.TypeParam)
		fn.Params = append(fn.Params, v)
	}
	if borrowed {
		fn.BorrowedReturn = true
		fn.ReturnBorrow, fn.CopyBorrowResult = ir.SignatureBorrow(nil, fn.Params)
	}
	inner.arrow.lend = expected != nil && expected.Mode != "*" && fn.ReturnBorrow == nil && !fn.CopyBorrowResult
	inner.escaping = inner.arrowEscapes(e.Body)
	var print ir.Stmt
	if call, ok := e.Value.(*syntax.Call); ok {
		print = inner.printStmt(call)
	}
	if print != nil {
		if fn.Ret != ir.Invalid && fn.Ret != ir.Void {
			inner.errf(e.Pos, "la expresión no devuelve nada; usa void como retorno")
		}
		fn.Ret = ir.Void
		fn.Body = &ir.Block{Stmts: []ir.Stmt{print}}
	} else if e.Value != nil {
		x := inner.ownedReturnExpr(e.Value, fn.Ret)
		if fn.Ret == ir.Invalid {
			fn.Ret = x.Type()
		}
		inner.assignable(x, fn.Ret, e.Value.ExprPos())
		x = inner.arrowResult(x, e.Pos)
		if fn.Ret == ir.Void {
			fn.Body = &ir.Block{Stmts: []ir.Stmt{&ir.ExprStmt{X: x}}}
		} else {
			fn.Body = &ir.Block{Stmts: []ir.Stmt{&ir.Return{Value: x}}}
		}
	} else {
		fn.Body = inner.block(e.Body)
		if fn.Ret == ir.Invalid {
			fn.Ret = ir.Void
		}
		if fn.Ret != ir.Void && fn.Ret != ir.Invalid && !inner.st.dead {
			inner.errf(e.Body.End, "falta return: la arrow debe devolver %s en todos los caminos", fn.Ret)
		}
	}
	c.errs, c.serial = inner.errs, inner.serial
	mode := ""
	for _, cap := range inner.arrow.captures {
		if capability(cap.Mode) > capability(mode) {
			mode = cap.Mode
		}
	}
	if inner.arrow.lent {
		if inner.arrow.owned {
			c.errf(e.Pos, "la arrow no puede mezclar un préstamo de su captura con un resultado propio")
		}
		if capability(expected.Mode) > capability(mode) {
			mode = expected.Mode
		}
	}
	t := ir.FunctionWithResult(fn.Params, fn.Ret, mode, borrowed)
	if fn.CursorBorrow != nil && fn.CursorBorrow.ForSignature(t.CursorBorrow) == nil {
		c.errf(e.Pos, "la arrow que devuelve un iterador prestado necesita una sola entrada prestada; usa una función nombrada")
	}
	if fn.MemoryBorrow != nil {
		signature := *t
		signature.MemoryBorrow = fn.MemoryBorrow
		t = &signature
	}
	if inner.arrow.lent && mode != "*" {
		t = t.Lending()
		fn.ReturnBorrow = t.ReturnBorrow
	}
	a := &ir.Arrow{Line: e.Pos.Line, Col: e.Pos.Col, T: t, Func: fn, Captures: inner.arrow.captures}
	for _, cap := range a.Captures {
		c.capturePlace(cap.Value, cap.Mode)
	}
	if own || mode == "*" || t.LendsCapture {
		c.ownClosure(a, strictMove, e.Pos)
	}
	return a
}

// Una firma repetible puede prestar el lugar que guarda en su entorno.
// Sin esa firma, devolver la captura sigue infiriendo una sola entrega.
func (c *checker) arrowResult(x ir.Expr, pos syntax.Pos) ir.Expr {
	if ir.LazyCursorElem(x.Type()) != nil {
		return c.cursorReturn(x, pos)
	}
	if len(c.memoryDeps(x)) != 0 {
		return c.memoryReturn(x, pos)
	}
	if c.arrow.lend && x.Type() == c.fn.Ret && ir.IsOwned(x.Type()) {
		switch x.(type) {
		case *ir.VarRef, *ir.FieldRef:
			if v := root(x); c.arrow.outer[v] && !indexed(x) {
				c.arrow.lent = true
				return &ir.ViewValue{X: x}
			}
		}
		c.arrow.owned = true
	}
	if b := c.fn.ReturnBorrow; b != nil && x.Type() == c.fn.Ret {
		source := c.fn.Params[b.Sources[0]]
		v, _ := place(x)
		if view, loans := c.viewOf(x); view != nil {
			valid := true
			for _, l := range loans {
				valid = valid && l.v == source
			}
			if valid {
				if view.Mixed && v != nil {
					// Returning a view into a local owned branch would escape it.
					return c.implicitCopy(x, pos, "el resultado puede pertenecer a una variable local")
				}
				return &ir.ViewValue{X: x, Mixed: view.Mixed}
			}
		} else if v == source && !ir.IsCopy(x.Type()) {
			return &ir.ViewValue{X: x}
		}
	}
	return c.consume(x, transferPurpose{kind: moveReturn}, pos)
}

// El préstamo se infiere por destino, sin cambiar las demás funciones que
// comparten la firma escrita. La siguiente pasada revisa también sus usos previos.
func lendingBinding(want ir.Type, value ir.Expr) (*ir.Function, bool) {
	got, ok := value.Type().(*ir.Function)
	target, typed := want.(*ir.Function)
	if !ok || !typed || !got.LendsCapture || target.LendsCapture || target.Mode == "*" || target.ReturnBorrow != nil {
		return nil, false
	}
	t := target.Lending()
	return t, functionFits(got, t)
}

func (c *checker) bindStoredField(s *ir.Struct, field *ir.Field, x ir.Expr) {
	if _, ok := lendingBinding(field.Type, x); ok && s.LendField(field.Name) {
		c.concreteChanged = true
	}
}

func (c *checker) ownClosure(a *ir.Arrow, policy copyPolicy, p syntax.Pos) {
	if a.Own {
		return
	}
	a.Own = true
	c.st.releaseArrow(a)
	for _, cap := range a.Captures {
		if a.T.LendsCapture && cap.Var.IsView && !ir.IsCopy(cap.Value.Type()) {
			c.errf(p, "la arrow no puede guardar la vista prestada %s; usa clone antes de capturarla", cap.Var.Name)
			continue
		}
		c.ownCapture(cap.Value, transferPurpose{kind: moveArrowCapture, policy: policy}, p)
	}
}

// Tasks and escaping closures take ownership at the same lexical capture boundary.
func (c *checker) ownCapture(x ir.Expr, owner transferPurpose, p syntax.Pos) ir.Expr {
	v := root(x)
	if containsActive(x.Type()) {
		c.errf(p, "ActiveLock y su release no se pueden capturar en %s", owner.destination())
		return x
	}
	if containsKeys(x.Type()) {
		c.errf(p, "las llaves de lock no se pueden capturar en %s", owner.destination())
		return x
	}
	if containsToken(x.Type()) {
		c.errf(p, "el token de lock no se puede capturar en %s", owner.destination())
		return x
	}
	if v != nil && (v.LockValue || hasLockLoan(c.st.viewLoans[v])) {
		c.errf(p, "el préstamo de la captura no puede sobrevivir al lock; usa clone antes de capturarlo")
		return x
	}
	if ir.ContainsExclusive(x.Type()) {
		c.errf(p, "no se puede capturar %s en %s: contiene un préstamo exclusivo", x.Type(), owner.destination())
		return x
	}
	if en, ok := x.Type().(*ir.Enum); ok && en.Disposable {
		return &ir.Clone{X: x}
	}
	if v != nil && v.Param && v.Mode == "&" && ir.IsCopy(v.Type) {
		c.errf(p, "%s no puede capturar el préstamo exclusivo %s; crea una copia local antes", owner.destination(), v.Name)
		return x
	}
	if owner.kind == moveTaskCapture && ir.IsCopy(x.Type()) {
		return x
	}
	if v != nil && !ir.IsCopy(v.Type) && (v.Borrowed || v.Param && v.Mode != "*") {
		if owner.kind == moveTaskCapture {
			c.errf(p, "la tarea no puede capturar el préstamo %s; crea clone %s antes de lanzarla o usa un parámetro *", v.Name, v.Name)
		} else {
			c.errf(p, "la arrow escapa y %s es un préstamo que no puede sobrevivir a su scope; usa *%s en la firma o captura una copia local con clone", v.Name, v.Type)
		}
		return x
	}
	if owner.kind == moveTaskCapture {
		if view, _ := c.viewOf(x); view != nil && !view.Static {
			c.errf(p, "la tarea no puede capturar una vista prestada; usa clone antes de lanzarla")
			return x
		}
	}
	return c.consume(x, owner, p)
}

// A callable can keep Clone through type erasure if each possible binding can
// be cloned. Shared captures copy their reference; owned captures clone their
// value. An exclusive reference has no Clone implementation.
func (c *checker) cloneCallback(x ir.Expr, pos syntax.Pos) bool {
	marks := map[*bool]bool{}
	var check func(ir.Expr) bool
	check = func(x ir.Expr) bool {
		switch x := x.(type) {
		case *ir.FuncRef:
			marks[&x.CloneCallback] = true
			return true
		case *ir.Arrow:
			if x.T.LendsCapture {
				return false
			}
			if marks[&x.CloneCallback] {
				return true
			}
			marks[&x.CloneCallback] = true
			for _, cap := range x.Captures {
				if !x.Own {
					if cap.Mode == "&" {
						return false
					}
					continue
				}
				if cap.Value.Type().Kind() == ir.KFunction {
					if !check(cap.Value) {
						return false
					}
				} else if !ir.IsCloneable(cap.Value.Type()) || !c.checkTaskClone(cap.Value.Type(), pos) {
					return false
				}
			}
			return true
		case *ir.VarRef:
			v := x.Var
			if marks[&v.CloneCallback] {
				return true
			}
			marks[&v.CloneCallback] = true
			bindings := c.closureBindings[v]
			for _, binding := range bindings {
				if !check(binding) {
					return false
				}
			}
			return len(bindings) > 0
		case *ir.Cond:
			return check(x.A) && check(x.B)
		case *ir.Clone:
			return check(x.X)
		}
		return false
	}
	if !check(x) {
		return false
	}
	for m := range marks {
		*m = true
	}
	return true
}

func (c *checker) closureValues(x ir.Expr) []*ir.Arrow {
	switch x := x.(type) {
	case *ir.Arrow:
		return []*ir.Arrow{x}
	case *ir.VarRef:
		return c.closures[x.Var]
	case *ir.Clone:
		var copies []*ir.Arrow
		for _, source := range c.closureValues(x.X) {
			copy := *source
			copies = append(copies, &copy)
		}
		return copies
	case *ir.Some:
		return c.closureValues(x.X)
	case *ir.Cond:
		return append(c.closureValues(x.A), c.closureValues(x.B)...)
	case *ir.BlockExpr:
		var out []*ir.Arrow
		walkIR(x.Body, func(node any) {
			if r, ok := node.(*ir.Return); ok && r.Label == x.Label {
				out = append(out, c.closureValues(r.Value)...)
			}
		})
		return out
	}
	return nil
}
func (c *checker) escapeClosure(x ir.Expr, policy copyPolicy, p syntax.Pos) {
	for _, a := range c.closureValues(x) {
		c.ownClosure(a, policy, p)
	}
}
func (c *checker) bindClosure(v *ir.Var, x ir.Expr, p syntax.Pos) {
	for _, a := range c.closures[v] {
		c.st.releaseArrow(a)
	}
	arrows := c.closureValues(x)
	for _, a := range arrows {
		c.st.releaseArrow(a)
	}
	c.closures[v] = arrows
	pending := map[*ir.Arrow][]loan{}
	for _, a := range arrows {
		if c.escaping[v.Name] {
			c.ownClosure(a, strictMove, p)
		}
		if !a.Own {
			a.Scope = c.varScopes[v]
			var loans []loan
			for _, cap := range a.Captures {
				if c.manualValue(cap.Var) {
					c.errf(p, "no se puede guardar una función que toma prestado un dato del permiso manual")
				}
				c.checkLoans(cap.Var, cap.Path, cap.Mode, p)
				loans = append(loans, loan{v: cap.Var, path: cap.Path, mode: cap.Mode})
			}
			pending[a] = loans
		}
	}
	for a, loans := range pending {
		c.st.arrowLoans[a] = loans
	}
	if v.Type.Kind() == ir.KFunction && x != nil && c.closureBindings != nil {
		c.closureBindings[v] = append(c.closureBindings[v], x)
		if v.CloneCallback && !c.cloneCallback(x, p) {
			c.errf(p, "el callback no puede clonarse; guarda esta función en otra variable")
		}
		if v.ThreadSafe && !c.threadTransferValue(x) {
			c.errf(p, "thread no puede trasladar todas las funciones de %s; usa otra variable para esta función", v.Name)
		}
	}
}

// A callback stored as (T) => T can return &T, but an arbitrary slice
// of its concrete input cannot be represented by a reference to the container.
func (c *checker) callbackViewCopy(x ir.Expr, pattern *ir.Function, pos syntax.Pos) {
	actual, ok := x.Type().(*ir.Function)
	if !ok || actual.LendsCapture || actual.ReturnBorrow == nil || !ir.CallbackViewProjection(pattern, actual.Ret) {
		return
	}
	source := pattern.ReturnBorrow.Sources[0]
	if pattern.Params[source].Type == pattern.Ret && ir.IsWholeCallbackView(x, source) {
		return
	}
	c.warnf(pos, "la vista del callback se clona si no corresponde al valor entero del parámetro; usa una firma concreta para conservar la vista")
}

func (c *checker) functionValue(e *syntax.Ident, want ir.Type) ir.Expr {
	fn := c.funcs[e.Name]
	if fn == nil || fn == c.entry {
		if expected, ok := want.(*ir.Function); ok {
			if local := c.lookup(e.Name); local != nil {
				if actual, ok := local.v.Type.(*ir.Function); ok && !actual.LendsCapture && !expected.LendsCapture && (actual.ReturnBorrow == nil) != (expected.ReturnBorrow == nil) {
					return c.adaptCallback(e, actual, expected)
				}
			}
		}
		return c.ident(e)
	}
	if fn.UnsafeLevel != ir.UnsafeNone {
		c.errf(e.Pos, "%s() solo se llama por su nombre dentro de un bloque unsafe; usa una arrow con su propio bloque", fn.Name)
		return bad
	}
	if _, inline := fn.Bridge.(*adapter.Call); inline {
		c.errf(e.Pos, "esta función Rust se adapta en la llamada; llámala por su nombre")
		return bad
	}
	if len(fn.TypeParams) > 0 {
		expected, ok := want.(*ir.Function)
		if !ok {
			c.errf(e.Pos, "la función genérica necesita un tipo de función esperado")
			return bad
		}
		sub := map[*ir.TypeParam]ir.Type{}
		inferType(ir.FunctionOf(fn.Params, fn.Ret, ""), expected, sub)
		for _, p := range fn.TypeParams {
			if sub[p] == nil {
				c.errf(e.Pos, "no se puede inferir %s; anota el tipo de función", p.Name)
				return bad
			}
		}
		var ts []ir.Type
		for _, p := range fn.TypeParams {
			ts = append(ts, sub[p])
		}
		concrete := c.checkCallConstraints(fn, ts, e.Pos)
		fn = c.specialize(fn, sub)
		c.checkParameterUses(fn, e.Pos)
		c.checkTaskArguments(fn, e.Pos)
		if concrete {
			fn = c.concreteFunction(fn)
		}
	}
	fn = c.concreteFunctionReference(fn)
	borrowed := fn.ReturnBorrow != nil && fn.ReturnBorrow.Fields == nil
	if expected, ok := want.(*ir.Function); ok {
		borrowed = expected.BorrowedReturn
	}
	if fn.ReturnBorrow != nil && !borrowed {
		c.warnf(e.Pos, "el resultado se clona porque el callback devuelve un valor propio; llama la función directamente para conservar la vista")
	}
	if fn.MemoryBorrow != nil {
		c.errf(e.Pos, "la función devuelve un dueño que presta su memoria; llámala por su nombre")
		return bad
	}
	t := ir.FunctionWithResult(fn.Params, fn.Ret, "", borrowed)
	if fn.CursorBorrow != nil && fn.CursorBorrow.ForSignature(t.CursorBorrow) == nil {
		c.errf(e.Pos, "la función que devuelve un iterador prestado necesita una sola entrada prestada; llámala por su nombre")
		return bad
	}
	return &ir.FuncRef{Line: e.Pos.Line, Col: e.Pos.Col, Func: fn, T: t}
}

// Use an ordinary forwarding arrow so capture, move and waiting semantics
// remain the same when the two callable ABIs differ only in their result.
func (c *checker) adaptCallback(id *syntax.Ident, actual, expected *ir.Function) ir.Expr {
	adjusted := *actual
	adjusted.BorrowedReturn = expected.BorrowedReturn
	adjusted.ReturnBorrow = expected.ReturnBorrow
	if !functionFits(&adjusted, expected) {
		return c.ident(id)
	}
	call := &syntax.Call{Pos: id.Pos, Fun: id}
	arrow := &syntax.Arrow{Pos: id.Pos, Value: call}
	for _, p := range expected.Params {
		if p.Variadic {
			return c.ident(id)
		}
		name := c.freshName("arg")
		arrow.Params = append(arrow.Params, &syntax.Param{Name: name, Pos: id.Pos})
		call.Args = append(call.Args, &syntax.Ident{Name: name, Pos: id.Pos})
	}
	if actual.ReturnBorrow != nil && !expected.BorrowedReturn {
		c.warnf(id.Pos, "el resultado se clona porque el callback devuelve un valor propio; conserva el retorno prestado para evitar la copia")
	}
	return c.arrowExpr(arrow, expected)
}

// La llamada mutable revisa el acceso exclusivo en invoke. Leer antes el
// mismo lugar duplicaría el diagnóstico si el préstamo anterior sigue vivo.
func (c *checker) callable(e syntax.Expr, t ir.Type) ir.Expr {
	if fn, ok := t.(*ir.Function); ok && fn.LendsCapture && fn.Mode == "&" {
		x := c.placeExpr(e)
		if v, path := place(x); v != nil {
			c.usePath(v, path, e.ExprPos())
		}
		return x
	}
	return c.expr(e, ir.Invalid)
}

func (c *checker) invoke(fun ir.Expr, args []syntax.Expr, p syntax.Pos) ir.Expr {
	t, ok := fun.Type().(*ir.Function)
	if !ok {
		return nil
	}
	// A generic field keeps its declared Rust storage in every instantiation.
	// An ambiguous signature therefore still owns its result when a concrete
	// parameter stops borrowing (for example, when T becomes i32).
	if f, ok := fun.(*ir.FieldRef); ok && f.Field.CallbackPattern != nil && f.Field.CallbackPattern.CopyBorrowResult {
		signature := *t
		signature.ReturnBorrow, signature.CopyBorrowResult = nil, true
		t = &signature
	}
	mode := t.Mode
	if v := root(fun); v != nil && v.Param && !t.LendsCapture && capability(v.Mode) > capability(mode) {
		mode = v.Mode
	}
	variadic := len(t.Params) > 0 && t.Params[len(t.Params)-1].Variadic
	if !variadic && len(args) != len(t.Params) || variadic && len(args) < len(t.Params)-1 {
		c.errf(p, "la función pide %d argumento(s), recibió %d", len(t.Params), len(args))
		return bad
	}
	if mode == "&" {
		c.mutable(fun, p)
	}
	if mode == "*" {
		fun = c.consume(fun, transferPurpose{kind: moveInvoke}, p)
	}
	if t.CopyBorrowResult {
		c.warnf(p, "el resultado se clona porque la firma no identifica un único préstamo; llama la función directamente para conservar la vista")
	}
	out := &ir.Invoke{Fun: fun, T: t, Mode: mode}
	loanCount := len(c.loans)
	defer func() { c.loans = c.loans[:loanCount] }()
	c.borrowExpr(fun)
	for i, param := range t.Params {
		if param.Variadic {
			out.Args = append(out.Args, c.variadicArgs(args[i:], param, transferPurpose{kind: moveInvokeArgument}))
			break
		}
		a := args[i]
		want := param.Type
		if f, ok := want.(*ir.Function); ok {
			want = ir.FunctionWithResult(f.Params, f.Ret, param.Mode, f.BorrowedReturn)
		}
		var x ir.Expr
		if param.Mode == "*" {
			x = c.ownedExpr(a, want)
		} else if param.Mode == "&" {
			x = c.mutableExpr(a, want)
		} else {
			x = c.expr(a, want)
		}
		x = c.arrayArgumentView(x, param, a.ExprPos())
		c.assignable(x, want, a.ExprPos())
		if param.Mode == "*" {
			x = c.consume(x, transferPurpose{kind: moveInvokeArgument}, a.ExprPos())
		} else if param.Mode == "&" {
			c.mutable(x, a.ExprPos())
			c.forgetTaskReceipts(x)
			if v := root(x); v != nil {
				c.invalidate(v)
			}
		}
		if param.Mode != "*" {
			c.borrowArrow(x, a.ExprPos())
			c.borrowArgument(x, param.Mode, a.ExprPos())
		}
		out.Args = append(out.Args, x)
	}
	c.checkTokenArgs(out.Args, t.Params, p)
	c.checkCapturedToken(fun, p)
	c.callbackRelease(fun, true, p)
	if v := root(fun); v != nil {
		for _, a := range c.closures[v] {
			for _, cap := range a.Captures {
				if cap.Mode == "&" {
					c.invalidate(cap.Var)
				}
			}
		}
	}
	return out
}

// Marca valores que salen en retornos o almacenamiento dueño antes de revisar las arrows.
func (c *checker) arrowEscapes(root any) map[string]bool {
	out := map[string]bool{}
	aliases := map[string][]string{}
	types := map[string]ir.Type{}
	if c.fn != nil {
		for _, p := range c.fn.Params {
			types[p.Name] = p.Type
		}
	}
	var nodes []any
	depths := map[any]int{}
	declDepth := map[string]int{}
	syntaxWalkScoped(root, false, func(n any, depth int) {
		nodes = append(nodes, n)
		depths[n] = depth
		if d, ok := n.(*syntax.DeclStmt); ok {
			declDepth[d.Name] = depth
		}
	})
	// Las firmas locales se conocen sin ejecutar ni revisar sus cuerpos.
	for pass := 0; pass < 2; pass++ {
		for _, node := range nodes {
			if n, ok := node.(*syntax.DeclStmt); ok {
				if n.Type != nil {
					types[n.Name] = c.resolveType(n.Type)
				} else {
					switch v := unparen(n.Value).(type) {
					case *syntax.StructLit:
						if st := c.namedStruct(v.Name); st != nil {
							types[n.Name] = st
						}
					case *syntax.Ident:
						types[n.Name] = types[v.Name]
					case *syntax.Arrow:
						var ps []*ir.Var
						complete := true
						for _, p := range v.Params {
							if p.Type == nil {
								complete = false
								break
							}
							t := c.paramType(p.Type)
							ps = append(ps, &ir.Var{Type: t, Mode: parameterMode(t, p.Type.Mark)})
						}
						if complete {
							types[n.Name] = ir.FunctionOf(ps, ir.Invalid, "")
						}
					}
				}
			}
		}
	}
	var names func(syntax.Expr)
	names = func(e syntax.Expr) {
		if e == nil {
			return
		}
		switch e := unparen(e).(type) {
		case *syntax.Ident:
			out[e.Name] = true
		case *syntax.CloneExpr:
			names(e.X)
		case *syntax.Ternary:
			names(e.A)
			names(e.B)
		}
	}
	for _, node := range nodes {
		switch n := node.(type) {
		case *syntax.TaskExpr:
			syntaxWalk(n, true, func(node any) {
				if id, ok := node.(*syntax.Ident); ok {
					out[id.Name] = true
				}
			})
		case *syntax.DeclStmt:
			if a, ok := unparen(n.Value).(*syntax.Arrow); ok {
				syntaxWalk(a, true, func(nod any) {
					if id, ok := nod.(*syntax.Ident); ok {
						aliases[n.Name] = append(aliases[n.Name], id.Name)
					}
				})
			}
			source := unparen(n.Value)
			if copy, ok := source.(*syntax.CloneExpr); ok {
				source = unparen(copy.X)
			}
			if id, ok := source.(*syntax.Ident); ok {
				aliases[n.Name] = append(aliases[n.Name], id.Name)
			}
		case *syntax.AssignStmt:
			if id, ok := unparen(n.Target).(*syntax.Ident); ok && declDepth[id.Name] >= depths[n] {
				syntaxWalk(n.Value, true, func(node any) {
					if dep, ok := node.(*syntax.Ident); ok {
						aliases[id.Name] = append(aliases[id.Name], dep.Name)
					}
				})
			} else {
				names(n.Value)
			}
		case *syntax.ReturnStmt:
			names(n.Value)
		case *syntax.StructLit:
			for _, f := range n.Fields {
				names(f.Value)
			}
		case *syntax.ArrayLit:
			for _, e := range n.Elems {
				names(e)
			}
		case *syntax.Call:
			var ps []*ir.Var
			switch f := unparen(n.Fun).(type) {
			case *syntax.Ident:
				if fn := c.funcs[f.Name]; fn != nil {
					ps = fn.Params
				} else if ft, ok := types[f.Name].(*ir.Function); ok {
					ps = ft.Params
				}
			case *syntax.Selector:
				if f.Name == "push" {
					for _, a := range n.Args {
						names(a)
					}
				}
				if id, ok := f.X.(*syntax.Ident); ok {
					owner := types[id.Name]
					if f.Associated {
						owner = c.ownerType(id.Name)
					}
					if owner != nil {
						if fn := c.method(owner, f.Name, f.Associated); fn != nil {
							ps = fn.Params
						}
					}
				}
			case *syntax.Arrow:
				for _, p := range f.Params {
					mode := ""
					if p.Type != nil {
						mode = p.Type.Mark
					}
					ps = append(ps, &ir.Var{Mode: mode})
				}
			}
			for i, a := range n.Args {
				if i < len(ps) && ps[i].Mode == "*" {
					names(a)
				}
			}
		}
	}
	for changed := true; changed; {
		changed = false
		for dst, srcs := range aliases {
			if out[dst] {
				for _, src := range srcs {
					if !out[src] {
						out[src] = true
						changed = true
					}
				}
			}
		}
	}
	return out
}

func syntaxWalk(root any, insideArrows bool, visit func(any)) {
	syntaxWalkScoped(root, insideArrows, func(node any, _ int) { visit(node) })
}
func syntaxWalkScoped(root any, insideArrows bool, visit func(any, int)) {
	var walk func(reflect.Value, int)
	walk = func(v reflect.Value, depth int) {
		if !v.IsValid() {
			return
		}
		if v.Kind() == reflect.Interface {
			if !v.IsNil() {
				walk(v.Elem(), depth)
			}
			return
		}
		if v.Kind() == reflect.Pointer {
			if v.IsNil() {
				return
			}
			if _, ok := v.Interface().(*syntax.Block); ok {
				depth++
			}
			visit(v.Interface(), depth)
			if _, ok := v.Interface().(*syntax.Arrow); ok && !insideArrows {
				return
			}
			walk(v.Elem(), depth)
			return
		}
		if v.Kind() == reflect.Struct {
			for i := 0; i < v.NumField(); i++ {
				walk(v.Field(i), depth)
			}
		}
		if v.Kind() == reflect.Slice {
			for i := 0; i < v.Len(); i++ {
				walk(v.Index(i), depth)
			}
		}
	}
	walk(reflect.ValueOf(root), 0)
}

func (c *checker) borrowArrow(x ir.Expr, p syntax.Pos) {
	var loans []loan
	for _, a := range c.closureValues(x) {
		if _, registered := c.st.arrowLoans[a]; registered {
			continue
		}
		if !a.Own {
			for _, cap := range a.Captures {
				c.checkLoans(cap.Var, cap.Path, cap.Mode, p)
				loans = append(loans, loan{v: cap.Var, path: cap.Path, mode: cap.Mode})
			}
		}
	}
	c.loans = append(c.loans, loans...)
}
