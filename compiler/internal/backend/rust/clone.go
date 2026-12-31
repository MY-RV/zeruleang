package rust

import "github.com/my-rv/zeruleang/compiler/internal/ir"

func (e *emitter) cloneExpr(x *ir.Clone, c ctx) string {
	if call, ok := x.X.(*ir.OptionalCall); ok && call.Borrowed && !call.ReadView {
		return e.optionalCall(call, c)
	}
	if x.CaseOnly {
		return e.valueAdapt(e.enumCaseCopy(e.expr(x.X, natural), x.Type().(*ir.Enum)), x.Type(), c)
	}
	if ref, ok := x.X.(*ir.VarRef); ok && ir.BorrowedVariadic(ref.Var) {
		return arrayAdapt(e.variadicOwned(ref.Var), c)
	}
	if ir.OptionalReadLoan(x.X) {
		if elem := x.Type().(*ir.Optional).Elem; needsPointerClone(elem) {
			item := e.temp()
			return e.valueAdapt("("+e.expr(x.X, natural)+").map(|"+item+"| "+e.clonePlace("*"+item, elem)+")", x.Type(), c)
		}
		if x.Type().(*ir.Optional).Elem == ir.String {
			return e.valueAdapt("("+e.expr(x.X, natural)+").map(|s| s.to_owned())", x.Type(), c)
		}
		return e.valueAdapt("("+e.expr(x.X, natural)+").cloned()", x.Type(), c)
	}
	if ir.OptionalMutableLoan(x.X) {
		return e.valueAdapt(e.optionalLoanValue(x.X, owned), x.Type(), c)
	}
	if containerView(x.X) {
		return e.valueAdapt(e.containerRead(x.X, owned), x.Type(), c)
	}
	if ir.IsHandleType(x.Type()) {
		return e.handleClone(x, c)
	}
	if needsPointerClone(x.Type()) {
		return e.valueAdapt(e.clonePlace(e.expr(x.X, natural), x.Type()), x.Type(), c)
	}
	if _, ok := x.X.(*ir.Deref); ok && !ir.IsCopy(x.Type()) {
		return e.valueAdapt(e.clonePlace(e.readPlace(x.X), x.Type()), x.Type(), c)
	}
	if call, ok := x.X.(*ir.Call); ok && len(call.Prepare) > 0 && call.Func.ReturnBorrow != nil {
		return e.valueAdapt(e.expr(call, owned), call.Type(), c)
	}
	if ft, ok := x.Type().(*ir.Function); ok {
		return e.cloneCallbacks[ft] + "::duplicate(&*(" + e.expr(x.X, natural) + "))"
	}
	if x.Type() == ir.UTF {
		return e.valueAdapt(e.textOwned(e.utfView(x.X), x.Type()), x.Type(), c)
	}
	if x.Type() == ir.Utf16 || x.Type() == ir.Utf32 {
		return e.valueAdapt(e.textOwned(e.expr(x.X, view), x.Type()), x.Type(), c)
	}
	if v, ok := x.X.(*ir.VarRef); ok && v.Var.IsView {
		if v.Var.MixedView {
			return e.valueAdapt(e.mixedView(e.varName(v.Var), x.Type(), owned, true), x.Type(), c)
		}
		code := e.ownView(e.varName(v.Var), x.Type())
		if x.Type() == ir.String {
			return adapt(code, c, true)
		}
		return code
	}
	if _, ok := x.X.(*ir.Unwrap); ok && !ir.IsCopy(x.Type()) {
		code := e.copyExpr(x.X)
		if x.Type() == ir.String {
			return adapt(code, c, true)
		}
		if c == view {
			return "&(" + code + ")"
		}
		return code
	}
	if x.Type().Kind() == ir.KArray {
		return arrayAdapt(e.copyExpr(x.X), c)
	}
	if x.Type().Kind() == ir.KStruct {
		code := e.postfixBase(x.X)
		if ref, ok := x.X.(*ir.VarRef); ok && (ref.Var.Borrowed || ref.Var.Param && ref.Var.Mode != "*") {
			code = "(*" + e.varName(ref.Var) + ")"
		}
		return code + ".clone()"
	}
	if x.Type() != ir.String {
		if ir.IsCopy(x.Type()) {
			return e.expr(x.X, c)
		}
		// Incluso una expresión temporal puede contener un [clone] observable.
		if ir.ContainsCloned(x.Type(), func(t ir.Type) bool {
			return ir.CloneProtocol(t) != nil || t.Kind() == ir.KTypeParam
		}) {
			return e.valueAdapt("("+e.expr(x.X, natural)+").clone()", x.Type(), c)
		}
		code := e.copyExpr(x.X)
		if c == view {
			return "&(" + code + ")"
		}
		return code
	}
	var code string
	switch y := x.X.(type) {
	case *ir.VarRef:
		if y.Var.Borrowed || y.Var.Param && y.Var.Mode == "" {
			code = e.varName(y.Var) + ".to_string()"
		} else {
			code = e.varName(y.Var) + ".clone()"
		}
	case *ir.FieldRef:
		code = e.expr(y, natural) + ".clone()"
	case *ir.Str:
		code = e.stringType + "::from(" + quote(y.Value) + ")"
	default:
		code = e.expr(x.X, owned) // ya es una copia nueva
	}
	return adapt(code, c, true)
}

func (e *scanState) cloneCallback(t ir.Type) {
	if fn, ok := t.(*ir.Function); ok {
		e.clones = append(e.clones, fn)
	}
}

func (e *scanState) scanCloneType(t ir.Type) {
	e.requireClone(t)
	if e.scanning == nil || e.scanning.Owner == nil {
		return
	}
	e.methodClones[e.scanning.Body] = append(e.methodClones[e.scanning.Body], implementationParams(t)...)
}

func (e *scanState) scanClone(x *ir.Clone) {
	e.scanCloneType(x.Type())
	if t, ok := x.Type().(*ir.Function); ok {
		e.usesCallbackClone = true
		e.clones = append(e.clones, t)
	}
	e.scanExpr(x.X)
}
