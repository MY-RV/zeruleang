// Aritmética de checked y de las variantes que se llaman con depth.
package rust

import (
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

// / y % ya fallan en los dos perfiles, con mensajes distintos para cero
// y para MIN / -1. Conservamos esos operadores y el origen del pánico.
func checkedMethod(op string) string {
	switch op {
	case "+", "+=":
		return "add"
	case "-", "-=":
		return "sub"
	case "*", "*=":
		return "mul"
	}
	return ""
}

// Antes de convertir la cantidad se comprueba su valor completo. El cast a
// u128 deja también las cantidades negativas fuera del ancho del operando.
func (e *emitter) shiftCount(left, right ir.Type, value string) string {
	if right.Kind() == ir.KTypeParam {
		// Todos los miembros de Integer caben en i128, incluidos isize y usize.
		value = "::std::convert::TryInto::<i128>::try_into(" + value + ").ok().unwrap()"
	}
	if e.checked != "" {
		n := e.temp()
		t := e.rustType(left, false)
		value = "{ let " + n + " = " + value + "; assert!((" + n + " as u128) < (::std::mem::size_of::<" + t + ">() * 8) as u128, " +
			`"corrimiento de {} bits en un {}", ` + n + ", ::std::any::type_name::<" + t + ">()); " + n + " }"
	}
	if left.Kind() == ir.KTypeParam && right.Kind() != ir.KTypeParam {
		value = "((" + value + ") as i128)"
	}
	return value
}

func (e *emitter) assignmentValue(t ir.Type, op string, rhs ir.Expr, mode ctx, buffer bool) string {
	value := e.storageValue(rhs, mode, buffer)
	if ir.IsShift(op) {
		return e.shiftCount(t, rhs.Type(), value)
	}
	return value
}

func (e *emitter) checkedInt(t ir.Type, method string, args ...string) string {
	return e.rustType(t, false) + "::checked_" + method + "(" + strings.Join(args, ", ") + `).expect("attempt to calculate with overflow")`
}

func (e *emitter) intBinary(t ir.Type, op, left, right string) string {
	if method := checkedMethod(op); e.checked != "" && method != "" && ir.IsInt(t) {
		return e.checkedInt(t, method, left, right)
	}
	return left + " " + op + " " + right
}

// En un compuesto primitivo Rust evalúa la derecha antes de tomar el
// préstamo exclusivo. El lugar puede incluir un índice, global o puntero:
// hay que acceder a él una sola vez y escribir solo si la cuenta salió bien.
func (e *emitter) assign(target string, t ir.Type, op, value string) {
	method := checkedMethod(op)
	if e.checked == "" || method == "" || !ir.IsInt(t) {
		e.line("%s %s %s;", target, op, value)
		return
	}
	rhs := e.temp()
	e.line("let %s = %s;", rhs, value)
	e.checkedStore(target, t, method, rhs)
}

func (e *emitter) checkedStore(target string, t ir.Type, method, rhs string) {
	slot := e.temp()
	e.line("let %s = &mut %s;", slot, target)
	e.line("*%s = %s;", slot, e.checkedInt(t, method, "*"+slot, rhs))
}

func (e *emitter) mulTimeU128(value, factor string) string {
	fn := "mul_time_u128"
	if e.checked != "" {
		fn = "checked_mul_time_u128"
	}
	return "crate::zr_rt::" + fn + "(" + value + ", " + factor + ")"
}

// Un factor mayor que i128::MAX todavía puede producir 0 o i128::MIN.
const checkedWideTimeIntRuntime = `
pub(super) fn checked_mul_time_u128(value: i128, factor: u128) -> i128 {
    if value == 0 { return 0; }
    if value == -1 && factor == i128::MIN.unsigned_abs() { return i128::MIN; }
    i128::try_from(factor).ok().and_then(|n| value.checked_mul(n))
        .expect("attempt to multiply with overflow")
}
`

// Las referencias y las interfaces eligen su variante al recibir el origen
// de checked_arrow. Las llamadas ordinarias siguen usando la función original.
func (p *plan) checkedVariant(f *ir.Func) {
	if p.checkedClones == nil {
		p.checkedClones = map[*ir.Func]*ir.Func{}
	}
	base := baseFunc(f)
	p.checkedClones[base] = base
}

func (p *plan) checkedTarget(f *ir.Func) {
	if !checkedInterfaceDispatch(f) {
		p.checkedVariant(f)
		return
	}
	if ir.FuncWaits(f) {
		// La llamada devuelve el futuro antes de entrar al cuerpo. También
		// / y % necesitan recibir el origen al comenzar el sondeo.
		for impl := range p.program.Dispatch[ir.FuncOrigin(f)] {
			p.checkedVariant(impl)
		}
		return
	}
	base := baseFunc(f)
	iface := base.Owner.(*ir.Interface)
	for i, method := range iface.Methods {
		if baseFunc(method) != base {
			continue
		}
		for _, methods := range iface.MethodSets {
			if i < len(methods) && methods[i] != nil && needsCheckedVariant(baseFunc(methods[i]).Body) {
				p.checkedVariant(methods[i])
			}
		}
	}
}

func (e *emitter) checkedDispatch(origin, ordinary, variant string, args []string, wait bool) string {
	param := e.fresh("origin")
	suffix := ""
	if wait {
		suffix = ".await"
	}
	checked := variant + "(" + strings.Join(append(args, param), ", ") + ")" + suffix
	return "match " + origin + " { ::std::option::Option::Some(" + param + ") => " + checked + ", _ => " + ordinary + suffix + " }"
}

func checkedVariantOp(op string, t ir.Type) bool {
	if ir.IsShift(op) {
		return ir.IsBitInteger(t)
	}
	return checkedMethod(op) != "" && ir.IsInt(t)
}

// Un destino indirecto solo necesita otra variante si el perfil puede
// cambiar el resultado de una cuenta en su propio cuerpo.
func needsCheckedVariant(body *ir.Block) bool {
	found := false
	ir.Walk(body, func(node any) bool {
		switch x := node.(type) {
		case *ir.Checked, *ir.Task, *ir.Arrow, *ir.Generator:
			return false
		case *ir.BlockExpr:
			return !x.CheckedScope
		case *ir.Unary:
			found = found || x.Op == "-" && ir.IsInt(x.Type())
		case *ir.Binary:
			found = found || x.Protocol == nil && checkedVariantOp(x.Op, x.T) || checkedMethod(x.Op) != "" && ir.IsTime(x.T)
		case *ir.TimeCall:
			found = found || ir.IsTime(x.T) && x.X != nil && (x.Unit > 1 || x.X.Type() == ir.U128)
		case *ir.Call:
			found = found || x.Func.Name == "abs" && (x.Func.IsNumberMethod() && ir.IsSigned(x.Func.Owner) || x.Func.NumberListMethod().HasCheckedAbs())
			found = found || x.Func.MayLimitNumberMath() || x.Func.NumberListMethod().HasNumberMathLimitation()
		case *ir.Assign:
			found = found || checkedVariantOp(x.Op, x.Var.Type)
		case *ir.FieldAssign:
			found = found || checkedVariantOp(x.Op, x.Target.Type())
		case *ir.IndexAssign:
			found = found || checkedVariantOp(x.Op, x.Target.Type())
		case *ir.PointerAssign:
			found = found || checkedVariantOp(x.Op, x.Target.Type())
		}
		return !found
	})
	return found
}

func (e *scanState) scanChecked(x *ir.Checked) {
	e.usesRuntime = true
	e.usesChecked = true
	e.usesError = true
	prior := e.insideChecked
	e.insideChecked = true
	e.scanStmt(x.Body)
	e.insideChecked = prior
}
