package rust

import (
	"slices"
	"strconv"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

func viewLifetime(b, result *ir.BorrowResult) string {
	if b.Static || len(b.Sources) == 0 {
		return "'static"
	}
	if result == nil || result.Fields == nil || len(result.Sources) == 1 {
		return "'zr"
	}
	name := "'zr"
	for _, source := range b.Sources {
		name += "_" + strconv.Itoa(source+1)
	}
	return name
}

func (e *emitter) viewReturnType(t ir.Type, b, result *ir.BorrowResult) string {
	if b == nil {
		return e.rustType(t, false)
	}
	if b.Mutable {
		return "&" + viewLifetime(b, result) + " mut " + e.rustType(t, false)
	}
	if group, ok := t.(*ir.Group); ok {
		fields := make([]string, len(group.Types))
		for i, field := range group.Types {
			fields[i] = e.viewReturnType(field, b.Fields[i], result)
		}
		return tupleCode(fields)
	}
	return e.viewType(t, viewLifetime(b, result), b.Mixed)
}

func (e *emitter) viewType(t ir.Type, lifetime string, mixed bool) string {
	typ := e.rustType(t, false)
	_, generic := t.(*ir.TypeParam)
	if generic && ir.IsText(t) {
		typ = "<" + typ + " as crate::" + e.textModule + "::Source>::View"
	}
	switch t {
	case ir.String:
		typ = "str"
	case ir.Utf16, ir.Utf32:
		typ = wideTextUnits(t)
	}
	if a, ok := t.(*ir.Array); ok && a.Len == nil {
		typ = "[" + e.rustType(a.Elem, false) + "]"
	}
	if i, ok := t.(*ir.Interface); ok && i != ir.UTF {
		typ = "dyn " + e.interfaceType(i)
	}
	ref := "&" + lifetime + " " + typ
	if e.usesGenericUTF && generic && ir.IsText(t) {
		ref = typ + "<" + lifetime + ">"
	}
	if t == ir.UTF {
		ref = "crate::" + e.textModule + "::UtfView<" + lifetime + ">"
	}
	if mixed {
		return "::std::result::Result<" + ref + ", " + e.rustType(t, false) + ">"
	}
	return ref
}

func (e *emitter) borrowedValue(x ir.Expr) string {
	if i, ok := x.Type().(*ir.Interface); ok && i != ir.UTF {
		if source, ok := x.(*ir.InterfaceValue); ok {
			return "(" + e.interfaceArgument(source, &ir.Var{Type: i}) + ")." + e.interfaceView(i, false) + "()"
		}
		return "(" + e.expr(x, natural) + ")." + e.interfaceView(i, false) + "()"
	}
	if _, ok := x.Type().(*ir.TypeParam); ok && ir.IsText(x.Type()) {
		if ref, ok := x.(*ir.VarRef); ok && !ref.Var.IsView {
			return e.textSourceMethod("text_slice") + "(" + e.textView(x) + ", 0, " + e.none + ")"
		}
	}
	if x.Type().Kind() == ir.KStruct || ir.IsCopy(x.Type()) {
		switch x.(type) {
		case *ir.FieldRef, *ir.Index:
			return "&(" + e.readPlace(x) + ")"
		}
	}
	return e.expr(x, view)
}

func (e *emitter) viewReturn(x ir.Expr, b *ir.BorrowResult) string {
	if b == nil || x.Type() == ir.Never {
		return e.expr(x, owned)
	}
	if cond, ok := x.(*ir.Cond); ok {
		return "if " + e.expr(cond.C, natural) + " { " + e.viewReturn(cond.A, b) + " } else { " + e.viewReturn(cond.B, b) + " }"
	}
	if b.Mutable {
		return e.exclusiveReturn(x)
	}
	switch x := x.(type) {
	case *ir.GroupViews:
		return e.adaptGroupViews(e.groupViews(x, viewStorage), x.Type().(*ir.Group), x.Result, b)
	case *ir.ViewBlock:
		code := e.expr(x.X, natural)
		if g, ok := x.Type().(*ir.Group); ok {
			return e.adaptGroupViews(code, g, x.Result, b)
		}
		if b.Mixed && !x.Result.Mixed {
			code = "::std::result::Result::Ok(" + code + ")"
		}
		return code
	case *ir.GroupValue:
		elems := make([]string, len(x.Elems))
		for i, elem := range x.Elems {
			elems[i] = e.viewReturn(elem, b.Fields[i])
		}
		return tupleCode(elems)
	case *ir.ViewValue:
		if e.lendingBody != nil && e.returning == e.lendingBody && b == e.lendingBody.ReturnBorrow {
			return "&(" + e.readPlace(x.X) + ")"
		}
		if x.Mixed {
			return e.expr(x.X, viewStorage)
		}
		code := e.borrowedValue(x.X)
		if b.Mixed {
			code = "::std::result::Result::Ok(" + code + ")"
		}
		return code
	case *ir.Call:
		if g, ok := x.Type().(*ir.Group); ok {
			return e.adaptGroupViews(e.expr(x, viewStorage), g, x.Func.ReturnBorrow, b)
		}
	}
	code := e.expr(x, owned)
	if b.Mixed {
		return "::std::result::Result::Err(" + code + ")"
	}
	return code
}

// Un solo patrón permite mover los demás campos sin volver a evaluar el índice.
func (e *emitter) copyTupleCases(s *ir.Destructure, tuple *ir.Tuple, source string) string {
	pattern, values := make([]string, len(s.Vars)), make([]string, len(s.Vars))
	for i, t := range tuple.Elems {
		if s.Vars[i].Name == "_" {
			pattern[i], values[i] = "_", "()"
			continue
		}
		name := e.fresh()
		pattern[i], values[i] = name, name
		if ir.NeedsCaseCopy(t) {
			pattern[i], values[i] = "ref "+name, e.copyCase("*"+name, t)
		}
	}
	return "(match " + source + " { " + tupleCode(pattern) + " => " + tupleCode(values) + " })"
}

// Group assignment may mix existing owned variables with borrowed locals.
func (e *emitter) destructureValue(s *ir.Destructure, context ctx) string {
	g, ok := s.Value.Type().(*ir.Group)
	if !ok {
		if tuple, ok := s.Value.Type().(*ir.Tuple); ok {
			copyCases := false
			for i, t := range tuple.Elems {
				if s.Vars[i].Name != "_" && ir.NeedsCaseCopy(t) {
					copyCases = true
					break
				}
			}
			var source string
			switch x := s.Value.(type) {
			case *ir.VarRef:
				if x.Var.Borrowed || x.Var.Param && x.Var.Mode != "*" || x.Var.IsView {
					source = "*(" + e.expr(x, view) + ")"
				} else if copyCases {
					source = e.expr(x, natural)
				}
			case *ir.Call:
				if x.Func.ReturnBorrow != nil {
					source = "*(" + e.expr(x, view) + ")"
				}
			case *ir.Invoke:
				if x.T.ReturnBorrow != nil {
					source = "*(" + e.expr(x, view) + ")"
				}
			case *ir.Index:
				source = e.readPlace(x)
			case *ir.Unwrap:
				if copyCases {
					source = "*(" + e.expr(x, natural) + ")"
				}
			case *ir.FieldRef:
				if copyCases {
					source = e.expr(x, natural)
				}
			}
			if source != "" {
				if copyCases {
					return e.copyTupleCases(s, tuple, source)
				}
				return source
			}
		}
		return e.expr(s.Value, context)
	}
	var source *ir.BorrowResult
	switch x := s.Value.(type) {
	case *ir.Call:
		source = x.Func.ReturnBorrow
	case *ir.GroupViews:
		source = x.Result
	case *ir.Clone:
		// Todos los campos de la copia son propios.
	case *ir.GroupValue:
		fields := make([]*ir.BorrowResult, len(g.Types))
		for i, field := range x.Elems {
			switch value := field.(type) {
			case *ir.ViewValue:
				fields[i] = &ir.BorrowResult{Mixed: value.Mixed}
			case *ir.VarRef:
				if value.Var.IsView {
					fields[i] = &ir.BorrowResult{Mixed: value.Var.MixedView}
				}
			}
		}
		source = &ir.BorrowResult{Fields: fields}
	default:
		return e.expr(s.Value, context)
	}
	var dest *ir.BorrowResult
	for i, v := range s.Vars {
		if v.IsView {
			if dest == nil {
				dest = &ir.BorrowResult{Fields: make([]*ir.BorrowResult, len(s.Vars))}
			}
			dest.Fields[i] = &ir.BorrowResult{Mixed: v.MixedView}
		}
	}
	if dest == nil {
		return e.expr(s.Value, owned)
	}
	return e.adaptGroupViews(e.expr(s.Value, viewStorage), g, source, dest)
}

func (e *emitter) groupViews(x *ir.GroupViews, c ctx) string {
	want := x.Result
	if c == owned {
		want = nil
	}
	return e.adaptGroupViews(e.expr(x.Call, viewStorage), x.Type().(*ir.Group), x.Call.Func.ReturnBorrow, want)
}

func sameViewStorage(a, b *ir.BorrowResult) bool {
	if a == nil || b == nil {
		return a == b
	}
	if a.Mixed != b.Mixed || len(a.Fields) != len(b.Fields) {
		return false
	}
	for i, field := range a.Fields {
		if !sameViewStorage(field, b.Fields[i]) {
			return false
		}
	}
	return true
}

func (e *emitter) adaptGroupViews(code string, g *ir.Group, from, to *ir.BorrowResult) string {
	if sameViewStorage(from, to) {
		return code
	}
	names, values := make([]string, len(g.Types)), make([]string, len(g.Types))
	for i, t := range g.Types {
		names[i] = e.fresh("group")
		var have, want *ir.BorrowResult
		if from != nil {
			have = from.Fields[i]
		}
		if to != nil {
			want = to.Fields[i]
		}
		switch {
		case sameViewStorage(have, want):
			values[i] = names[i]
		case want == nil && have.Mixed:
			values[i] = e.mixedView(names[i], t, owned, false)
		case want == nil:
			values[i] = e.ownView(names[i], t)
		case have == nil:
			values[i] = "::std::result::Result::Err(" + names[i] + ")"
		default:
			values[i] = "::std::result::Result::Ok(" + names[i] + ")"
		}
	}
	return "(match " + code + " { " + tupleCode(names) + " => " + tupleCode(values) + " })"
}

// A generic method lends &T even when its concrete caller expects a
// slice or a trait object. Normalize it before adapting a mixed result.
func (e *emitter) concreteReturnView(code string, f *ir.Func) string {
	if _, ok := f.Ret.(*ir.Exclusive); ok {
		// Un método genérico que presta T devuelve &&mut U al usar T = &U.
		return "(&**(" + code + "))"
	}
	if !projectedGenericResult(f) {
		return code
	}
	if f.ReturnBorrow.Mixed {
		name := e.fresh("view")
		return "(" + code + ").map(|" + name + "| " + e.callbackProjection(name, f.Ret) + ")"
	}
	return e.callbackProjection("("+code+")", f.Ret)
}

func (e *emitter) ownView(code string, t ir.Type) string {
	if i, ok := t.(*ir.Interface); ok && i != ir.UTF {
		return "(" + code + ")." + e.interfaceClone(i) + "()"
	}
	if ir.IsText(t) {
		return e.textOwned(code, t)
	}
	return "(" + code + ").to_owned()"
}

func (e *emitter) mixedView(code string, t ir.Type, c ctx, local bool) string {
	if c == viewStorage {
		return code
	}
	borrowed, value := e.fresh("view"), e.fresh("owned")
	target := code
	if c != owned || local {
		target = "&(" + code + ")"
	}
	borrowedResult, valueResult := "*"+borrowed, "&**"+value
	if !ir.IsText(t) && (t.Kind() != ir.KArray || ir.IsFixedArray(t)) {
		valueResult = value
	}
	if t == ir.UTF {
		valueResult = value + ".as_utf()"
	}
	if i, ok := t.(*ir.Interface); ok && i != ir.UTF {
		valueResult = value + ".as_ref()"
	}
	if _, generic := t.(*ir.TypeParam); generic && ir.IsText(t) {
		valueResult = e.textSourceMethod("text_slice") + "(" + value + ", 0, " + e.none + ")"
	}
	if c == owned {
		borrowedResult, valueResult = e.ownView(borrowed, t), value
		if local {
			borrowedResult, valueResult = e.ownView("*"+borrowed, t), value+".clone()"
		}
	}
	return "(match " + target + " { Ok(" + borrowed + ") => " + borrowedResult + ", Err(" + value + ") => " + valueResult + " })"
}

func (e *emitter) viewSignature(f *ir.Func, params []string, generic string, future bool) (string, string) {
	borrow := f.ReturnBorrow
	// A space may return individual fields with different, overlapping sets
	// of origins. Each input must outlive every field that might borrow it.
	var lifetimes []string
	bounds := map[int][]string{}
	for _, field := range borrow.Fields {
		if field == nil || len(field.Sources) < 2 {
			continue
		}
		lifetime := viewLifetime(field, borrow)
		if !slices.Contains(lifetimes, lifetime) {
			lifetimes = append(lifetimes, lifetime)
			for _, source := range field.Sources {
				bounds[source] = append(bounds[source], lifetime)
			}
		}
	}
	for _, source := range borrow.Sources {
		lifetime := viewLifetime(&ir.BorrowResult{Sources: []int{source}}, borrow)
		declaration := lifetime
		if future {
			bounds[source] = append(bounds[source], "'fut")
		}
		if len(bounds[source]) > 0 {
			declaration += ": " + strings.Join(bounds[source], " + ")
		}
		if !slices.Contains(lifetimes, declaration) {
			lifetimes = append(lifetimes, declaration)
		}
		index := source
		if f.Receiver != nil {
			index++
		}
		if index >= 0 && index < len(params) {
			if source >= 0 && f.Params[source].Type == ir.UTF && f.Params[source].Mode == "" {
				params[index] = strings.Replace(params[index], "UtfView<'_>", "UtfView<"+lifetime+">", 1)
			} else {
				params[index] = strings.Replace(params[index], "&", "&"+lifetime+" ", 1)
			}
		}
	}
	if len(lifetimes) != 0 {
		generic = prependLifetimes(generic, lifetimes)
	}
	return " -> " + e.viewReturnType(f.Ret, borrow, borrow), generic
}

func prependLifetimes(generic string, lifetimes []string) string {
	names := strings.Join(lifetimes, ", ")
	if generic == "" {
		return "<" + names + ">"
	}
	return "<" + names + ", " + strings.TrimPrefix(generic, "<")
}

func (e *emitter) localView(v *ir.Var, x ir.Expr) string {
	if v.OptionalReadView {
		return e.expr(x, natural)
	}
	if v.OptionalMutableView {
		if _, absent := x.(*ir.Nil); absent {
			return e.none
		}
		return e.optionalLoan(x, true)
	}
	if v.MutableView {
		if unwrap, ok := x.(*ir.Unwrap); ok && ir.OptionalMutableLoan(unwrap.X) {
			return e.place(unwrap)
		}
		if ref, ok := x.(*ir.VarRef); ok {
			return "&mut *" + e.varName(ref.Var)
		}
		return e.expr(x, view)
	}
	if !v.MixedView {
		return e.borrowedValue(x)
	}
	if v.InitiallyOwned {
		if _, borrowed := x.(*ir.ViewValue); !borrowed {
			return "::std::result::Result::Err(" + e.expr(x, owned) + ")"
		}
	}
	borrowed := false
	switch x := x.(type) {
	case *ir.ViewValue:
		if x.Mixed {
			return e.expr(x.X, viewStorage)
		}
		return "::std::result::Result::Ok(" + e.borrowedValue(x.X) + ")"
	case *ir.Call:
		if x.Func.ReturnBorrow != nil {
			if x.Func.ReturnBorrow.Mixed {
				return e.expr(x, viewStorage)
			}
			borrowed = true
		}
	case *ir.Invoke:
		if x.T.ReturnBorrow != nil {
			if x.T.ReturnBorrow.Mixed {
				return e.expr(x, viewStorage)
			}
			borrowed = true
		}
	case *ir.RawMem:
		borrowed = x.Name == "bytes"
	case *ir.StringCall:
		borrowed = x.View
	case *ir.VarRef, *ir.FieldRef, *ir.Index, *ir.Unwrap, *ir.Slice, *ir.ConstantRef:
		borrowed = true
	}
	if borrowed {
		return "::std::result::Result::Ok(" + e.borrowedValue(x) + ")"
	}
	return "::std::result::Result::Err(" + e.expr(x, owned) + ")"
}

func (e *emitter) viewBlock(x *ir.ViewBlock, c ctx) string {
	code := e.expr(x.X, natural)
	if g, ok := x.Type().(*ir.Group); ok {
		return e.adaptGroupViews(code, g, x.Result, nil)
	}
	if x.Result.Mixed {
		return e.mixedView(code, x.Type(), c, false)
	}
	if c == owned {
		return e.ownView(code, x.Type())
	}
	return code
}

func (e *emitter) groupValue(x *ir.GroupValue, c ctx) string {
	var elems []string
	for _, v := range x.Elems {
		want := owned
		if c == viewStorage {
			if field, ok := v.(*ir.ViewValue); ok {
				want = view
				if field.Mixed {
					want = viewStorage
				}
			} else if ref, ok := v.(*ir.VarRef); ok && ref.Var.IsView {
				want = view
				if ref.Var.MixedView {
					want = viewStorage
				}
			}
		}
		elems = append(elems, e.expr(v, want))
	}
	return tupleCode(elems)
}

func (e *emitter) tupleValue(x *ir.TupleValue, c ctx) string {
	var elems []string
	for _, elem := range x.Elems {
		elems = append(elems, e.expr(elem, owned))
	}
	code := "(" + strings.Join(elems, ", ") + ")"
	if c == view && !ir.IsCopy(x.Type()) {
		return "&" + code
	}
	return code
}
