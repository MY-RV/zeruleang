// Argumentos de llamada, copias y adaptación de resultados.
package rust

import (
	"fmt"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

// postfixBase mantiene juntas las expresiones que reciben un campo o método.
func (e *emitter) postfixBase(x ir.Expr) string {
	code := e.expr(x, natural)
	switch x.(type) {
	case *ir.Cond, *ir.Binary, *ir.Unary, *ir.StructLit:
		return "(" + code + ")"
	}
	return code
}

func (e *emitter) argument(x ir.Expr, p *ir.Var) string {
	if args, ok := x.(*ir.VariadicArgs); ok {
		return e.variadicArgs(args)
	}
	if v, ok := x.(*ir.VarRef); ok && v.Var.Variadic && e.borrowedVariadic(v.Var) && !p.Variadic {
		return "&(" + e.variadicOwned(v.Var) + ")"
	}
	if x.Type() == ir.Never {
		return e.expr(x, natural)
	}
	x = e.captureExpr(x)
	if utfMutableParam(p) {
		return e.utfMutable(x)
	}
	if p.Generic && p.Type == ir.UTF && p.Mode == "&" {
		if ref, ok := x.(*ir.VarRef); ok && utfMutableParam(ref.Var) {
			return "&mut crate::" + e.textModule + "::UtfWriteback::new(&mut *" + e.varName(ref.Var) + ").value"
		}
	}
	if ir.OptionalMutableLoan(x) {
		if p.Mode == "*" {
			return e.optionalLoanValue(x, owned)
		}
		return "&(" + e.optionalLoanValue(x, owned) + ")"
	}
	if unwrap, ok := x.(*ir.Unwrap); ok && p.Type == x.Type() && p.Mode == "&" && ir.OptionalMutableLoan(unwrap.X) {
		return e.place(unwrap)
	}
	if p.Mode != "*" && p.Type == x.Type() && (ir.BorrowedInput(p) || p.AddressParam) {
		switch x := x.(type) {
		case *ir.Call:
			if b := x.Func.ReturnBorrow; b != nil && b.Mutable {
				return e.expr(x, view)
			}
		case *ir.VarRef:
			if x.Var.MutableView {
				return e.varName(x.Var)
			}
		}
	}
	if p.Type == ir.UTF && p.Mode == "" && !p.Generic {
		return e.utfView(x)
	}
	if _, ok := p.Type.(*ir.Function); ok {
		if p.CallbackPattern != nil {
			return e.callbackArgument(x, p)
		}
		if p.Mode == "*" {
			return e.expr(x, owned)
		}
		prefix := "&"
		if p.Mode == "&" {
			prefix = "&mut "
		}
		if ref, ok := x.(*ir.VarRef); ok && ref.Var.Param && ref.Var.Mode != "*" {
			return e.varName(ref.Var)
		}
		if p.Awaitable {
			prefix += "*"
		}
		return prefix + "(" + e.expr(x, natural) + ")"
	}
	if u, ok := x.(*ir.UnionValue); ok && p.Mode != "*" && u.X != nil {
		code := e.declarationName(u.Union) + "::" + unionCase(u.Index) + "(" + e.copyExpr(u.X) + ")"
		if ir.IsCopy(p.Type) {
			return code
		}
		return "&(" + code + ")"
	}
	if temp, ok := x.(*ir.MutableTemp); ok {
		return "&mut (" + e.expr(temp.X, owned) + ")"
	}
	if (p.Generic || p.AddressParam) && p.Mode != "*" {
		if p.Mode == "&" && globalBase(x) != nil {
			return "&mut " + e.place(x)
		}
		if call, ok := x.(*ir.Invoke); ok && call.T.LendsCapture {
			return e.expr(call, viewStorage)
		}
		if _, ok := x.(*ir.Deref); ok {
			if p.Mode == "&" {
				return "&mut " + e.place(x)
			}
			return "&" + e.readPlace(x)
		}
		if ref, ok := x.(*ir.VarRef); ok && ref.Var.Param && ref.Var.Mode == "&" && ref.Type().Kind() != ir.KInterface {
			return e.varName(ref.Var)
		}
		if call, ok := x.(*ir.Call); ok && call.Func.ReturnBorrow != nil && !ir.IsCopy(x.Type()) &&
			!ir.IsText(x.Type()) && x.Type().Kind() != ir.KArray && x.Type().Kind() != ir.KInterface {
			return e.expr(call, view)
		}
		if ref, ok := x.(*ir.VarRef); ok && ref.Var.IsView && ir.IsText(x.Type()) {
			return "&(" + e.copyExpr(x) + ")"
		}
		prefix := "&"
		if p.Mode == "&" {
			prefix = "&mut "
		}
		if ref, ok := x.(*ir.VarRef); ok && (ref.Var.IsView || ref.Var.Borrowed || ref.Var.Param && ref.Var.Mode != "*") {
			if ref.Var.Borrowed || ref.Var.Generic || ref.Var.AddressParam || ref.Var.Type.Kind() == ir.KStruct || ir.IsFixedArray(ref.Type()) || ir.IsOwned(ref.Type()) && !ir.IsText(ref.Type()) && ref.Type().Kind() != ir.KArray && ref.Type().Kind() != ir.KInterface {
				if ref.Var.MixedView {
					return e.expr(x, view)
				}
				return e.varName(ref.Var)
			}
			return prefix + "(" + e.copyExpr(x) + ")"
		}
		if _, ok := x.(*ir.VarRef); ok {
			return prefix + "(" + e.readPlace(x) + ")"
		}
		if _, ok := x.(*ir.FieldRef); ok {
			return prefix + "(" + e.readPlace(x) + ")"
		}
		if _, ok := x.(*ir.Index); ok {
			return prefix + "(" + e.readPlace(x) + ")"
		}
		return prefix + "(" + e.copyExpr(x) + ")"
	}
	if p.Type.Kind() == ir.KInterface && p.Type != ir.UTF {
		return e.interfaceArgument(x, p)
	}
	if p.Mode != "&" && ir.IsCopy(p.Type) && p.Type.Kind() != ir.KStruct {
		return e.expr(x, natural)
	}
	if p.Mode == "*" {
		return e.expr(x, owned)
	}
	if p.Mode == "" && (p.Type.Kind() == ir.KOptional || p.Type.Kind() == ir.KTuple) {
		return e.expr(x, view)
	}
	if (ir.IsText(p.Type) || p.Type.Kind() == ir.KArray) && p.Mode == "" {
		return e.expr(x, view)
	}
	if call, ok := x.(*ir.Invoke); ok && p.Mode == "" && call.T.ReturnBorrow != nil && !call.T.LendsCapture {
		return e.expr(x, view) // ya es una vista: otro & no compila
	}
	prefix := "&"
	if p.Mode == "&" {
		prefix = "&mut "
	}
	if ref, ok := x.(*ir.VarRef); ok && (ref.Var.Borrowed || ref.Var.Param && ref.Var.Mode != "*") {
		if p.Mode == "" && ref.Var.Mode == "" {
			return e.varName(ref.Var)
		}
		return prefix + "*" + e.varName(ref.Var)
	}
	if _, ok := x.(*ir.Unwrap); ok {
		if p.Mode == "&" {
			return e.place(x)
		}
		if !ir.IsCopy(x.Type()) {
			return e.expr(x, natural)
		}
	}
	if p.Mode == "&" {
		return prefix + e.place(x)
	}
	return prefix + e.postfixBase(x)
}

// copyExpr conserva el origen al construir un valor para una llamada prestada.
func (e *emitter) copyExpr(x ir.Expr) string {
	if ir.OptionalMutableLoan(x) {
		return e.optionalLoanValue(x, owned)
	}
	if needsPointerClone(x.Type()) {
		return e.clonePlace(e.expr(x, natural), x.Type())
	}
	if x.Type() == ir.UTF {
		return e.textOwned(e.utfView(x), x.Type())
	}
	if ir.IsText(x.Type()) && x.Type() != ir.String {
		return e.textOwned(e.expr(x, view), x.Type())
	}
	if i, ok := x.Type().(*ir.Interface); ok {
		if r, ok := x.(*ir.VarRef); ok && r.Var.Param && r.Var.Mode != "*" {
			return e.varName(r.Var) + "." + e.interfaceClone(i) + "()"
		}
	}
	if ir.IsCopy(x.Type()) {
		return e.expr(x, owned)
	}
	if x.Type() == ir.String {
		return "(" + e.expr(x, view) + ").to_string()"
	}
	if x.Type().Kind() == ir.KArray {
		if ir.IsFixedArray(x.Type()) {
			return "(" + e.expr(x, view) + ").clone()"
		}
		return "(" + e.expr(x, view) + ").to_vec()"
	}
	switch x := x.(type) {
	case *ir.Some:
		return e.some + "(" + e.copyExpr(x.X) + ")"
	case *ir.GroupValue:
		var elems []string
		for _, elem := range x.Elems {
			elems = append(elems, e.copyExpr(elem))
		}
		return tupleCode(elems)
	case *ir.TupleValue:
		var elems []string
		for _, elem := range x.Elems {
			elems = append(elems, e.copyExpr(elem))
		}
		return "(" + strings.Join(elems, ", ") + ")"
	case *ir.VarRef:
		if x.Var.Borrowed || x.Var.Param && x.Var.Mode != "*" {
			return "(*" + e.varName(x.Var) + ").clone()"
		}
		return "(*(&" + e.varName(x.Var) + ")).clone()"
	case *ir.FieldRef, *ir.Index, *ir.Deref:
		return "(" + e.readPlace(x) + ").clone()"
	case *ir.Unwrap:
		return "(*(" + e.expr(x, view) + ")).clone()"
	}
	return e.expr(x, owned)
}

func constText(x *ir.Const) string {
	if x.T == ir.Rune {
		r := []rune(x.Text)[0]
		return fmt.Sprintf("'\\u{%x}'", r)
	}
	switch {
	case x.T == ir.Bool, x.T == ir.I32, x.T == ir.F64 && !x.FromInt:
		return x.Text
	}
	return x.Text + x.T.String() // 42i64, 1f64, 3.5f32
}

func arrayAdapt(code string, c ctx) string {
	if c == view {
		return "&(" + code + ")"
	}
	return code
}
