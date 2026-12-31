package rust

import "github.com/my-rv/zeruleang/compiler/internal/ir"

func (e *emitter) coalesce(x *ir.Coalesce, c ctx) string {
	if x.Borrowed {
		code := "(" + e.expr(x.X, natural) + ").unwrap_or(" + e.expr(x.Y, view) + ")"
		if c == owned {
			return code + ".to_owned()"
		}
		return code
	}
	if _, nilLeft := x.X.(*ir.Nil); nilLeft {
		return e.expr(x.Y, c)
	}
	name := e.fresh()
	present := name
	if ir.OptionalReadLoan(x.X) {
		present = "*" + name
	}
	if x.T.Kind() == ir.KOptional && x.X.Type().(*ir.Optional).Elem != x.T {
		present = e.some + "(" + present + ")"
	}
	buffer := e.usesBuffers && bufferExpr(x)
	code := "match " + e.storageValue(x.X, owned, buffer) + " { " + e.some + "(" + name + ") => " + present + ", " + e.none + " => " + e.storageValue(x.Y, owned, buffer) + " }"
	return e.valueAdapt("("+code+")", x.T, c)
}

func (e *emitter) nilValue(x *ir.Nil, c ctx) string {
	if o, ok := x.Type().(*ir.Optional); ok && o.Elem == ir.Never {
		return e.none + "::<()>"
	}
	if c == view && !ir.IsCopy(x.Type()) {
		return "&" + e.none
	}
	return e.none
}

func (e *emitter) someValue(x *ir.Some, c ctx) string {
	if u, ok := x.X.(*ir.Unwrap); c == view && ok && u.X.Type() == x.Type() {
		return e.expr(u.X, view)
	}
	payload := e.expr(x.X, owned)
	code := e.some + "(" + payload + ")"
	if c == view && !ir.IsCopy(x.Type()) {
		return "&" + code
	}
	return code
}

func (e *emitter) optionalTruth(x *ir.OptionalTruth) string {
	if ir.OptionalReadLoan(x.X) {
		return "(" + e.expr(x.X, natural) + ").copied().unwrap_or(false)"
	}
	if ir.OptionalMutableLoan(x.X) {
		return e.optionalLoanRead(x.X) + ".copied().unwrap_or(false)"
	}
	return "(" + e.expr(x.X, natural) + ").unwrap_or(false)"
}

func (e *emitter) unwrap(x *ir.Unwrap, c ctx) string {
	if ir.OptionalReadLoan(x.X) {
		value := "(" + e.expr(x.X, natural) + ").unwrap()"
		if ir.IsCopy(x.Type()) {
			return "(*" + value + ")"
		}
		if c == owned {
			return e.ownView(value, x.Type())
		}
		return value
	}
	if ir.OptionalMutableLoan(x.X) {
		return e.optionalLoanUnwrap(x, c)
	}
	code := e.expr(x.X, natural)
	unwrap := ".unwrap()"
	if ir.IsCopy(x.Type()) {
		return "(" + code + ")" + unwrap
	}
	if c == owned {
		return "(" + e.expr(x.X, owned) + ")" + unwrap
	}
	if x.Type() == ir.String {
		return "(" + code + ").as_deref()" + unwrap
	}
	return "(" + code + ").as_ref()" + unwrap
}
