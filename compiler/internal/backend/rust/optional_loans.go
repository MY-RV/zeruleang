package rust

import "github.com/my-rv/zeruleang/compiler/internal/ir"

func (e *emitter) optionalLoanType(t *ir.Optional) string {
	return e.optionType + "<&mut " + e.rustType(t.Elem, false) + ">"
}

// Una llamada entrega el préstamo directamente; una variable lo vuelve a
// prestar porque todavía puede necesitarse después de esta expresión.
func (e *emitter) optionalLoan(x ir.Expr, mutable bool) string {
	if call, ok := x.(*ir.OptionalCall); ok {
		return "(" + e.optionalCallCode(call) + ")"
	}
	ref := x.(*ir.VarRef)
	method := "as_deref"
	if mutable {
		method = "as_deref_mut"
	}
	return "(" + e.varName(ref.Var) + ")." + method + "()"
}

func (e *emitter) optionalLoanRead(x ir.Expr) string {
	code := e.optionalLoan(x, false)
	if _, ok := x.(*ir.OptionalCall); ok {
		code += ".as_deref()"
	}
	return code
}

func (e *emitter) optionalLoanValue(x ir.Expr, c ctx) string {
	code := e.optionalLoanRead(x)
	if c == view || c == owned {
		code += ".cloned()"
	}
	return e.valueAdapt(code, x.Type(), c)
}

func (e *emitter) optionalLoanUnwrap(x *ir.Unwrap, c ctx) string {
	code := e.optionalLoan(x.X, false) + ".unwrap()"
	if ir.IsCopy(x.Type()) {
		return "(*" + code + ")"
	}
	if c == owned {
		return e.ownView(code, x.Type())
	}
	if c == asStr && x.Type() == ir.String {
		return code + ".as_str()"
	}
	return code
}
