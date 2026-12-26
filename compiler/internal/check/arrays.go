package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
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
		c.errf(call.Pos, "new pide { cap: n } o { len: n, fill: valor }")
		return bad
	}
	fields, ok := call.Args[0].(*syntax.GroupLit)
	if !ok {
		c.errf(call.Pos, "new pide { cap: n } o { len: n, fill: valor }")
		return bad
	}
	out := &ir.ArrayNew{T: a}
	seen := map[string]bool{}
	for _, f := range fields.Fields {
		if seen[f.Name] {
			c.errf(f.Pos, "campo %s repetido en new", f.Name)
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
				c.errf(f.Pos, "fill necesita elementos que se puedan clonar; usa un tipo sin funciones ni Yield")
			}
			out.Fill = c.containerElement(out.Fill, transferPurpose{kind: moveFill}, f.Pos)
		default:
			c.errf(f.Pos, "new de array no tiene el campo %s", f.Name)
		}
	}
	if out.Cap != nil && (out.Len != nil || out.Fill != nil) {
		c.errf(call.Pos, "new usa cap o len con fill; no se mezclan")
	}
	if out.Len != nil && out.Fill == nil {
		c.errf(call.Pos, "new con len necesita fill explícito; no hay cero automático")
	}
	if out.Fill != nil && out.Len == nil {
		c.errf(call.Pos, "new con fill necesita len")
	}
	if out.Cap == nil && out.Len == nil {
		c.errf(call.Pos, "new necesita cap o len con fill")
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
		c.errf(p, "es una vista; usa &T[] o *T[] (%s es una vista de lectura; préstamo)", v.Name)
	} else {
		c.errf(p, "es una vista; usa &T[] o *T[] (préstamo de lectura)")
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
			c.errf(call.Pos, "len() pide 0 argumentos")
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
		c.errf(call.Pos, "%s necesita al menos un elemento; agrega un valor", sel.Name)
		return bad
	}
	if len(call.Args) < fixed || !variadic && len(call.Args) != fixed {
		c.errf(call.Pos, "%s pide %d argumento(s)", sel.Name, fixed)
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
						c.errf(spread.Pos, "spread necesita elementos que se puedan clonar al repetir el mismo arreglo")
					} else {
						c.needClone(v, spread.X.ExprPos(), "el arreglo no puede moverse dentro de sí mismo")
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
			c.errf(arg.ExprPos(), "argumento de %s: se esperaba %s, llegó %s", sel.Name, want, v.Type())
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

func (c *checker) fixedArrayCall(call *syntax.Call, sel *syntax.Selector, x ir.Expr, a *ir.Array, method builtinMethod) ir.Expr {
	name := sel.Name
	if len(call.Args) != len(method.params) {
		c.errf(call.Pos, "%s() pide %d argumento(s)", name, len(method.params))
		return bad
	}
	if name != "swap" {
		c.syncClone(a.Elem, sel.Pos)
	}
	if name != "swap" && !ir.IsCloneable(a.Elem) {
		c.errf(sel.Pos, "%s necesita elementos que se puedan clonar; usa un tipo sin funciones ni Yield", name)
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
				c.errf(arg.ExprPos(), "copyFrom necesita dos arreglos del mismo largo: %s y %s", a, src)
				return bad
			}
		}
		c.assignable(v, want, arg.ExprPos())
		if name == "fill" {
			v = c.consume(v, transferPurpose{kind: moveFill}, arg.ExprPos())
		}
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
		c.errf(e.Pos, "as a %s necesita %s, llegó %s", target, source, x.Type())
		return bad
	}
	if !ir.CollectionCopies(target.Elem) {
		x = c.consume(x, transferPurpose{kind: moveFixedCast, name: "la conversión a " + target.String(), argument: true}, e.X.ExprPos())
	}
	return &ir.ArrayCall{X: x, Name: "as", T: ir.ResultOf(target), Pos: ir.SourcePos{Line: e.Pos.Line, Col: e.Pos.Col}}
}

func (c *checker) iterableCall(call *syntax.Call, sel *syntax.Selector) ir.Expr {
	return c.iterableCallResolved(call, sel, c.expr(sel.X, ir.Invalid))
}

func (c *checker) sortOrder(elem ir.Type, pos syntax.Pos) (*ir.Func, bool) {
	if ir.IsBuiltinOrdered(elem) {
		return nil, true
	}
	if fn := c.method(elem, "[<]", false); fn != nil && len(fn.Params) == 1 &&
		fn.Receiver.Mode == "" && fn.Params[0].Mode == "" && fn.Params[0].Type == elem {
		c.checkUnsafeCall(fn, pos)
		c.memberVisible(fn.Vis, elem, pos, "protocolo [<]")
		return fn, true
	}
	c.errf(pos, "sort necesita elementos con un orden definido; usa enteros, rune, text o un protocolo [<] de lectura")
	return nil, false
}

func (c *checker) iterableCallResolved(call *syntax.Call, sel *syntax.Selector, x ir.Expr) ir.Expr {
	method := builtinIterableExtensions[sel.Name]
	sort := sel.Name == "sort"
	elem := c.extensionElement(x.Type())
	if elem == nil {
		c.errf(sel.Pos, "%s necesita Iterable<T>, llegó %s", sel.Name, x.Type())
		return bad
	}
	var order *ir.Func
	if sort {
		if len(call.Args) != method.arity {
			c.errf(call.Pos, "sort() pide 0 argumentos; quita los argumentos")
			return bad
		}
		var ok bool
		order, ok = c.sortOrder(elem, sel.Pos)
		if !ok {
			return bad
		}
		if x.Type().Kind() == ir.KArray {
			if !c.mutablePlace(x, sel.Pos, "[]") {
				return bad
			}
			c.usePlace(x, call.Pos)
			return &ir.ArrayCall{X: x, Name: sel.Name, T: method.result(x.Type(), elem, nil), Order: order, Pos: ir.SourcePos{Line: sel.Pos.Line, Col: sel.Pos.Col}}
		}
	} else if len(call.Args) != method.arity {
		c.errf(call.Pos, "%s pide un argumento", sel.Name)
		return bad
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
	if (sort || sel.Name == "filter") && ir.CollectionElement(x.Type()) != nil && !ir.CollectionCopies(elem) {
		out.T = ir.Instantiate(ir.Filtered, []ir.Type{elem})
	}
	if sort {
		out.Order = order
		return out
	}
	arg := call.Args[0]
	switch sel.Name {
	case "get":
		out.Arg = c.expr(arg, ir.Usize)
		c.assignable(out.Arg, ir.Usize, arg.ExprPos())
	case "contains":
		out.Arg = c.expr(arg, elem)
		c.assignable(out.Arg, elem, arg.ExprPos())
		out.Equality = c.method(elem, "[==]", false)
		equatable := ir.IsPrimitive(elem) || elem.Kind() == ir.KEnum || elem.Kind() == ir.KUnion && elem.(*ir.Union).LiteralOnly()
		if tp, ok := elem.(*ir.TypeParam); ok {
			equatable = tp.Has("Equatable")
		}
		if !equatable && out.Equality == nil && ir.IsCollectionView(x.Type()) {
			equatable = c.collectionIssue(elem, false, sel.Pos) == ""
		}
		if out.Equality != nil {
			c.checkUnsafeCall(out.Equality, sel.Pos)
			c.memberVisible(out.Equality.Vis, elem, sel.Pos, "protocolo [==]")
		} else if !equatable {
			c.errf(sel.Pos, "contains necesita == para %s", elem)
		}
	case "map", "filter":
		ret := ir.Invalid
		if sel.Name == "filter" {
			ret = ir.Bool
		}
		out.Arg = c.expr(arg, ir.FunctionOf([]*ir.Var{{Type: elem}}, ret, "&"))
		ft, ok := out.Arg.Type().(*ir.Function)
		if !ok {
			c.errf(arg.ExprPos(), "%s necesita una función", sel.Name)
			return bad
		}
		if len(ft.Params) != 1 || ft.Params[0].Type != elem || ft.Params[0].Mode != "" || ft.Mode == "*" {
			c.errf(arg.ExprPos(), "%s necesita una función que lea un elemento %s", sel.Name, elem)
			return bad
		}
		if ft.Mode == "&" {
			c.mutable(out.Arg, arg.ExprPos())
		}
		c.borrowArrow(out.Arg, arg.ExprPos())
		if sel.Name == "filter" {
			c.assignable(&ir.Const{T: ft.Ret}, ir.Bool, arg.ExprPos())
		} else {
			if ft.ReturnBorrow != nil {
				c.callbackCloneError(out.Arg, arg.ExprPos())
			}
			if ft.CursorBorrow != nil {
				c.errf(arg.ExprPos(), "map no puede guardar un iterador que presta el elemento temporal; recórrelo dentro de un for")
				return bad
			}
			if ft.Ret == ir.Void || ft.Ret == ir.Invalid {
				c.errf(arg.ExprPos(), "map necesita una función que devuelva un valor")
				return bad
			}
			out.T = method.result(x.Type(), elem, ft.Ret)
		}
	}
	return out
}

func (c *checker) iterableHint(call *syntax.Call, sel *syntax.Selector, t ir.Type) ir.Type {
	elem := c.extensionElement(t)
	if elem == nil {
		return ir.Invalid
	}
	method := builtinIterableExtensions[sel.Name]
	if (sel.Name == "sort" || sel.Name == "filter") && ir.CollectionElement(t) != nil && !ir.CollectionCopies(elem) {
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
