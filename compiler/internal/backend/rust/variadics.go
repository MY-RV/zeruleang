package rust

import (
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

func (e *emitter) variadicElementType(t ir.Type, mode string) string {
	if mode == "*" {
		return e.rustType(t, false)
	}
	return e.paramType(&ir.Var{Type: t, Mode: mode})
}
func (e *emitter) variadicOwnedElement(code string, t ir.Type) string {
	if t == ir.String {
		return "(" + code + ").to_string()"
	}
	if ir.IsFixedArray(t) {
		return "(" + code + ").clone()"
	}
	if t.Kind() == ir.KArray {
		return "(" + code + ").to_vec()"
	}
	if ir.IsCopy(t) && t.Kind() != ir.KStruct {
		return code
	}
	return "(*(" + code + ")).clone()"
}
func (e *emitter) variadicOwned(v *ir.Var) string {
	a := v.Type.(*ir.Array)
	n := e.fresh()
	return e.varName(v) + ".iter().map(|" + n + "| " + e.variadicOwnedElement("*"+n, a.Elem) + ").collect::<::std::vec::Vec<_>>()"
}
func (e *emitter) variadicArgs(x *ir.VariadicArgs) string {
	hasSpread := false
	for _, spread := range x.Spread {
		hasSpread = hasSpread || spread
	}
	param := &ir.Var{Type: x.T.Elem, Mode: x.Mode, Generic: x.Generic}
	// A slice of owned elements is still read-only inside the variadic function.
	if !hasSpread {
		var elems []string
		for _, v := range x.Elems {
			elems = append(elems, e.argument(v, param))
		}
		prefix := "&"
		if x.Mode == "&" {
			prefix = "&mut "
		}
		return prefix + "[" + strings.Join(elems, ", ") + "]"
	}
	// A single spread with matching representation can borrow the existing slice.
	if len(x.Elems) == 1 && x.Mode != "*" {
		if v, ok := x.Elems[0].(*ir.VarRef); ok && v.Var.Variadic && v.Var.VariadicMode == x.Mode && v.Var.VariadicGeneric == x.Generic {
			return e.varName(v.Var)
		}
		if !x.Generic && ir.IsCopy(x.T.Elem) && x.T.Elem.Kind() != ir.KStruct {
			return e.expr(x.Elems[0], view)
		}
	}
	packed := e.fresh()
	elemType := e.variadicElementType(x.T.Elem, x.Mode)
	if x.Generic && x.Mode != "*" {
		elemType = "&" + e.rustType(x.T.Elem, false)
	}
	parts := []string{"let mut " + packed + ": ::std::vec::Vec<" + elemType + "> = ::std::vec::Vec::new();"}
	for i, v := range x.Elems {
		if !x.Spread[i] {
			parts = append(parts, packed+".push("+e.argument(v, param)+");")
			continue
		}
		n := e.fresh()
		if x.Mode == "*" {
			parts = append(parts, "for "+n+" in "+e.expr(v, owned)+" { "+packed+".push("+n+"); }")
			continue
		}
		code := n
		if ref, ok := v.(*ir.VarRef); ok && ir.BorrowedVariadic(ref.Var) {
			code = "*" + n
		} else if x.Generic {
			code = n
		} else if x.T.Elem == ir.String {
			code += ".as_str()"
		} else if ir.IsCopy(x.T.Elem) && x.T.Elem.Kind() != ir.KStruct {
			code = "*" + n
		}
		iterator := "(" + e.expr(v, view) + ").iter()"
		if x.Mode == "&" {
			iterator = "(" + e.place(v) + ").iter_mut()"
			if ref, ok := v.(*ir.VarRef); ok && ir.BorrowedVariadic(ref.Var) {
				code = "&mut **" + n
			}
		}
		parts = append(parts, "for "+n+" in "+iterator+" { "+packed+".push("+code+"); }")
	}
	parts = append(parts, packed)
	prefix := "&"
	if x.Mode == "&" {
		prefix = "&mut "
	}
	return prefix + "({ " + strings.Join(parts, " ") + " })[..]"
}

func (e *emitter) variadicInput(binding *ir.VariadicInput) string {
	t := e.paramType(binding.Param)
	if binding.Param.Generic && binding.Param.Mode != "*" {
		t = "&" + e.rustType(binding.Param.Type, false)
	}
	return "let " + e.varName(binding.Var) + ": " + t + " = " + e.argument(binding.Value, binding.Param) + ";"
}

func (e *scanState) scanVariadicArgs(x *ir.VariadicArgs) {
	for _, binding := range x.Prepare {
		e.scanVariable(binding.Var)
		e.scanExpr(binding.Value)
	}
	e.scanType(x.T)
	for _, elem := range x.Elems {
		e.scanExpr(elem)
	}
}
