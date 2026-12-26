// Lugares: accesos, índices y asignaciones indexadas.
package rust

import (
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

func globalBase(x ir.Expr) *ir.Global {
	switch x := x.(type) {
	case *ir.VarRef:
		return x.Var.Global
	case *ir.FieldRef:
		return globalBase(x.X)
	case *ir.Index:
		return globalBase(x.X)
	case *ir.Unwrap:
		return globalBase(x.X)
	}
	return nil
}

func (e *emitter) globalPlace(g *ir.Global, mutable bool) string {
	method := "__zr_read"
	if mutable {
		method = "__zr_write"
	}
	return "(*" + e.qualified(g) + "." + method + "())"
}

func (e *emitter) readPlace(x ir.Expr) string { return e.placeMode(x, false) }
func (e *emitter) place(x ir.Expr) string     { return e.placeMode(x, true) }

func (e *emitter) placeMode(x ir.Expr, mutable bool) string {
	if field := e.capturedField(x); field != nil {
		return field.Var.Name
	}
	switch x := x.(type) {
	case *ir.Deref:
		return e.pointerPlace(x, mutable)
	case *ir.VarRef:
		if x.Var.Global != nil {
			return e.globalPlace(x.Var.Global, mutable)
		}
		if x.Var.InitiallyOwned && mutable {
			return "(*(" + e.varName(x.Var) + ").as_mut().err().unwrap())"
		}
		if x.Var.MixedView && !mutable {
			return e.expr(x, view)
		}
		return e.varName(x.Var)
	case *ir.Unwrap:
		if ir.OptionalMutableLoan(x.X) {
			return e.optionalLoan(x.X, mutable) + ".unwrap()"
		}
		method := "as_ref"
		if mutable {
			method = "as_mut"
		}
		if globalBase(x.X) != nil {
			return "(" + e.placeMode(x.X, mutable) + ")." + method + "().unwrap()"
		}
		return "(" + e.expr(x.X, natural) + ")." + method + "().unwrap()"
	case *ir.FieldRef:
		return e.fieldPlace(e.placeMode(x.X, mutable), x.X.Type(), x.Field, mutable)
	case *ir.Index:
		if !mutable && (ir.IsText(x.X.Type()) || x.X.Type() == ir.TextRunes) {
			return e.expr(x, natural)
		}
		base := e.placeMode(x.X, mutable)
		index := "(" + e.expr(x.At, natural) + ") as usize"
		if ir.IsFiltered(x.X.Type()) {
			return "(*(" + base + ")[" + index + "])"
		}
		return projectedPlace("("+base+")["+index+"]", x.T)
	default:
		return e.expr(x, natural)
	}
}

func (e *emitter) temp() string { return e.fresh("tmp") }

// stagePlace evalúa los índices de afuera hacia adentro antes del préstamo exclusivo.
func (e *emitter) stagePlace(x ir.Expr) string {
	switch x.(type) {
	case *ir.Deref, *ir.Call:
		code, place := e.placeCode(x)
		if code != "" {
			e.line("%s", strings.TrimSpace(code))
		}
		return place
	}
	if f, ok := x.(*ir.FieldRef); ok {
		return e.fieldPlace(e.stagePlace(f.X), f.X.Type(), f.Field, true)
	}
	if index, ok := x.(*ir.Index); ok {
		base := e.stagePlace(index.X)
		idx := e.temp()
		e.line("let %s = (%s) as usize;", idx, e.expr(index.At, natural))
		place := projectedPlace("("+base+")["+idx+"]", index.T)
		if globalBase(index) != nil {
			// El préstamo de comprobación no debe llegar a la escritura.
			e.line("{ let _ = &(%s); }", place)
		} else {
			e.line("let _ = &(%s);", place)
		}
		return place
	}
	return e.place(x)
}

func (e *emitter) placeCode(x ir.Expr) (string, string) {
	// El chequeo de índice y la escritura deben usar la misma llamada.
	if call, ok := x.(*ir.Call); ok && call.Func.ReturnBorrow != nil && call.Func.ReturnBorrow.Mutable {
		name := e.temp()
		return "let " + name + " = " + e.expr(call, view) + "; ", "(*" + name + ")"
	}
	if d, ok := x.(*ir.Deref); ok {
		return e.pointerPlaceCode(d)
	}
	if f, ok := x.(*ir.FieldRef); ok {
		code, base := e.placeCode(f.X)
		return code, e.fieldPlace(base, f.X.Type(), f.Field, true)
	}
	if index, ok := x.(*ir.Index); ok {
		code, base := e.placeCode(index.X)
		idx := e.temp()
		code += "let " + idx + " = (" + e.expr(index.At, natural) + ") as usize; "
		place := projectedPlace("("+base+")["+idx+"]", index.T)
		if globalBase(index) != nil {
			code += "{ let _ = &(" + place + "); } "
		} else {
			code += "let _ = &(" + place + "); "
		}
		return code, place
	}
	return "", e.place(x)
}

func (e *emitter) collectionReceiverPlace(x ir.Expr, method string) (string, string) {
	code, place := e.placeCode(x)
	ref, isVar := x.(*ir.VarRef)
	if isVar && ref.Var.Param && ref.Var.Mode == "&" {
		return code, "*(" + place + ")"
	}
	if x.Type() == ir.UTF && utfMutation(method) {
		if _, unwrapped := x.(*ir.Unwrap); unwrapped || isVar && (ref.Var.Borrowed || ref.Var.MutableView) {
			return code, "*(" + place + ")"
		}
	}
	switch method {
	case "pop", "popStart", "popAt", "tryPop", "tryPopStart", "copyFrom":
		// An optional call or a narrowed optional already holds the exclusive reference.
		if _, unwrapped := x.(*ir.Unwrap); unwrapped || isVar && (ref.Var.Borrowed || method == "copyFrom" && ref.Var.MutableView) {
			return code, "*(" + place + ")"
		}
	}
	return code, place
}

func indexedPlace(x ir.Expr) bool {
	switch x := x.(type) {
	case *ir.Call:
		return x.Func.Name == "[[]]" && x.Func.Receiver.Mode == "&"
	case *ir.Index:
		return true
	case *ir.FieldRef:
		return indexedPlace(x.X)
	}
	return false
}

func (e *emitter) indexedAssign(place ir.Expr, op string, value ir.Expr) {
	if index, ok := place.(*ir.Index); ok && ir.IsText(index.X.Type()) {
		suffix := "8"
		if index.X.Type() == ir.Utf16 {
			suffix = "16"
		}
		if index.X.Type() == ir.Utf32 {
			suffix = "32"
		}
		v, i := e.temp(), e.temp()
		e.line("{")
		e.ind++
		code, base := e.placeCode(index.X)
		if ref, ok := index.X.(*ir.VarRef); ok && ref.Var.Param && ref.Var.Mode == "&" {
			base = "*(" + base + ")"
		}
		if op != "=" {
			if code != "" {
				e.line("%s", strings.TrimSpace(code))
				code = ""
			}
			e.line("let %s = (%s) as usize;", i, e.expr(index.At, natural))
			unit := e.textUnitAt("&("+base+")", i, index.X.Type())
			e.line("let %s = %s;", v, e.intBinary(index.T, strings.TrimSuffix(op, "="), unit, "("+e.expr(value, natural)+")"))
		} else {
			e.line("let %s = %s;", v, e.expr(value, natural))
			e.line("let %s = (%s) as usize;", i, e.expr(index.At, natural))
		}
		if _, generic := index.X.Type().(*ir.TypeParam); generic {
			e.line("%s crate::"+e.textModule+"::Utf::text_set(&mut (%s), %s, %s);", code, base, i, v)
			e.ind--
			e.line("}")
			return
		}
		e.line("%s crate::"+e.textModule+"::set%s(&mut (%s), %s, %s);", code, suffix, base, i, v)
		e.ind--
		e.line("}")
		return
	}

	e.line("{")
	e.ind++
	v := e.temp()
	var target string
	if op != "=" {
		target = e.stagePlace(place)
	}
	want := owned
	if op == "+=" && place.Type() == ir.String {
		want = view
	}
	e.line("let %s = %s;", v, e.assignmentValue(place.Type(), op, value, want, false))
	if op == "=" {
		target = e.stagePlace(place)
	}
	if method := checkedMethod(op); e.checked != "" && method != "" && ir.IsInt(place.Type()) {
		e.checkedStore(target, place.Type(), method, v)
	} else {
		e.line("%s %s %s;", target, op, v)
	}
	e.ind--
	e.line("}")
}

func (e *emitter) index(x *ir.Index, c ctx) string {
	if code, ok := e.enumTablePlace(x); ok {
		return e.enumTableRead(code, x.Type(), c)
	}
	if v, ok := x.X.(*ir.VarRef); ok && ir.BorrowedVariadic(v.Var) {
		code := e.varName(v.Var) + "[(" + e.expr(x.At, natural) + ") as usize]"
		if c == owned {
			return e.variadicOwnedElement(code, x.Type())
		}
		return code
	}
	if ir.IsText(x.X.Type()) {
		return e.textUnitAt(e.textView(x.X), "("+e.expr(x.At, natural)+") as usize", x.X.Type())
	}
	if x.X.Type() == ir.TextRunes {
		return "(" + e.expr(x.X, natural) + ").clone().nth((" + e.expr(x.At, natural) + ") as usize).expect(\"index out of bounds\")"
	}
	code := e.readPlace(x)
	if x.Type().Kind() == ir.KFunction {
		return code
	}
	if x.Type() == ir.String {
		if c == owned {
			return "(" + code + ").clone()"
		}
		return "(" + code + ").as_str()"
	}
	if x.Type().Kind() == ir.KStruct {
		if c == owned && !ir.IsCopy(x.Type()) {
			return "(" + code + ").clone()"
		}
		return code
	}
	if x.Type().Kind() == ir.KArray {
		if c == owned {
			return "(" + code + ").clone()"
		}
		return "&(" + code + ")"
	}
	if ir.IsOwned(x.Type()) {
		if c == owned {
			return "(" + code + ").clone()"
		}
		if c == view {
			return "&(" + code + ")"
		}
	}
	return code
}

func (e *emitter) varRef(x *ir.VarRef, c ctx) string {
	if x.Var.OptionalReadView {
		return e.varName(x.Var)
	}
	if x.Var.OptionalMutableView {
		return e.optionalLoanValue(x, c)
	}
	if g := x.Var.Global; g != nil && ir.IsCopy(x.Type()) && ir.IsPrimitive(x.Type()) {
		return e.qualified(g) + ".__zr_copy()"
	}
	if x.Var.ViewElement {
		code := e.varName(x.Var)
		if c == owned {
			if x.Type() == ir.Utf16 || x.Type() == ir.Utf32 {
				return e.textOwned(code, x.Type())
			}
			return e.variadicOwnedElement(code, x.Type())
		}
		return code
	}
	if x.Var.Variadic {
		if c == owned && ir.BorrowedVariadic(x.Var) {
			return e.variadicOwned(x.Var)
		}
		if c == owned {
			return e.varName(x.Var) + ".to_vec()"
		}
		return e.varName(x.Var)
	}
	if n := e.storageNames[x.Var]; n != "" && e.captureNames[x.Var] == "" && c == owned && !x.Var.IsView && !ir.IsCopy(x.Type()) {
		if e.immutableSlots[x.Var] {
			return n + ".take().unwrap()"
		}
		return n + ".0.take().unwrap()"
	}
	if x.Type() == ir.UTF && !x.Var.MixedView && (x.Var.IsView || x.Var.Param && x.Var.Mode == "") {
		name := e.varName(x.Var)
		if e.deferOwnedViews[x.Var] {
			name = "(" + name + ").as_utf()"
		}
		if c == owned {
			return e.textOwned(name, x.Type())
		}
		return name
	}
	if utfMutableParam(x.Var) && c == owned {
		return e.textOwned(e.utfView(x), x.Type())
	}
	if x.Var.MixedView {
		return e.mixedView(e.varName(x.Var), x.Type(), c, true)
	}
	if x.Type() == ir.Utf16 || x.Type() == ir.Utf32 {
		name := e.varName(x.Var)
		if e.deferOwnedViews[x.Var] {
			code := "&" + name + "[..]"
			if c == owned {
				return e.textOwned(code, x.Type())
			}
			return code
		}
		borrowed := x.Var.IsView || x.Var.Borrowed || x.Var.Param && x.Var.Mode == ""
		if c == owned && borrowed {
			return e.textOwned(name, x.Type())
		}
		if c == view && !borrowed {
			return "&" + name + "[..]"
		}
		return name
	}
	if x.Var.IsView {
		if ir.IsText(x.Type()) && x.Type() != ir.String {
			code := e.varName(x.Var)
			if e.deferOwnedViews[x.Var] {
				code = e.textSourceMethod("text_slice") + "(&" + code + ", 0, " + e.none + ")"
			}
			if c == owned {
				return e.textOwned(code, x.Type())
			}
			return code
		}
		n := e.varName(x.Var)
		if e.deferOwnedViews[x.Var] {
			n = "(" + n + ").as_str()"
		}
		if c == owned {
			return e.ownView(n, x.Type())
		}
		if c == natural && ir.IsCopy(x.Type()) {
			return "(*" + n + ")"
		}
		return n
	}
	return e.plainVarRef(x, c)
}

func (e *emitter) plainVarRef(x *ir.VarRef, c ctx) string {
	name := e.varName(x.Var)
	if x.Type().Kind() == ir.KFunction && x.Var.Param && x.Var.Mode == "*" && c == owned && !x.Var.Awaitable && !x.Var.Generic {
		return "::std::boxed::Box::new(" + name + ")"
	}
	if i, ok := x.Var.Type.(*ir.Interface); ok && i != ir.UTF && x.Var.Param && x.Var.Mode != "*" {
		if c == owned {
			return name + "." + e.interfaceClone(i) + "()"
		}
		return name
	}
	borrowed := x.Var.Borrowed || x.Var.Param && x.Var.Mode != "*"
	if x.Var.Type.Kind() == ir.KArray {
		if borrowed {
			if c == owned {
				if ir.IsFixedArray(x.Type()) {
					return name + ".clone()"
				}
				return name + ".to_vec()"
			}
			return name
		}
		return arrayAdapt(name, c)
	}
	if x.Var == e.receiver && x.Var.Mode != "*" && ir.IsCopy(x.Type()) && x.Type().Kind() != ir.KStruct && x.Type().Kind() != ir.KEnum {
		return "(*self)"
	}
	if x.Var.Type.Kind() == ir.KStruct {
		if c == owned && borrowed {
			return "(*" + name + ").clone()"
		}
		return name
	}
	if x.Var.Type != ir.String {
		if ir.IsOwned(x.Var.Type) {
			if c == owned && borrowed {
				return "(*" + name + ").clone()"
			}
			if c == view && !borrowed {
				return "&" + name
			}
			return name
		}
		if x.Var.Borrowed || x.Var.Param && x.Var.Mode == "&" {
			return "(*" + name + ")"
		}
		return name
	}
	if x.Var.Borrowed || x.Var.Param && x.Var.Mode == "" {
		if c == owned {
			return name + ".to_string()"
		}
		if x.Var.Borrowed {
			return name + ".as_str()"
		}
		return name
	}
	if x.Var.Param && x.Var.Mode == "&" {
		if c == owned {
			return "(*" + name + ").clone()"
		}
		return name + ".as_str()"
	}
	switch c {
	case view:
		return "&" + name
	case asStr:
		return name + ".as_str()"
	}
	return name
}

func (e *emitter) fieldRef(x *ir.FieldRef, c ctx) string {
	if x.Take && e.movableField(x.X.Type(), x.Field) {
		slot := e.place(x.X) + "." + ident(x.Field.Name)
		return e.valueAdapt(slot+".take().unwrap()", x.Type(), c)
	}
	if code, ok := e.enumTablePlace(x); ok {
		return e.enumTableRead(code, x.Type(), c)
	}
	base := e.postfixBase(x.X)
	code := e.fieldPlace(base, x.X.Type(), x.Field, false)
	if x.Type() == ir.String {
		return adapt(code, c, true)
	}
	if x.Type().Kind() == ir.KArray {
		return arrayAdapt(code, c)
	}
	if ir.IsOwned(x.Type()) && x.Type().Kind() != ir.KStruct && c == view {
		return "&(" + code + ")"
	}
	return code
}

func (e *scanState) scanFieldRef(x *ir.FieldRef) {
	if x.Take {
		e.takenFields = append(e.takenFields, x)
	}
	if x.NeedsSlot {
		st := structBase(x.X.Type().(*ir.Struct))
		if e.movableFields[st] == nil {
			e.movableFields[st] = map[string]bool{}
		}
		e.movableFields[st][x.Field.Name] = true
	}
	e.scanExpr(x.X)
}
