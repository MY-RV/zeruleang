package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

func arrayTypeExpr(x syntax.Expr) *syntax.TypeExpr {
	switch x := x.(type) {
	case *syntax.ArrayType:
		if elem := arrayTypeExpr(x.Elem); elem != nil {
			return &syntax.TypeExpr{Pos: x.Pos, Elem: elem}
		}
	case *syntax.Ident:
		return &syntax.TypeExpr{Pos: x.Pos, Name: x.Name}
	case *syntax.TypeApply:
		if id, ok := x.X.(*syntax.Ident); ok {
			return &syntax.TypeExpr{Pos: x.Pos, Name: id.Name, Args: x.Args}
		}
	}
	return nil
}
func (c *checker) arrayConstructor(sel *syntax.Selector) *syntax.TypeExpr {
	if !sel.Associated || sel.Name != "new" {
		return nil
	}
	if _, ok := sel.X.(*syntax.ArrayType); ok {
		return arrayTypeExpr(sel.X)
	}
	if app, ok := sel.X.(*syntax.TypeApply); ok {
		if c.languageName(app.X) == "Array" {
			return arrayTypeExpr(app)
		}
	}
	return nil
}
func (c *checker) arrayNew(call *syntax.Call, te *syntax.TypeExpr) ir.Expr {
	a, ok := c.resolveType(te).(*ir.Array)
	if !ok {
		return bad
	}
	if len(call.Args) != 1 {
		c.errf(call.Pos, "new needs { cap: n } or { len: n, fill: value }")
		return bad
	}
	fields, ok := call.Args[0].(*syntax.GroupLit)
	if !ok {
		c.errf(call.Pos, "new needs { cap: n } or { len: n, fill: value }")
		return bad
	}
	out := &ir.ArrayNew{T: a}
	seen := map[string]bool{}
	for _, f := range fields.Fields {
		if seen[f.Name] {
			c.errf(f.Pos, "duplicate field %s in new", f.Name)
		}
		seen[f.Name] = true
		switch f.Name {
		case "cap":
			out.Cap = c.expr(f.Value, ir.Usize)
			c.assignable(out.Cap, ir.Usize, f.Pos)
		case "len":
			out.Len = c.expr(f.Value, ir.Usize)
			c.assignable(out.Len, ir.Usize, f.Pos)
		case "fill":
			out.Fill = c.expr(f.Value, a.Elem)
			c.assignable(out.Fill, a.Elem, f.Pos)
			c.syncClone(a.Elem, f.Pos)
			if !ir.IsCloneable(a.Elem) {
				c.errf(f.Pos, "fill needs cloneable elements, but %s cannot be cloned; initialize each element separately", a.Elem)
			}
			out.Fill = c.containerElement(out.Fill, transferPurpose{kind: moveFill}, f.Pos)
		default:
			c.errf(f.Pos, "array new has no field %s", f.Name)
		}
	}
	if out.Cap != nil && (out.Len != nil || out.Fill != nil) {
		c.errf(call.Pos, "new takes either cap or len with fill")
	}
	if out.Len != nil && out.Fill == nil {
		c.errf(call.Pos, "new with len needs an explicit fill; there is no implicit zero value")
	}
	if out.Fill != nil && out.Len == nil {
		c.errf(call.Pos, "new with fill needs len")
	}
	if out.Cap == nil && out.Len == nil {
		c.errf(call.Pos, "new needs cap or len with fill")
	}
	return out
}
func (c *checker) iterableExtension(t ir.Type, name string) bool {
	method := builtinIterableExtensions[name]
	if method.result == nil || t == ir.UTF || method.excludesFixedArray && ir.IsFixedArray(t) {
		return false
	}
	if ir.IsText(t) {
		return method.text && c.method(t, name, false) == nil
	}
	return c.method(t, name, false) == nil && (c.iterElement(t, true) != nil || c.iterElement(t, false) != nil)
}

func (c *checker) extensionElement(t ir.Type) ir.Type {
	if ir.IsText(t) {
		return ir.TextUnit(t)
	}
	if elem := c.iterElement(t, true); elem != nil {
		return elem
	}
	return c.iterElement(t, false)
}

// Array views expose elements and len, never the owning header. The same rule
// covers direct slices, borrowed parameters, and locals that preserve a view.
func (c *checker) arrayViewError(x ir.Expr, p syntax.Pos) {
	if v := root(x); v != nil && v.IsView {
		c.errf(p, "this is a view; use &T[] or *T[] (%s is a borrowed read view)", v.Name)
	} else {
		c.errf(p, "this is a view; use &T[] or *T[] (read borrow)")
	}
}
func (c *checker) arrayCapability(x ir.Expr, p syntax.Pos) bool {
	if v := root(x); v != nil && v.Variadic && v.VariadicMode == "&" && x.Type().Kind() != ir.KArray {
		return true
	}
	for x != nil {
		if _, slice := x.(*ir.Slice); slice && x.Type().Kind() == ir.KArray {
			c.arrayViewError(x, p)
			return false
		}
		if x.Type().Kind() == ir.KArray {
			if view, _ := c.viewOf(x); view != nil && !view.Mutable && !lockedPlace(x) && !throughExclusive(x) && !ir.ContainsExclusive(x.Type()) {
				c.arrayViewError(x, p)
				return false
			}
			if v := root(x); v != nil && v.Type.Kind() == ir.KArray && (v.Variadic || v.IsView && !v.MutableView || v.Borrowed || v.Param && v.Mode == "") {
				c.arrayViewError(x, p)
				return false
			}
		}
		switch node := x.(type) {
		case *ir.Index:
			x = node.X
		case *ir.FieldRef:
			x = node.X
		case *ir.Unwrap:
			x = node.X
		default:
			return true
		}
	}
	return true
}

func (c *checker) arrayCall(call *syntax.Call, sel *syntax.Selector) ir.Expr {
	return c.arrayCallResolved(call, sel, c.expr(sel.X, ir.Invalid))
}
func (c *checker) arrayCallResolved(call *syntax.Call, sel *syntax.Selector, x ir.Expr) ir.Expr {
	a, ok := x.Type().(*ir.Array)
	if !ok {
		return bad
	}
	_, method := lookupBuiltinMethod(a, sel.Name)
	if sel.Name == "len" {
		if len(call.Args) != len(method.params) {
			c.errf(call.Pos, "len() takes 0 arguments")
			return bad
		}
		return &ir.Len{X: x}
	}
	if a.Len != nil {
		return c.fixedArrayCall(call, sel, x, a, method)
	}
	if !c.arrayCapability(x, sel.Pos) {
		return bad
	}
	if method.mode == "&" || method.result == nil {
		c.mutable(x, sel.Pos)
	}
	defer c.hold(x)()
	out := &ir.ArrayCall{X: x, Name: sel.Name, T: method.returnType(a), Pos: ir.SourcePos{Line: sel.Pos.Line, Col: sel.Pos.Col}}
	variadic := method.variadic != nil
	fixed := len(method.params)
	if variadic && len(call.Args) <= fixed {
		c.errf(call.Pos, "%s needs at least one element; add a value", sel.Name)
		return bad
	}
	if len(call.Args) < fixed || !variadic && len(call.Args) != fixed {
		c.errf(call.Pos, "%s takes %d argument(s)", sel.Name, fixed)
		return bad
	}
	for i, arg := range call.Args {
		if i < fixed {
			want := method.params[i](a)
			v := c.expr(arg, want)
			c.assignable(v, want, arg.ExprPos())
			out.Args = append(out.Args, v)
			continue
		}
		if spread, ok := arg.(*syntax.Spread); ok {
			v := c.expr(spread.X, a)
			c.assignable(v, a, spread.Pos)
			if v.Type() == a && !ir.IsCopy(a.Elem) {
				rv, pv := place(v)
				rx, px := place(x)
				if rv != nil && rv == rx && pv == px {
					if !ir.IsCloneable(a.Elem) {
						c.errf(spread.Pos, "spread needs cloneable elements when repeating the same array")
					} else {
						c.needClone(v, spread.X.ExprPos(), "cannot move an array into itself")
					}
				} else {
					v = c.consume(v, transferPurpose{kind: moveArgument, name: sel.Name}, spread.X.ExprPos())
				}
			}
			out.Args = append(out.Args, v)
			continue
		}
		want := method.variadic(a)
		v := c.expr(arg, want)
		if v.Type() != ir.Invalid && v.Type() != want {
			c.errf(arg.ExprPos(), "argument to %s: expected %s, got %s", sel.Name, want, v.Type())
		} else {
			c.assignable(v, want, arg.ExprPos())
		}
		v = c.containerElement(v, transferPurpose{kind: moveArgument, name: sel.Name, argument: true}, arg.ExprPos())
		literal := &ir.ArrayLit{SingleArg: true, T: a, Elems: []ir.Expr{v}}
		if ref, ok := x.(*ir.VarRef); ok {
			c.bindContainer(ref.Var, literal)
		}
		out.Args = append(out.Args, literal)
	}
	c.usePlace(x, call.Pos)
	return out
}

// arrayNamespace revisa las funciones de Array que no pertenecen a un arreglo.
func (c *checker) arrayNamespace(call *syntax.Call, sel *syntax.Selector, explicit []*syntax.TypeExpr) ir.Expr {
	if sel.Name != "fill" && sel.Name != "join" {
		return nil
	}
	if len(explicit) != 0 {
		c.errf(sel.Pos, "Array:%s takes no type arguments", sel.Name)
		return bad
	}
	if sel.Name == "join" {
		return c.joinCall(call, sel)
	}
	if len(call.Args) != 2 {
		c.errf(call.Pos, "Array:fill needs an array and a value")
		return bad
	}
	x := c.expr(call.Args[0], ir.Invalid)
	a, ok := x.Type().(*ir.Array)
	if !ok {
		if x.Type() != ir.Invalid {
			c.errf(call.Args[0].ExprPos(), "Array:fill needs an array; got %s", x.Type())
		}
		return bad
	}
	c.syncClone(a.Elem, sel.Pos)
	if !ir.IsCloneable(a.Elem) {
		c.errf(sel.Pos, "Array:fill needs elements that can be cloned, but %s cannot be cloned; assign each element separately", a.Elem)
		return bad
	}
	if a.Len == nil && !c.arrayCapability(x, call.Args[0].ExprPos()) || !c.mutablePlace(x, call.Args[0].ExprPos(), "[]") {
		return bad
	}
	defer c.hold(x)()
	v := c.expr(call.Args[1], a.Elem)
	c.assignable(v, a.Elem, call.Args[1].ExprPos())
	v = c.consume(v, transferPurpose{kind: moveFill}, call.Args[1].ExprPos())
	c.usePlace(x, call.Pos)
	return &ir.ArrayCall{X: x, Name: "fill", Args: []ir.Expr{v}, T: ir.Void, Pos: ir.SourcePos{Line: sel.Pos.Line, Col: sel.Pos.Col}}
}

// joinCall une textos o arreglos con un separador, que solo se lee.
func (c *checker) joinCall(call *syntax.Call, sel *syntax.Selector) ir.Expr {
	text := c.languageName(sel.X) == "Text"
	name, want := "Array", "an array of arrays and a separator"
	if text {
		name, want = "Text", "a text[] and a separator"
	}
	if len(call.Args) != 2 {
		c.errf(call.Pos, "%s:join needs %s", name, want)
		return bad
	}
	hint := ir.Type(ir.Invalid)
	if text {
		hint = ir.ArrayOf(ir.String)
	}
	parts := c.expr(call.Args[0], hint)
	if parts.Type() == ir.Invalid {
		return bad
	}
	outer, ok := parts.Type().(*ir.Array)
	if text {
		ok = ok && outer.Elem == ir.String
	} else if ok {
		_, ok = outer.Elem.(*ir.Array)
	}
	if !ok {
		c.errf(call.Args[0].ExprPos(), "%s:join needs %s; got %s", name, want, parts.Type())
		return bad
	}
	defer c.hold(parts)()
	target := ir.Type(ir.String)
	if !text {
		elem := outer.Elem.(*ir.Array).Elem
		target = ir.ArrayOf(elem)
		c.syncClone(elem, sel.Pos)
		if !ir.IsCloneable(elem) {
			c.errf(sel.Pos, "Array:join needs elements that can be cloned")
			return bad
		}
	}
	sep := c.expr(call.Args[1], target)
	c.assignable(sep, target, call.Args[1].ExprPos())
	return &ir.ArrayCall{X: parts, Name: "join", Args: []ir.Expr{sep}, T: target, Pos: ir.SourcePos{Line: sel.Pos.Line, Col: sel.Pos.Col}}
}

func (c *checker) fixedArrayCall(call *syntax.Call, sel *syntax.Selector, x ir.Expr, a *ir.Array, method builtinMethod) ir.Expr {
	name := sel.Name
	if len(call.Args) != len(method.params) {
		c.errf(call.Pos, "%s() takes %d argument(s)", name, len(method.params))
		return bad
	}
	if name != "swap" {
		c.syncClone(a.Elem, sel.Pos)
	}
	if name != "swap" && !ir.IsCloneable(a.Elem) {
		c.errf(sel.Pos, "%s needs cloneable elements; use a type without functions or Yield", name)
		return bad
	}
	if (method.mode == "&" || method.result == nil) && !c.mutablePlace(x, sel.Pos, "[]") {
		return bad
	}
	defer c.hold(x)()
	out := &ir.ArrayCall{X: x, Name: name, T: method.returnType(a), Pos: ir.SourcePos{Line: sel.Pos.Line, Col: sel.Pos.Col}}
	for i, arg := range call.Args {
		want := method.params[i](a)
		v := c.expr(arg, want)
		if src, ok := v.Type().(*ir.Array); name == "copyFrom" && ok {
			if src.Len == nil {
				want = ir.ArrayOf(a.Elem)
			} else if src.Len != a.Len {
				c.errf(arg.ExprPos(), "copyFrom needs two arrays of the same length: %s and %s", a, src)
				return bad
			}
		}
		c.assignable(v, want, arg.ExprPos())
		out.Args = append(out.Args, v)
	}
	c.usePlace(x, call.Pos)
	return out
}

func (c *checker) fixedArrayAs(e *syntax.AsExpr, target *ir.Array) ir.Expr {
	source := ir.ArrayOf(target.Elem)
	x := c.expr(e.X, source)
	if x.Type() == ir.Invalid {
		return bad
	}
	if x.Type() != source {
		c.errf(e.Pos, "as %s needs %s, got %s", target, source, x.Type())
		return bad
	}
	if !ir.CollectionCopies(target.Elem) {
		x = c.consume(x, transferPurpose{kind: moveFixedCast, name: "conversion to " + target.String(), argument: true}, e.X.ExprPos())
	}
	return &ir.ArrayCall{X: x, Name: "as", T: ir.ResultOf(target), Pos: ir.SourcePos{Line: e.Pos.Line, Col: e.Pos.Col}}
}

func (c *checker) iterableCall(call *syntax.Call, sel *syntax.Selector) ir.Expr {
	return c.iterableCallResolved(call, sel, c.expr(sel.X, ir.Invalid))
}

func (c *checker) sortOrder(elem ir.Type, name string, pos syntax.Pos) (*ir.Func, bool) {
	if ir.IsBuiltinOrdered(elem) {
		return nil, true
	}
	if fn := c.method(elem, "[<]", false); fn != nil && len(fn.Params) == 1 &&
		fn.Receiver.Mode == "" && fn.Params[0].Mode == "" && fn.Params[0].Type == elem {
		c.checkUnsafeCall(fn, pos)
		c.memberVisible(fn.Vis, elem, pos, "protocol [<]")
		return fn, true
	}
	c.errf(pos, "%s needs elements with a defined order; pass a comparison (a, b) => bool, or use integers, rune, text or a read-only [<] protocol", name)
	return nil, false
}

func (c *checker) iterableCallResolved(call *syntax.Call, sel *syntax.Selector, x ir.Expr) ir.Expr {
	method := builtinIterableExtensions[sel.Name]
	sort := sel.Name == "sort" || sel.Name == "toSorted"
	elem := c.extensionElement(x.Type())
	if elem == nil {
		c.errf(sel.Pos, "%s needs Iterable<T>, got %s", sel.Name, x.Type())
		return bad
	}
	if n := len(call.Args); n != method.arity && !(method.optional && n == 1) {
		if method.optional {
			c.errf(call.Pos, "%s() takes at most one comparison (a, b) => bool", sel.Name)
		} else {
			c.errf(call.Pos, "%s takes one argument", sel.Name)
		}
		return bad
	}
	var order *ir.Func
	var compare ir.Expr
	if sort {
		if sel.Name == "toSorted" || x.Type().Kind() != ir.KArray {
			c.syncClone(elem, sel.Pos)
			if !ir.IsCloneable(elem) {
				if x.Type().Kind() == ir.KArray {
					c.errf(sel.Pos, "toSorted cannot clone %s; use sort on a mutable array with a suitable comparison", elem)
				} else {
					c.errf(sel.Pos, "sort needs a mutable array and toSorted cannot clone %s; collect cloneable values in an array first", elem)
				}
				return bad
			}
		}
		if len(call.Args) == 0 {
			var ok bool
			order, ok = c.sortOrder(elem, sel.Name, sel.Pos)
			if !ok {
				return bad
			}
		}
	}
	if sel.Name == "sort" {
		if x.Type().Kind() != ir.KArray {
			c.errf(sel.Pos, "sort orders an array in place; use toSorted() to get a new one")
			return bad
		}
		if !c.mutablePlace(x, sel.Pos, "[]") {
			return bad
		}
		out := &ir.ArrayCall{X: x, Name: sel.Name, T: ir.Void, Order: order, Pos: ir.SourcePos{Line: sel.Pos.Line, Col: sel.Pos.Col}}
		if len(call.Args) == 1 {
			release := c.hold(x)
			compare = c.elementCallback(sel.Name, call.Args[0], []ir.Type{elem, elem}, ir.Bool)
			release()
			if compare == nil {
				return bad
			}
			out.Args = []ir.Expr{compare}
		}
		c.usePlace(x, call.Pos)
		return out
	}
	var next *ir.Func
	if x.Type().Kind() != ir.KArray && !ir.IsText(x.Type()) && ir.CollectionElement(x.Type()) == nil {
		if factory := c.method(x.Type(), "[iterator]", false); factory != nil {
			x = c.protocolCall(factory, x, nil, sel.Pos)
		}
		c.checkIteration(x.Type(), false, sel.Pos, "")
		next = c.method(x.Type(), "next", false)
		x = c.consumeCursor(x, transferPurpose{kind: moveTraversal}, sel.Pos)
	}
	if sel.Name == "filter" && x.Type().Kind() == ir.KArray && !ir.CollectionCopies(elem) {
		x = c.filterReceiver(x, sel.X.ExprPos())
	}
	defer c.hold(x)()
	out := &ir.IterableCall{Next: next, X: x, Name: sel.Name, Elem: elem, T: method.result(x.Type(), elem, nil)}
	if sel.Name == "get" {
		out.T = ir.OptionalOf(elem)
	}
	if sel.Name == "filter" && ir.CollectionElement(x.Type()) != nil && !ir.CollectionCopies(elem) {
		out.T = ir.Instantiate(ir.Filtered, []ir.Type{elem})
	}
	if sort {
		out.Order = order
		if len(call.Args) == 1 {
			if out.Arg = c.elementCallback(sel.Name, call.Args[0], []ir.Type{elem, elem}, ir.Bool); out.Arg == nil {
				return bad
			}
		}
		return out
	}
	arg := call.Args[0]
	switch sel.Name {
	case "get":
		out.Arg = c.expr(arg, ir.Usize)
		c.assignable(out.Arg, ir.Usize, arg.ExprPos())
	case "contains", "indexOf":
		out.Arg = c.expr(arg, elem)
		c.assignable(out.Arg, elem, arg.ExprPos())
		out.Equality = c.method(elem, "[==]", false)
		equatable := ir.IsPrimitive(elem) || elem.Kind() == ir.KEnum || elem.Kind() == ir.KUnion && elem.(*ir.Union).LiteralOnly()
		if tp, ok := elem.(*ir.TypeParam); ok {
			equatable = tp.Has("Equatable")
		}
		if !equatable && out.Equality == nil && (ir.ComparesByParts(elem) || ir.IsCollectionView(x.Type())) {
			equatable = c.collectionIssue(elem, false, sel.Pos) == ""
		}
		if out.Equality != nil {
			c.checkUnsafeCall(out.Equality, sel.Pos)
			c.memberVisible(out.Equality.Vis, elem, sel.Pos, "protocol [==]")
		} else if !equatable {
			c.errf(sel.Pos, "%s needs == for %s", sel.Name, elem)
		}
	case "map", "filter":
		ret := ir.Invalid
		if sel.Name == "filter" {
			ret = ir.Bool
		}
		if out.Arg = c.elementCallback(sel.Name, arg, []ir.Type{elem}, ret); out.Arg == nil {
			return bad
		}
		if sel.Name == "map" {
			ft := out.Arg.Type().(*ir.Function)
			if ft.ReturnBorrow != nil {
				c.callbackCloneError(out.Arg, arg.ExprPos())
			}
			if ft.CursorBorrow != nil {
				c.errf(arg.ExprPos(), "map cannot store an iterator that borrows the temporary element; iterate over it inside a for loop")
				return bad
			}
			if ft.Ret == ir.Void || ft.Ret == ir.Invalid {
				c.errf(arg.ExprPos(), "map needs a function that returns a value")
				return bad
			}
			out.T = method.result(x.Type(), elem, ft.Ret)
		}
	}
	if sel.Name == "get" {
		return c.finishGet(call, out)
	}
	return out
}

// finishGet deja abierto el get que una declaración separa en valor y error.
// Los demás usos reciben un Result, que solo puede guardar valores propios.
func (c *checker) finishGet(call *syntax.Call, get *ir.IterableCall) ir.Expr {
	if c.openGet == call {
		return get
	}
	if ir.OptionalReadLoan(get) {
		c.needClone(get, call.Pos, "get lends the element: open it with value, error := … or use clone")
		return bad
	}
	return lookupResult(get, get)
}

func openedGet(x ir.Expr) *ir.IterableCall {
	if get, ok := x.(*ir.IterableCall); ok && get.Name == "get" {
		return get
	}
	return nil
}

func lookupResult(get *ir.IterableCall, x ir.Expr) *ir.GetResult {
	return &ir.GetResult{X: x, Get: get, Elem: get.Elem}
}

// openedMulti separa v, e := xs.get(i). El valor sigue prestado, así que no
// pasa por un Result: se guarda como cualquier préstamo y el error va aparte.
func (c *checker) openedMulti(s *syntax.MultiStmt, get *ir.IterableCall) ir.Stmt {
	if s.Group || len(s.Patterns) == 0 && len(s.Names) != 2 {
		c.errf(s.Pos, "unpack Result into two places: value and error")
		return nil
	}
	if c.editor != nil {
		c.editor.expression(s.Value, ir.ResultOf(get.Elem))
	}
	found := c.declare(c.freshName("found"), s.Pos, ir.Bool, false)
	found.Reassigned = true
	get.Found = found
	out := &ir.Sequence{Stmts: []ir.Stmt{&ir.Let{Var: found, Value: &ir.Const{T: ir.Bool, Text: "false"}}}}
	names := s.Names
	if len(s.Patterns) != 0 {
		if len(s.Patterns) != 2 || len(s.Patterns[0].Elems) != 0 || len(s.Patterns[1].Elems) != 0 {
			c.errf(s.Pos, "get opens a value and an error; take the tuple apart after checking the error")
			return nil
		}
		names = []syntax.Token{s.Patterns[0].Name, s.Patterns[1].Name}
	}
	if names[0].Text == names[1].Text && names[0].Text != "_" {
		c.errf(names[1].Pos, "%s appears twice; use distinct names", names[1].Text)
		return nil
	}
	var vars []*ir.Var
	for i, x := range []ir.Expr{get, &ir.MissingError{Get: &ir.VarRef{Var: found}, Key: get.ByKey(), T: c.errorType}} {
		n := names[i]
		if n.Text == "_" {
			// Nadie recibe el préstamo, así que no puede sobrevivir a su dueño.
			if i == 0 {
				out.Stmts = append(out.Stmts, &ir.ExprStmt{X: x, Discard: true})
			}
			continue
		}
		value := &syntax.Checked{Pos: s.Value.ExprPos(), X: x}
		var stmt ir.Stmt
		if s.Define {
			stmt = c.stmt(&syntax.DeclStmt{Pos: n.Pos, Name: n.Text, Value: value})
		} else {
			stmt = c.stmt(&syntax.AssignStmt{Pos: n.Pos, Target: &syntax.Ident{Pos: n.Pos, Name: n.Text}, Op: syntax.ASSIGN, Value: value})
		}
		if stmt == nil {
			return nil
		}
		out.Stmts = append(out.Stmts, stmt)
		if vi := c.lookup(n.Text); vi != nil {
			vars = append(vars, vi.v)
		}
	}
	// Un elemento que ya es opcional puede valer nil sin que haya error.
	if len(vars) == 2 && get.Elem.Kind() != ir.KOptional && vars[0].Type == get.T && vars[1].Type == ir.OptionalOf(c.errorType) {
		c.linkPair(vars[0], vars[1])
	}
	return out
}

// elementCallback revisa una función que solo lee elementos. ret es Invalid
// cuando el resultado lo decide la función.
func (c *checker) elementCallback(name string, arg syntax.Expr, params []ir.Type, ret ir.Type) ir.Expr {
	vars := make([]*ir.Var, len(params))
	for i, t := range params {
		vars[i] = &ir.Var{Type: t}
	}
	out := c.expr(arg, ir.FunctionOf(vars, ret, "&"))
	ft, ok := out.Type().(*ir.Function)
	if !ok {
		c.errf(arg.ExprPos(), "%s needs a function", name)
		return nil
	}
	valid := len(ft.Params) == len(params) && ft.Mode != "*"
	for i := 0; valid && i < len(params); i++ {
		valid = ft.Params[i].Type == params[i] && ft.Params[i].Mode == ""
	}
	if !valid {
		if len(params) == 1 {
			c.errf(arg.ExprPos(), "%s needs a function that reads an element of type %s", name, params[0])
		} else {
			c.errf(arg.ExprPos(), "%s needs a function that reads two %s elements", name, params[0])
		}
		return nil
	}
	if ft.Mode == "&" {
		c.mutable(out, arg.ExprPos())
	}
	c.borrowArrow(out, arg.ExprPos())
	if ret != ir.Invalid {
		c.assignable(&ir.Const{T: ft.Ret}, ret, arg.ExprPos())
	}
	return out
}

func (c *checker) iterableHint(call *syntax.Call, sel *syntax.Selector, t ir.Type) ir.Type {
	elem := c.extensionElement(t)
	if elem == nil {
		return ir.Invalid
	}
	method := builtinIterableExtensions[sel.Name]
	if sel.Name == "get" && c.openGet == call {
		return ir.OptionalOf(elem)
	}
	if sel.Name == "filter" && ir.CollectionElement(t) != nil && !ir.CollectionCopies(elem) {
		return ir.Instantiate(ir.Filtered, []ir.Type{elem})
	}
	if result := method.result(t, elem, nil); result != nil {
		return result
	}
	if len(call.Args) != method.arity {
		return ir.Invalid
	}
	if rt := c.mathCallbackResult(call.Args[0], elem); rt != nil {
		if rt == ir.Invalid {
			return rt
		}
		return method.result(t, elem, rt)
	}
	if arrow, ok := call.Args[0].(*syntax.Arrow); ok {
		if arrow.Ret != nil {
			return method.result(t, elem, c.resolveType(arrow.Ret))
		}
		saved := c.scope
		c.scope = &scope{parent: saved, vars: map[string]*varInfo{}}
		defer func() { c.scope = saved }()
		for _, p := range arrow.Params {
			pt := elem
			if p.Type != nil {
				pt = c.resolveType(p.Type)
			}
			c.scope.vars[p.Name] = &varInfo{v: &ir.Var{Name: p.Name, Type: pt, Param: true}, pos: p.Pos}
		}
		if arrow.Value != nil {
			if ret := c.typeHint(arrow.Value); ret != ir.Invalid {
				return method.result(t, elem, ret)
			}
		}
		if arrow.Body != nil {
			for _, s := range arrow.Body.Stmts {
				if ret, ok := s.(*syntax.ReturnStmt); ok && ret.Value != nil {
					if rt := c.typeHint(ret.Value); rt != ir.Invalid {
						return method.result(t, elem, rt)
					}
				}
			}
		}
	}
	if ft, ok := c.typeHint(call.Args[0]).(*ir.Function); ok {
		return method.result(t, elem, ft.Ret)
	}
	if id, ok := call.Args[0].(*syntax.Ident); ok {
		if fn := c.funcs[id.Name]; fn != nil {
			return method.result(t, elem, fn.Ret)
		}
	}
	return ir.Invalid
}
