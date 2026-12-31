package rust

import "github.com/my-rv/zeruleang/compiler/internal/ir"

func (e *emitter) numberLookup(x *ir.NumberLookup) string {
	target := e.rustType(x.T, false)
	if ir.IsInt(x.X.Type()) && ir.IsFloat(x.T) {
		operand := e.expr(x.X, natural)
		return "::std::result::Result::<" + target + ", " + e.errorName() + ">::Ok((" + operand + ") as " + target + ")"
	}
	if x.T == ir.Rune {
		return "::std::convert::TryInto::<u32>::try_into(" + e.expr(x.X, natural) + ").ok().and_then(::std::primitive::char::from_u32).ok_or_else(|| " +
			e.basicError(e.stringType+"::from("+quote("the number is not a Unicode rune")+")") + ")"
	}
	if x.X.Type() == ir.F64 && x.T == ir.F32 {
		return e.floatNarrow(x)
	}
	if ir.IsFloat(x.X.Type()) && ir.IsInt(x.T) {
		return e.floatToInt(x, target)
	}
	var input string
	if ir.IsText(x.X.Type()) {
		input = "(" + e.text8(x.X) + ").parse::<" + target + ">()"
	} else if x.X.Type() == ir.Rune {
		input = "<" + target + " as ::std::convert::TryFrom<u32>>::try_from((" + e.expr(x.X, natural) + ") as u32)"
	} else {
		input = "<" + target + " as ::std::convert::TryFrom<" + e.rustType(x.X.Type(), false) + ">>::try_from(" + e.expr(x.X, natural) + ")"
	}
	value, failure := e.fresh(), e.fresh()
	success := "::std::result::Result::Ok(" + value + ")"
	if ir.IsText(x.X.Type()) && ir.IsFloat(x.T) {
		success = "if " + value + ".is_finite() { " + success + " } else { ::std::result::Result::Err(" + e.basicError(e.stringType+"::from("+quote("number out of range")+")") + ") }"
	}
	return "(match " + input + " { ::std::result::Result::Ok(" + value + ") => " + success + ", ::std::result::Result::Err(" + failure + ") => ::std::result::Result::Err(" + e.basicError(failure+".to_string()") + ") })"
}

func (e *emitter) floatToInt(x *ir.NumberLookup, target string) string {
	operand := e.expr(x.X, natural)
	value := e.fresh("truncated")
	truncated := "::std::primitive::" + e.rustType(x.X.Type(), false) + "::trunc(" + operand + ")"
	if x.X.Type() == ir.F32 {
		truncated += " as f64"
	}
	// Convert the half-bound first: MAX / 2 + 1 is an exact power of two
	// for every integer type, including u128 and target-sized integers.
	primitive := "::std::primitive::" + target
	maxExclusive := "((" + primitive + "::MAX / 2 + 1) as f64) * 2.0"
	minInclusive := "(" + primitive + "::MIN as f64)"
	failure := "::std::result::Result::Err(" + e.basicError(e.stringType+"::from("+quote("number out of range")+")") + ")"
	success := "::std::result::Result::Ok(" + value + " as " + target + ")"
	return "{ let " + value + " = " + truncated + "; if " + value + ".is_nan() || " + value +
		" < " + minInclusive + " || " + value + " >= " + maxExclusive + " { " + failure + " } else { " + success + " } }"
}

func (e *emitter) numberCall(x *ir.Call) string {
	args := []string{e.expr(x.Receiver, natural)}
	for _, arg := range x.Args {
		args = append(args, e.expr(arg, natural))
	}
	return e.numberMethod(x.Func.Owner, x.Func.Name, args)
}

func (e *emitter) numberMethod(t ir.Type, name string, args []string) string {
	if name == "abs" && ir.IsInt(t) {
		if !ir.IsSigned(t) {
			return "(" + args[0] + ")"
		}
		if e.checked != "" {
			return e.checkedInt(t, "abs", args[0])
		}
	}
	switch name {
	case "toFixed":
		value, digits := e.temp(), e.temp()
		return "{ let " + value + " = " + args[0] + "; let " + digits + " = (" + args[1] + ") as usize; format!(\"{:.*}\", " + digits + ", " + value + ") }"
	case "countOnes":
		name = "count_ones"
	case "countZeros":
		name = "count_zeros"
	case "leadingZeros":
		name = "leading_zeros"
	case "trailingZeros":
		name = "trailing_zeros"
	case "rotateLeft":
		name = "rotate_left"
	case "rotateRight":
		name = "rotate_right"
	}
	owner := "::std::primitive::" + e.rustType(t, false)
	if ir.IsInt(t) && (name == "min" || name == "max") {
		owner = "<" + owner + " as ::std::cmp::Ord>"
	}
	return e.mathMethod(t, owner, name, args)
}
