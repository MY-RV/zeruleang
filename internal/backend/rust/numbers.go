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
	success := "::std::result::Result::Ok(" + value + ")"
	if ir.IsText(x.X.Type()) && ir.IsFloat(x.T) {
		success = "if " + value + ".is_finite() { " + success + " } else { ::std::result::Result::Err(" + e.errorName() + " { msg: " + e.stringType + "::from(" + quote("número fuera de rango") + ") }) }"
	}
	return "(match " + input + " { ::std::result::Result::Ok(" + value + ") => " + success + ", ::std::result::Result::Err(" + failure + ") => ::std::result::Result::Err(" + e.errorName() + " { msg: " + failure + ".to_string() }) })"
}
