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
	if op == "+=" && place.Type() == ir.String {
		value = &ir.Clone{X: value}
	}
	e.line("let %s = %s;", v, e.expr(value, owned))
	if op == "=" {
		target = e.stagePlace(place)
	}
	if op == "+=" && place.Type() == ir.String {
		v = "&" + v
	}
	if method := checkedMethod(op); e.checked != "" && method != "" && ir.IsInt(place.Type()) {
		e.checkedStore(target, place.Type(), method, v)
	} else {
		e.line("%s %s %s;", target, op, v)
	}
	e.ind--
	e.line("}")
}
