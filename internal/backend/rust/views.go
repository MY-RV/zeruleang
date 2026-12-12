package rust

import (
	"strconv"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

func viewLifetime(b, result *ir.BorrowResult) string {
	if b.Static || len(b.Sources) == 0 {
		return "'static"
	}
	if len(result.Sources) == 1 {
		return "'zr"
	}
	return "'zr_" + strconv.Itoa(b.Sources[0]+1)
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
	if _, ok := t.(*ir.TypeParam); ok && ir.IsText(t) {
		typ = "<" + typ + " as crate::" + e.textModule + "::Source>::View"
	}
	switch t {
	case ir.String:
		typ = "str"
	case ir.Utf16, ir.Utf32:
		typ = wideTextUnits(t)
	}
	if a, ok := t.(*ir.Array); ok {
		typ = "[" + e.rustType(a.Elem, false) + "]"
	}
	ref := "&" + lifetime + " " + typ
	if t == ir.UTF {
		ref = "crate::" + e.textModule + "::UtfView<" + lifetime + ">"
	}
	if mixed {
		return "::std::result::Result<" + ref + ", " + e.rustType(t, false) + ">"
	}
	return ref
}

func (e *emitter) viewReturn(x ir.Expr, b *ir.BorrowResult) string {
	if b == nil || x.Type() == ir.Never {
		return e.expr(x, owned)
	}
	if b.Mutable {
		return e.expr(x, view)
	}
	switch x := x.(type) {
	case *ir.ViewBlock:
		code := e.expr(x.X, natural)
		if g, ok := x.Type().(*ir.Group); ok {
			return e.adaptGroupViews(code, g, x.Result, b)
		}
		if b.Mixed && !x.Result.Mixed {
			code = "::std::result::Result::Ok(" + code + ")"
		}
		return code
	case *ir.Cond:
		return "if " + e.expr(x.C, natural) + " { " + e.viewReturn(x.A, b) + " } else { " + e.viewReturn(x.B, b) + " }"
	case *ir.GroupValue:
		elems := make([]string, len(x.Elems))
		for i, elem := range x.Elems {
			elems[i] = e.viewReturn(elem, b.Fields[i])
		}
		return tupleCode(elems)
	case *ir.ViewValue:
		if x.Mixed {
			return e.expr(x.X, viewStorage)
		}
		code := e.expr(x.X, view)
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
	return "{ let " + tupleCode(names) + " = " + code + "; " + tupleCode(values) + " }"
}

func (e *emitter) ownView(code string, t ir.Type) string {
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
	if t == ir.UTF {
		valueResult = value + ".as_utf()"
	}
	if _, generic := t.(*ir.TypeParam); generic {
		valueResult = "crate::" + e.textModule + "::Source::text_slice(" + value + ", 0, " + e.none + ")"
	}
	if c == owned {
		borrowedResult, valueResult = e.ownView(borrowed, t), value
		if local {
			borrowedResult, valueResult = e.ownView("*"+borrowed, t), value+".clone()"
		}
	}
	return "(match " + target + " { Ok(" + borrowed + ") => " + borrowedResult + ", Err(" + value + ") => " + valueResult + " })"
}

func (e *emitter) viewSignature(f *ir.Func, params []string, generic string) (string, string) {
	borrow := f.ReturnBorrow
	lifetimes := []string{}
	for _, source := range borrow.Sources {
		lifetime := viewLifetime(&ir.BorrowResult{Sources: []int{source}}, borrow)
		lifetimes = append(lifetimes, lifetime)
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
	if v.MutableView {
		if ref, ok := x.(*ir.VarRef); ok {
			return "&mut *" + e.varName(ref.Var)
		}
	}
	if !v.MixedView {
		return e.expr(x, view)
	}
	borrowed := false
	switch x := x.(type) {
	case *ir.ViewValue:
		if x.Mixed {
			return e.expr(x.X, viewStorage)
		}
		borrowed = true
	case *ir.Call:
		if x.Func.ReturnBorrow != nil {
			if x.Func.ReturnBorrow.Mixed {
				return e.expr(x, viewStorage)
			}
			borrowed = true
		}
	case *ir.StringCall:
		borrowed = x.View
	case *ir.VarRef, *ir.FieldRef, *ir.Index, *ir.Unwrap, *ir.Slice, *ir.ConstantRef:
		borrowed = true
	}
	if borrowed {
		return "::std::result::Result::Ok(" + e.expr(x, view) + ")"
	}
	return "::std::result::Result::Err(" + e.expr(x, owned) + ")"
}
