package rust

import "github.com/my-rv/zeruleang/internal/ir"

func (e *emitter) numberLookup(x *ir.NumberLookup) string {
	target := e.rustType(x.T, false)
	var input string
	if ir.IsText(x.X.Type()) {
		input = "(" + e.text8(x.X) + ").parse::<" + target + ">()"
	} else {
		input = "<" + target + " as ::std::convert::TryFrom<" + e.rustType(x.X.Type(), false) + ">>::try_from(" + e.expr(x.X, natural) + ")"
	}
	value, failure := e.fresh(), e.fresh()
	success := "(" + e.some + "(" + value + "), " + e.none + ")"
	if ir.IsText(x.X.Type()) && ir.IsFloat(x.T) {
		success = "if " + value + ".is_finite() { " + success + " } else { (" + e.none + ", " + e.some + "(" + e.errorName() + " { msg: " + e.stringType + "::from(" + quote("número fuera de rango") + ") })) }"
	}
	return "(match " + input + " { ::std::result::Result::Ok(" + value + ") => " + success + ", ::std::result::Result::Err(" + failure + ") => (" + e.none + ", " + e.some + "(" + e.errorName() + " { msg: " + failure + ".to_string() })) })"
}
