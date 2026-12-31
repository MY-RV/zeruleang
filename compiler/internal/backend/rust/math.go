package rust

import (
	"fmt"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

const (
	negativeIntegerRoot = "square root of a negative integer"
	reversedClampBounds = "clamp(): minimum is greater than maximum"
)

func mathLibrary(m *ir.Module) bool {
	return m != nil && m.Package == ir.MathModule && m.Path == ir.MathModule+".zr"
}

func mathNamespace(st *ir.Struct) bool {
	return st.Name == "Math" && mathLibrary(st.Module)
}

// Estas listas solo describen las firmas que el compilador verifica en zr:math.
func mathConstraintUnion(u *ir.Union) bool {
	return mathLibrary(u.Module) && u.TypeList != nil && (u.TypeList.Name == "Decimal" || u.TypeList.Name == "Number")
}

func (e *emitter) mathMethod(t ir.Type, owner, name string, args []string) string {
	switch name {
	case "pow":
		if ir.IsInt(t) {
			return e.checkedInt(t, "pow", args...)
		}
		name = "powf"
	case "sqrt":
		if ir.IsInt(t) {
			if ir.IsSigned(t) {
				return owner + "::checked_isqrt(" + args[0] + ").unwrap_or_else(|| " + mathLimit(negativeIntegerRoot) + ")"
			}
			name = "isqrt"
		}
	case "sign":
		if ir.IsFloat(t) {
			value := e.fresh("sign")
			return fmt.Sprintf("({ let %s: %s = %s; if %s == 0.0 { 0.0 } else { %s.signum() } })", value, owner, args[0], value, value)
		}
		if !ir.IsSigned(t) {
			return "(((" + args[0] + ") != 0) as " + owner + ")"
		}
		name = "signum"
	case "clamp":
		return e.mathClamp(owner, args)
	case "toRadians":
		name = "to_radians"
	case "toDegrees":
		name = "to_degrees"
	case "isNaN":
		name = "is_nan"
	case "isInfinite":
		name = "is_infinite"
	case "isFinite":
		name = "is_finite"
	}
	return owner + "::" + name + "(" + strings.Join(args, ", ") + ")"
}

func (e *emitter) mathClamp(owner string, args []string) string {
	value, lower, upper := e.fresh("clamp"), e.fresh("min"), e.fresh("max")
	// Evaluamos cada argumento una vez. En decimales, los límites NaN no
	// ordenan el valor y un receptor NaN se devuelve tal cual.
	bindings := fmt.Sprintf("let %s: %s = %s; let %s: %s = %s; let %s: %s = %s;", value, owner, args[0], lower, owner, args[1], upper, owner, args[2])
	return fmt.Sprintf("({ %s if %s > %s { %s } else if %s < %s { %s } else if %s > %s { %s } else { %s } })",
		bindings, lower, upper, mathLimit(reversedClampBounds), value, lower, lower, value, upper, upper, value)
}

func mathLimit(message string) string {
	return "::std::panic::panic_any(crate::zr_rt::MathLimitation(" + quote(message) + "))"
}

func (e *plan) scanMathMethod(f *ir.Func) {
	if f.MayLimitNumberMath() {
		e.usesRuntime = true
		e.usesMathLimitation = e.usesMathLimitation || f.Name == "sqrt" || f.Name == "clamp"
	}
}

func (e *plan) scanMathLists() {
	for _, list := range e.typeLists {
		for _, method := range list.Methods {
			for _, implementation := range method.Implementations {
				e.scanMathMethod(implementation)
			}
		}
	}
}
