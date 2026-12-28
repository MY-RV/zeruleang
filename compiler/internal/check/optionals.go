package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

type optionalFacts struct {
	vars   map[localPresence]bool
	fields map[fieldPlace]bool
}

func optionalSelector(fun syntax.Expr) (*syntax.Selector, *syntax.TypeApply) {
	app, _ := fun.(*syntax.TypeApply)
	if app != nil {
		fun = app.X
	}
	if sel, ok := unparen(fun).(*syntax.Selector); ok && sel.Optional {
		return sel, app
	}
	return nil, nil
}

func (c *checker) optionalCall(call *syntax.Call, sel *syntax.Selector, app *syntax.TypeApply, want ir.Type) ir.Expr {
	x := c.expr(sel.X, ir.Invalid)
	if u, ok := x.(*ir.Unwrap); ok {
		x = u.X
	}
	o, ok := x.Type().(*ir.Optional)
	if !ok {
		if x.Type() != ir.Invalid {
			c.errf(sel.Pos, "?. necesita un opcional; usa . para %s", x.Type())
		}
		return bad
	}

	mode := c.optionalReceiverMode(o.Elem, sel.Name)
	loanCount := len(c.loans)
	defer func() { c.loans = c.loans[:loanCount] }()
	switch mode {
	case "*":
		if sel.Name == "filter" && o.Elem.Kind() == ir.KArray && c.iterableExtension(o.Elem, sel.Name) {
			x = c.filterReceiver(x, sel.X.ExprPos())
		} else if c.iterableExtension(o.Elem, sel.Name) {
			x = c.consumeCursor(x, transferPurpose{kind: moveTraversal}, sel.Pos)
		} else if sel.Name == "dispose" && builtinDispose(o.Elem) {
			x = c.disposeReceiver(x, sel.Pos)
		} else {
			x = c.consume(x, callArgument(sel.Name), sel.Pos)
		}
	case "&":
		if ir.OptionalReadLoan(x) {
			c.errf(sel.Pos, "es una vista de lectura; usa clone para modificarla")
			return bad
		}
		if root(x) != nil {
			c.mutable(&ir.Unwrap{X: x}, sel.Pos)
		}
		fallthrough
	default:
		if v, path := place(x); v != nil {
			c.checkLoans(v, path, mode, sel.Pos)
			c.loans = append(c.loans, loan{v: v, path: path, mode: mode})
		}
	}

	before := c.st.copy()
	c.push()
	bind := c.declare(c.freshName("optional"), sel.Pos, o.Elem, false)
	if mode == "*" && o.Elem.Kind() == ir.KArray {
		for _, dep := range c.memoryDeps(x) {
			bind.MemoryBacked = bind.MemoryBacked || !dep.systemMemory
		}
	}
	method := *sel
	method.Optional = false
	method.X = &syntax.Ident{Pos: sel.Pos, Name: bind.Name}
	invoke := *call
	invoke.Fun = &method
	// Con ?. la ausencia ya es nil: el get de adentro la entrega igual.
	opened := c.openGet
	c.openGet = &invoke
	defer func() { c.openGet = opened }()
	if app != nil {
		newApp := *app
		newApp.X = &method
		invoke.Fun = &newApp
	}
	body := c.call(&invoke, want)
	c.pop()
	delete(c.st.moved, bind)
	c.st = merge(before, c.st)
	if body.Type() == ir.Invalid {
		return bad
	}
	if invoked, ok := body.(*ir.Call); ok && invoked.Func.Name == "[call]" && invoked.Func.ReturnBorrow != nil && !ir.IsCloneable(body.Type()) {
		c.errf(sel.Pos, "el resultado prestado no puede clonarse; comprueba el opcional con if antes de llamar")
		return bad
	}
	bind.Borrowed = mode != "*"
	bind.ViewElement = o.Elem == ir.String && ir.OptionalReadLoan(x)
	b, loans := c.viewOf(body)
	borrowed := b != nil && !b.Mutable && (ir.OptionalReadLoan(body) || !copiesByValue(body.Type()))
	// El resultado de get ya es Option<&T>; no se presta el temporal del match.
	readView := borrowed && !b.Mixed && mode == "" && (body.Type() == ir.String || ir.OptionalReadLoan(body)) && len(loans) == 1 && loans[0].v == bind
	if borrowed && !readView && c.cloning != call {
		c.needClone(nil, call.Pos, "la llamada opcional devuelve una vista")
	}
	return &ir.OptionalCall{X: x, Bind: bind, Body: body, Mode: mode, ReadView: readView, Borrowed: borrowed, Exclusive: exclusiveResult(body) != nil}
}

func (c *checker) optionalReceiverMode(t ir.Type, name string) string {
	extension := builtinIterableExtensions[name]
	if a, ok := t.(*ir.Array); ok && name == "filter" && !ir.CollectionCopies(a.Elem) && c.iterableExtension(t, name) {
		return "*"
	}
	if extension.optionalArrayMode != "" && t.Kind() == ir.KArray && c.iterableExtension(t, name) {
		return extension.optionalArrayMode
	}
	if family, method := lookupBuiltinMethod(t, name); family.isArray() || family == builtinText || family == builtinPointer || family == builtinUninit {
		return method.mode
	}
	if fn := c.method(t, name, false); fn != nil {
		return fn.Receiver.Mode
	}
	if _, ok := t.(*ir.Async); ok && name == "result" {
		return "*"
	}
	if extension.result != nil && ir.CollectionElement(t) == nil && t.Kind() != ir.KArray && !ir.IsText(t) && c.iterableExtension(t, name) {
		if fn := c.method(t, "[iterator]", false); fn != nil {
			return fn.Receiver.Mode
		}
		// Sin fábrica, el cursor del opcional es el que avanza.
		return "*"
	}
	if field := c.invocableField(t, name); field != nil {
		if fn := c.method(field.Type, "[call]", false); fn != nil {
			return fn.Receiver.Mode
		}
	}
	return ""
}

func (c *checker) optionalCallHint(call *syntax.Call, sel *syntax.Selector, explicit []*syntax.TypeExpr) ir.Type {
	owner := c.typeHint(sel.X)
	if o, ok := owner.(*ir.Optional); ok {
		owner = o.Elem
	}
	var t ir.Type
	if owner == ir.CancelToken {
		t = cancelResult(sel.Name)
	}
	family, method := lookupBuiltinMethod(owner, sel.Name)
	if family.isArray() || family == builtinText || family == builtinTime || family == builtinPointer || family == builtinUninit {
		t = method.result(owner)
	}
	if st, ok := owner.(*ir.Struct); ok {
		if f := st.FieldByName(sel.Name); f != nil {
			if ft, ok := f.Type.(*ir.Function); ok {
				t = ft.Ret
			}
		}
	}
	if t == nil && c.iterableExtension(owner, sel.Name) {
		t = c.iterableHint(call, sel, owner)
	}
	if t == nil {
		if fn := c.method(owner, sel.Name, false); fn != nil {
			t = c.hintCall(fn, explicit, call.Args)
		} else if family == builtinNumber {
			t = method.result(owner)
		} else if field := c.invocableField(owner, sel.Name); field != nil {
			if fn := c.method(field.Type, "[call]", false); fn != nil {
				t = c.hintCall(fn, explicit, call.Args)
			}
		}
	}
	if r, ok := t.(*ir.Result); ok && sel.Name == "get" && (owner.Kind() == ir.KArray || ir.CollectionElement(owner) != nil) {
		t = r.Elem
	}
	if t == nil || t == ir.Invalid {
		return ir.Invalid
	}
	if t == ir.Void {
		return ir.Void
	}
	return ir.OptionalOf(t)
}
