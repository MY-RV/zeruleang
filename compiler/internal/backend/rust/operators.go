package rust

import (
	"fmt"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

func prec(op string) int {
	switch op {
	case "*", "/", "%":
		return 10
	case "+", "-":
		return 9
	case "<<", ">>":
		return 8
	case "&":
		return 7
	case "^":
		return 6
	case "|":
		return 5
	case "==", "!=", "<", "<=", ">", ">=":
		return 4
	case "&&":
		return 3
	case "||":
		return 2
	}
	return 0
}

func isCmp(op string) bool { return prec(op) == 4 }

// operand emite un hijo de un operador binario de precedencia p, con paréntesis si hace falta.
func (e *emitter) operand(x ir.Expr, p int, right bool) string {
	mode := natural
	if p >= prec("|") && p <= prec("<<") && x.Type().Kind() == ir.KTypeParam {
		mode = owned
	}
	code := e.expr(x, mode)
	switch x := x.(type) {
	case *ir.Binary:
		if x.T == ir.String && x.Op == "+" {
			return code // format!(…) es atómico
		}
		cp := prec(x.Op)
		if cp < p || (right && cp == p) || (isCmp(x.Op) && p == 4) {
			return "(" + code + ")"
		}
	case *ir.Cond:
		return "(" + code + ")"
	}
	return code
}

// Cada lado puede ser dueño de su valor o solo prestarlo; se comparan prestados.
func (e *emitter) optionalEqual(x *ir.Binary, o *ir.Optional) string {
	side := func(x ir.Expr) string {
		if some, ok := x.(*ir.Some); ok {
			value := e.argument(some.X, &ir.Var{Type: o.Elem})
			if ir.IsCopy(o.Elem) {
				value = "&(" + value + ")"
			}
			return e.some + "(" + value + ")"
		}
		if ir.OptionalReadLoan(x) {
			return e.expr(x, natural)
		}
		return "::std::option::Option::as_ref(" + e.argument(x, &ir.Var{Type: o}) + ")"
	}
	l, r := e.temp(), e.temp()
	code := "(match (" + side(x.X) + ", " + side(x.Y) + ") { (" + e.some + "(" + l + "), " + e.some + "(" + r + ")) => " + l + " == " + r +
		", (" + e.none + ", " + e.none + ") => true, _ => false })"
	if x.Op == "!=" {
		return "(!" + code + ")"
	}
	return code
}

func comparesByParts(x *ir.Binary) bool {
	return x.Protocol == nil && (x.Op == "==" || x.Op == "!=") && ir.ComparesByParts(x.X.Type())
}

func (e *emitter) binary(x *ir.Binary, c ctx) string {
	if x.Op == "===" {
		return e.identity(x)
	}
	if comparesByParts(x) {
		if o, ok := x.X.Type().(*ir.Optional); ok {
			return e.optionalEqual(x, o)
		}
		p := &ir.Var{Type: x.X.Type()}
		return "(" + e.argument(x.X, p) + " " + x.Op + " " + e.argument(x.Y, p) + ")"
	}
	if x.HandleComparison() {
		return e.handleComparison(x)
	}
	if x.Protocol != nil {
		return e.protocolBinary(x, c)
	}
	if ir.IsTime(x.X.Type()) || ir.IsTime(x.Y.Type()) {
		return e.timeBinary(x, c)
	}
	if tp, ok := x.X.Type().(*ir.TypeParam); ok && isCmp(x.Op) && (tp.Has("Ordered") || tp.Has("Equatable")) {
		l, r := e.temp(), e.temp()
		a, b := l, r
		if x.Op == ">" || x.Op == "<=" {
			a, b = b, a
		}
		op := x.Op
		if op == ">" || op == "<=" || op == ">=" {
			op = "<"
		}
		value := a + " " + op + " " + b
		if x.Op == "<=" || x.Op == ">=" {
			value = "!(" + value + ")"
		}
		p := &ir.Var{Type: tp, Generic: true}
		return "{ let " + l + " = " + e.argument(x.X, p) + "; let " + r + " = " + e.argument(x.Y, p) + "; " + value + " }"
	}
	if ir.IsText(x.X.Type()) && ir.IsText(x.Y.Type()) {
		if x.Op == "+" {
			code := e.textBuild("format!(\"{}{}\", "+e.text8(x.X)+", "+e.text8(x.Y)+")", x.T)
			return e.valueAdapt(code, x.T, c)
		}
		if x.Op == "==" || x.Op == "!=" {
			if x.X.Type() == ir.String && x.Y.Type() == ir.String {
				return "(&(" + e.textView(x.X) + ")[..] " + x.Op + " &(" + e.textView(x.Y) + ")[..])"
			}
			return "(" + e.text8(x.X) + " " + x.Op + " " + e.text8(x.Y) + ")"
		}
	}
	if x.T == ir.String { // a + b con strings
		return adapt(fmt.Sprintf("format!(\"{}{}\", %s, %s)", e.expr(x.X, natural), e.expr(x.Y, natural)), c, true)
	}
	p := prec(x.Op)
	if isCmp(x.Op) && x.X.Type() == ir.String && x.Op != "==" && x.Op != "!=" {
		return fmt.Sprintf("%s %s %s", e.expr(x.X, asStr), x.Op, e.expr(x.Y, asStr))
	}
	left, right := e.operand(x.X, p, false), e.operand(x.Y, p, true)
	if ir.IsShift(x.Op) {
		right = e.shiftCount(x.T, x.Y.Type(), right)
	}
	return e.intBinary(x.T, x.Op, left, right)
}

func (e *emitter) unary(x *ir.Unary) string {
	mode := natural
	if x.Op == "~" && x.Type().Kind() == ir.KTypeParam {
		mode = owned
	}
	inner := e.expr(x.X, mode)
	if e.checked != "" && x.Op == "-" && ir.IsInt(x.Type()) {
		return e.checkedInt(x.Type(), "neg", inner)
	}
	switch y := x.X.(type) {
	case *ir.Binary, *ir.Cond, *ir.OptionalTruth:
		inner = "(" + inner + ")"
	case *ir.Const:
		if strings.HasPrefix(y.Text, "-") {
			inner = "(" + inner + ")"
		}
	}
	if x.Op == "~" {
		return "!" + inner
	}
	return x.Op + inner
}

func (e *emitter) cond(x *ir.Cond, c ctx) string {
	bc := natural
	if ir.IsOwned(x.Type()) || x.Type().Kind() == ir.KStruct {
		bc = owned
	}
	buffer := e.usesBuffers && bufferExpr(x)
	code := fmt.Sprintf("if %s { %s } else { %s }", e.expr(x.C, natural), e.storageValue(x.A, bc, buffer), e.storageValue(x.B, bc, buffer))
	if x.Type() == ir.String {
		if c == view {
			return "&(" + code + ")"
		}
		return adapt(code, c, false)
	}
	if x.Type().Kind() == ir.KArray {
		return arrayAdapt("("+code+")", c)
	}
	if ir.IsOwned(x.Type()) && c == view {
		return "&(" + code + ")"
	}
	return code
}

func (e *scanState) scanBits(op string, t ir.Type, rhs ir.Expr) {
	switch op {
	case "<<", ">>", "<<=", ">>=":
		e.usesShifts, e.usesRuntime = true, true
	case "&", "|", "^", "&=", "|=", "^=":
	default:
		return
	}
	if t.Kind() == ir.KTypeParam || rhs.Type().Kind() == ir.KTypeParam {
		e.usesGenericBits = true
	}
}

func (e *scanState) scanBinary(x *ir.Binary) {
	if comparesByParts(x) {
		e.compareParts(x.X.Type(), false)
	}
	if x.Protocol == nil {
		e.scanBits(x.Op, x.T, x.Y)
	}
	if ir.IsInt(x.T) && !isCmp(x.Op) {
		e.usesRuntime = true
	}
	if x.T == ir.Time && x.Y.Type() == ir.U128 {
		e.usesWideTimeInt = true
	}
	e.scanExpr(x.X)
	e.scanExpr(x.Y)
}
