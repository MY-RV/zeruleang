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
			if !ir.IsCloneable(a.Elem) {
				c.errf(f.Pos, "fill necesita elementos que se puedan clonar; usa un tipo sin funciones ni Yield")
			}
			out.Fill = c.consume(out.Fill, "fill", f.Pos)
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
func arrayMethodType(name string, a *ir.Array) ir.Type {
	if a.Len != nil {
		switch name {
		case "len":
			return ir.Usize
		case "fill", "swap", "copyFrom":
			return ir.Void
		case "toArray":
			return ir.ArrayOf(a.Elem)
		}
		return nil
	}
	switch name {
	case "len", "cap":
		return ir.Usize
	case "push", "pushStart", "pushAt", "reserve", "clear":
		return ir.Void
	case "pop", "popStart", "popAt":
		return a.Elem
	case "tryPop", "tryPopStart":
		return ir.ResultOf(a.Elem)
	}
	return nil
}
func iterableMethod(name string) bool {
	return name == "get" || name == "contains" || name == "map" || name == "filter" || name == "sort"
}

func (c *checker) iterableExtension(t ir.Type, name string) bool {
	if t == ir.UTF || name == "filter" && ir.IsFixedArray(t) {
		return false
	}
	if ir.IsText(t) {
		return (name == "map" || name == "filter" || name == "sort") && c.method(t, name, false) == nil
	}
	return iterableMethod(name) && c.method(t, name, false) == nil && (c.iterElement(t, true) != nil || c.iterElement(t, false) != nil)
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
			if view, _ := c.viewOf(x); view != nil {
				c.arrayViewError(x, p)
				return false
			}
			if v := root(x); v != nil && v.Type.Kind() == ir.KArray && (v.Variadic || v.IsView || v.Borrowed || v.Param && v.Mode == "") {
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
	return c.arrayCallResolved(call, sel, c.readShared(c.expr(sel.X, ir.Invalid), sel.Pos))
}
func (c *checker) arrayCallResolved(call *syntax.Call, sel *syntax.Selector, x ir.Expr) ir.Expr {
	a, ok := x.Type().(*ir.Array)
	if !ok {
		return bad
	}
	if sel.Name == "len" {
		if len(call.Args) != 0 {
			c.errf(call.Pos, "len() pide 0 argumentos")
			return bad
		}
		return &ir.Len{X: x}
	}
	if a.Len != nil {
		return c.fixedArrayCall(call, sel, x, a)
	}
	if !c.arrayCapability(x, sel.Pos) {
		return bad
	}
	if sel.Name != "cap" {
		c.mutable(x, sel.Pos)
	}
	defer c.hold(x)()
	out := &ir.ArrayCall{X: x, Name: sel.Name, T: arrayMethodType(sel.Name, a), Pos: ir.SourcePos{Line: sel.Pos.Line, Col: sel.Pos.Col}}
	variadic := sel.Name == "push" || sel.Name == "pushStart" || sel.Name == "pushAt"
	fixed := 0
	if sel.Name == "pushAt" || sel.Name == "popAt" || sel.Name == "reserve" {
		fixed = 1
	}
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
			v := c.expr(arg, ir.Usize)
			c.assignable(v, ir.Usize, arg.ExprPos())
			out.Args = append(out.Args, v)
			continue
		}
		if spread, ok := arg.(*syntax.Spread); ok {
			v := c.expr(spread.X, a)
			c.assignable(v, a, spread.Pos)
			if v.Type() == a && !ir.IsCloneable(a.Elem) {
				c.errf(spread.Pos, "spread necesita elementos que se puedan clonar; usa un tipo sin funciones ni Yield")
			}
			// Spread reads the source and copies its elements, like passing a variadic view.
			out.Args = append(out.Args, &ir.Clone{X: v})
			continue
		}
		v := c.expr(arg, a.Elem)
		if v.Type() != ir.Invalid && v.Type() != a.Elem {
			c.errf(arg.ExprPos(), "argumento de %s: se esperaba %s, llegó %s", sel.Name, a.Elem, v.Type())
		} else {
			c.assignable(v, a.Elem, arg.ExprPos())
		}
		v = c.consumeCall(v, sel.Name, arg.ExprPos())
		out.Args = append(out.Args, &ir.ArrayLit{T: a, Elems: []ir.Expr{v}})
	}
	c.usePlace(x, call.Pos)
	return out
}

func (c *checker) fixedArrayCall(call *syntax.Call, sel *syntax.Selector, x ir.Expr, a *ir.Array) ir.Expr {
	name := sel.Name
	var params []ir.Type
	switch name {
	case "fill":
		params = []ir.Type{a.Elem}
	case "copyFrom":
		params = []ir.Type{a}
	case "swap":
		params = []ir.Type{ir.Usize, ir.Usize}
	}
	if len(call.Args) != len(params) {
		c.errf(call.Pos, "%s() pide %d argumento(s)", name, len(params))
		return bad
	}
	if name != "swap" && !ir.IsCloneable(a.Elem) {
		c.errf(sel.Pos, "%s necesita elementos que se puedan clonar; usa un tipo sin funciones ni Yield", name)
		return bad
	}
	if name != "toArray" && !c.mutable(x, sel.Pos) {
		return bad
	}
	defer c.hold(x)()
	out := &ir.ArrayCall{X: x, Name: name, T: arrayMethodType(name, a), Pos: ir.SourcePos{Line: sel.Pos.Line, Col: sel.Pos.Col}}
	for i, arg := range call.Args {
		want := params[i]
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
			v = c.consume(v, "fill", arg.ExprPos())
		}
		out.Args = append(out.Args, v)
	}
	c.usePlace(x, call.Pos)
	return out
}

func (c *checker) fixedArrayAs(e *syntax.AsExpr, target *ir.Array) ir.Expr {
	source := ir.ArrayOf(target.Elem)
	x := c.readShared(c.expr(e.X, source), e.X.ExprPos())
	if x.Type() == ir.Invalid {
		return bad
	}
	if x.Type() != source {
		c.errf(e.Pos, "as a %s necesita %s, llegó %s", target, source, x.Type())
		return bad
	}
	if !ir.IsCloneable(target.Elem) {
		c.errf(e.Pos, "as a %s necesita elementos que se puedan clonar; usa un tipo sin funciones ni Yield", target)
		return bad
	}
	return &ir.ArrayCall{X: x, Name: "as", T: ir.ResultOf(target), Pos: ir.SourcePos{Line: e.Pos.Line, Col: e.Pos.Col}}
}

func mappedArray(source, elem ir.Type) *ir.Array {
	if a, ok := source.(*ir.Array); ok && a.Len != nil {
		return ir.FixedArrayOf(elem, a.Len)
	}
	return ir.ArrayOf(elem)
}

func (c *checker) iterableCall(call *syntax.Call, sel *syntax.Selector) ir.Expr {
	return c.iterableCallResolved(call, sel, c.readShared(c.expr(sel.X, ir.Invalid), sel.Pos))
}

func (c *checker) sortOrder(elem ir.Type, pos syntax.Pos) (*ir.Func, bool) {
	if ir.IsInt(elem) || elem == ir.Rune || elem == ir.String {
		return nil, true
	}
	if fn := c.method(elem, "[<]", false); fn != nil && len(fn.Params) == 1 &&
		fn.Receiver.Mode == "" && fn.Params[0].Mode == "" && fn.Params[0].Type == elem {
		c.memberVisible(fn.Vis, elem, pos, "protocolo [<]")
		return fn, true
	}
	c.errf(pos, "sort necesita elementos con un orden definido; usa enteros, rune, text o un protocolo [<] de lectura")
	return nil, false
}

func (c *checker) iterableCallResolved(call *syntax.Call, sel *syntax.Selector, x ir.Expr) ir.Expr {
	sort := sel.Name == "sort"
	if a, ok := x.Type().(*ir.Array); !sort && ok && !ir.IsCloneable(a.Elem) {
		c.errf(sel.Pos, "%s sobre arrays necesita elementos que se puedan clonar; usa un tipo sin funciones ni Yield", sel.Name)
		return bad
	}
	elem := c.extensionElement(x.Type())
	if elem == nil {
		c.errf(sel.Pos, "%s necesita Iterable<T>, llegó %s", sel.Name, x.Type())
		return bad
	}
	var order *ir.Func
	if sort {
		if len(call.Args) != 0 {
			c.errf(call.Pos, "sort() pide 0 argumentos; quita los argumentos")
			return bad
		}
		var ok bool
		order, ok = c.sortOrder(elem, sel.Pos)
		if !ok {
			return bad
		}
		if x.Type().Kind() == ir.KArray {
			if !c.mutable(x, sel.Pos) {
				return bad
			}
			c.usePlace(x, call.Pos)
			return &ir.ArrayCall{X: x, Name: sel.Name, T: ir.Void, Order: order, Pos: ir.SourcePos{Line: sel.Pos.Line, Col: sel.Pos.Col}}
		}
	} else if len(call.Args) != 1 {
		c.errf(call.Pos, "%s pide un argumento", sel.Name)
		return bad
	}
	if x.Type().Kind() != ir.KArray && !ir.IsText(x.Type()) {
		if factory := c.method(x.Type(), "[iterator]", false); factory != nil {
			x = c.protocolCall(factory, x, nil, sel.Pos)
		}
		c.iterationVisible(x.Type(), false, sel.Pos)
		x = c.consumeCursor(x, "el recorrido", sel.Pos)
	}
	defer c.hold(x)()
	out := &ir.IterableCall{X: x, Name: sel.Name, Elem: elem}
	if sort {
		out.T, out.Order = ir.ArrayOf(elem), order
		return out
	}
	arg := call.Args[0]
	switch sel.Name {
	case "get":
		out.T = ir.OptionalOf(elem)
		out.Arg = c.expr(arg, ir.Usize)
		c.assignable(out.Arg, ir.Usize, arg.ExprPos())
	case "contains":
		out.T = ir.Bool
		out.Arg = c.expr(arg, elem)
		c.assignable(out.Arg, elem, arg.ExprPos())
		out.Equality = c.method(elem, "[==]", false)
		equatable := ir.IsPrimitive(elem) || elem.Kind() == ir.KEnum || elem.Kind() == ir.KUnion && elem.(*ir.Union).LiteralOnly()
		if tp, ok := elem.(*ir.TypeParam); ok {
			equatable = tp.Has("Equatable")
		}
		if out.Equality != nil {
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
		if len(ft.Params) != 1 || ft.Params[0].Type != elem || ft.Params[0].Mode == "&" || (ft.Params[0].Mode == "*" && !ir.IsFixedArray(elem)) || ft.Mode == "*" {
			c.errf(arg.ExprPos(), "%s necesita una función que lea un elemento %s", sel.Name, elem)
			return bad
		}
		if ft.Mode == "&" {
			c.mutable(out.Arg, arg.ExprPos())
		}
		c.borrowArrow(out.Arg, arg.ExprPos())
		if sel.Name == "filter" {
			c.assignable(&ir.Const{T: ft.Ret}, ir.Bool, arg.ExprPos())
			out.T = ir.ArrayOf(elem)
		} else {
			if ft.Ret == ir.Void || ft.Ret == ir.Invalid {
				c.errf(arg.ExprPos(), "map necesita una función que devuelva un valor")
				return bad
			}
			out.T = mappedArray(x.Type(), ft.Ret)
		}
	}
	return out
}

func (c *checker) iterableHint(call *syntax.Call, sel *syntax.Selector, t ir.Type) ir.Type {
	elem := c.extensionElement(t)
	if elem == nil {
		return ir.Invalid
	}
	switch sel.Name {
	case "get":
		return ir.OptionalOf(elem)
	case "contains":
		return ir.Bool
	case "filter":
		return ir.ArrayOf(elem)
	case "sort":
		if t.Kind() == ir.KArray {
			return ir.Void
		}
		return ir.ArrayOf(elem)
	case "map":
		if len(call.Args) != 1 {
			return ir.Invalid
		}
		if arrow, ok := call.Args[0].(*syntax.Arrow); ok {
			if arrow.Ret != nil {
				return mappedArray(t, c.resolveType(arrow.Ret))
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
					return mappedArray(t, ret)
				}
			}
			if arrow.Body != nil {
				for _, s := range arrow.Body.Stmts {
					if ret, ok := s.(*syntax.ReturnStmt); ok && ret.Value != nil {
						if rt := c.typeHint(ret.Value); rt != ir.Invalid {
							return mappedArray(t, rt)
						}
					}
				}
			}
		}
		if ft, ok := c.typeHint(call.Args[0]).(*ir.Function); ok {
			return mappedArray(t, ft.Ret)
		}
		if id, ok := call.Args[0].(*syntax.Ident); ok {
			if fn := c.funcs[id.Name]; fn != nil {
				return mappedArray(t, fn.Ret)
			}
		}
	}
	return ir.Invalid
}
