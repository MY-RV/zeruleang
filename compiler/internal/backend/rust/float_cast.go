package rust

import "github.com/my-rv/zeruleang/internal/ir"

func (e *emitter) floatNarrow(x *ir.NumberLookup) string {
	operand := e.expr(x.X, natural)
	value, rounded := e.fresh("decimal"), e.fresh("rounded")
	err := e.basicError(e.stringType + "::from(" + quote("número fuera de rango") + ")")
	return "{ let " + value + ": f64 = " + operand + "; let " + rounded + " = " + value +
		" as f32; if " + value + ".is_finite() && " + rounded + ".is_infinite() { " +
		"::std::result::Result::Err(" + err + ") } else { ::std::result::Result::Ok(" + rounded + ") } }"
}
