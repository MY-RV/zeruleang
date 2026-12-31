package check

import (
	"go/constant"
	"go/token"
	"strconv"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

func mathAccepts(t ir.Type, spec ir.MathOperation) bool {
	if p, ok := t.(*ir.TypeParam); ok {
		members := p.ListMembers()
		if len(members) == 0 {
			return false
		}
		for _, member := range members {
			if !mathAccepts(member, spec) {
				return false
			}
		}
		return true
	}
	return ir.IsFloat(t) || !spec.FloatOnly && ir.IsInt(t)
}

// Las operaciones internas reutilizan la emisión numérica y el despacho de
// listas de tipos. Estas firmas no participan en la resolución de métodos.
func mathImplementation(t ir.Type, name string) *ir.Func {
	spec, ok := ir.LookupMathOperation(name)
	if !ok || !mathAccepts(t, spec) {
		return nil
	}
	fn := &ir.Func{Name: name, Owner: t, Ret: t, Vis: "pub",
		Receiver: &ir.Var{Name: "this", Type: t, Param: true}}
	if spec.Predicate {
		fn.Ret = ir.Bool
	}
	for _, param := range spec.Params {
		pt := t
		if name == "pow" && ir.IsInt(t) {
			pt = ir.U32
		}
		fn.Params = append(fn.Params, &ir.Var{Name: param, Type: pt, Param: true})
	}
	return fn
}

func (c *checker) mathOperation(t ir.Type, name string) *ir.Func {
	if p, ok := t.(*ir.TypeParam); ok {
		for _, constraint := range p.Constraints {
			if constraint.List == nil {
				continue
			}
			if signature := c.commonListSignature(constraint.List, name, true); signature != nil {
				return c.specialize(signature, map[*ir.TypeParam]ir.Type{signature.Owner.(*ir.TypeParam): p})
			}
		}
		return nil
	}
	return mathImplementation(t, name)
}

func (c *checker) adviceName(base string) string {
	name := base
	for i := 1; c.userName(name); i++ {
		name = base + strconv.Itoa(i)
	}
	return name
}

func (c *checker) floatAdvice(name string, arg syntax.Expr, spec ir.MathOperation) string {
	if len(spec.Params) > 0 {
		return "pass two floats to " + name + " after checking each conversion with value, err := x as f64"
	}
	_, operand := c.file.ExpressionAt(arg.ExprPos())
	if n, ok := arg.(*syntax.IntLit); ok {
		operand = n.Text + n.Suffix
	}
	if operand == "" {
		operand = "x"
	}
	f, err := c.adviceName("f"), c.adviceName("err")
	return "write " + f + ", " + err + " := " + operand + " as f64; if " + err + " != nil { raise " + err + " }; " + name + "(" + f + ")"
}

func (c *checker) legacyMathMethod(owner ir.Type, name string, sel *syntax.Selector) bool {
	spec, ok := ir.LookupMathOperation(name)
	if !ok || !mathAccepts(owner, ir.MathOperation{}) {
		return false
	}
	params := append([]string{"x"}, spec.Params...)
	switch name {
	case "min", "max":
		params[0] = "a"
	case "atan2":
		params[0] = "y"
	}
	advice := "write " + name + "(" + strings.Join(params, ", ") + ")"
	if spec.FloatOnly && ir.IsInt(owner) {
		advice = c.floatAdvice(name, sel.X, spec)
	}
	c.errf(sel.Pos, "%s has no method %s; import it with import { %s } from \"zr:math\" and %s", owner, name, name, advice)
	return true
}

func mathOperands(args []syntax.Expr, hint func(syntax.Expr) ir.Type) ir.Type {
	t := hint(args[0])
	typed := !isUntyped(args[0])
	for _, arg := range args[1:] {
		untyped := isUntyped(arg)
		if typed && untyped {
			continue
		}
		other := hint(arg)
		if !typed && !untyped || ir.CanWiden(t, other) {
			t = other
		}
		typed = typed || !untyped
	}
	return t
}

func (c *checker) mathCallHint(fn *ir.Func, explicit []*syntax.TypeExpr, args []syntax.Expr) ir.Type {
	spec, _ := ir.LookupMathOperation(fn.Name)
	if len(args) != len(spec.Params)+1 {
		return ir.Invalid
	}
	if spec.Predicate {
		return ir.Bool
	}
	if len(explicit) != 0 {
		return c.valueTypeArg(explicit[0])
	}
	if spec.Mixed {
		return mathOperands(args, c.typeHint)
	}
	return c.typeHint(args[0])
}

func (c *checker) mathCall(call *syntax.Call, decl *ir.Func, explicit []*syntax.TypeExpr, want ir.Type) ir.Expr {
	name := decl.Name
	spec, _ := ir.LookupMathOperation(name)
	if len(call.Args) != len(spec.Params)+1 {
		c.errf(call.Pos, "%s() takes %d argument(s), got %d", name, len(spec.Params)+1, len(call.Args))
		return c.unresolvedCall(call)
	}
	var explicitBase ir.Type
	if len(explicit) > 0 {
		if len(explicit) != len(decl.TypeParams) {
			c.errf(call.Pos, "%s takes %d types, got %d", name, len(decl.TypeParams), len(explicit))
			return c.unresolvedCall(call)
		}
		explicitBase = c.valueTypeArg(explicit[0])
	}
	args := call.Args
	values := make([]ir.Expr, 0, len(args))
	if spec.Mixed && explicitBase == nil && len(args) == 2 {
		x, y := c.operands(args[0], args[1], want)
		values = append(values, x, y)
	} else if spec.Mixed && explicitBase == nil {
		values = c.clampOperands(args, want)
	} else {
		hint := ir.Invalid
		if explicitBase != nil {
			hint = explicitBase
		} else if isUntyped(args[0]) && ir.IsNumeric(want) {
			hint = want
		}
		values = append(values, c.expr(args[0], hint))
		if explicitBase != nil {
			c.assignable(values[0], explicitBase, args[0].ExprPos())
		}
	}
	base := values[0].Type()
	if base == ir.Invalid {
		return bad
	}
	op := c.mathOperation(base, name)
	if op == nil {
		if spec.FloatOnly && ir.IsInt(base) {
			c.errf(call.Pos, "%s() needs a float, got %s; %s", name, base, c.floatAdvice(name, args[0], spec))
		} else {
			c.errf(call.Pos, "%s() is not available for %s; use a compatible numeric type", name, base)
		}
		return bad
	}
	if len(explicit) == 2 && c.valueTypeArg(explicit[1]) != op.Params[0].Type {
		c.errf(call.Pos, "%s() needs an exponent of type %s", name, op.Params[0].Type)
		return bad
	}
	for i := len(values); i < len(args); i++ {
		x := c.expr(args[i], op.Params[i-1].Type)
		// El exponente decimal debe tener la misma precisión que la base.
		if widen, ok := x.(*ir.NumberWiden); ok && name == "pow" && ir.IsFloat(base) {
			x = widen.X
		}
		values = append(values, x)
	}
	for i, p := range op.Params {
		c.assignable(values[i+1], p.Type, args[i+1].ExprPos())
	}
	out := &ir.Call{Func: op, Receiver: values[0], Args: values[1:]}
	if name == "clamp" {
		c.checkClamp(out, call.Pos)
	}
	return out
}

func (c *checker) clampOperands(args []syntax.Expr, want ir.Type) []ir.Expr {
	hint := mathOperands(args, c.typeHint)
	if isUntyped(args[0]) && isUntyped(args[1]) && isUntyped(args[2]) && ir.IsNumeric(want) {
		hint = want
	}
	values := make([]ir.Expr, 0, len(args))
	for _, arg := range args {
		t := ir.Invalid
		if isUntyped(arg) {
			t = hint
		}
		values = append(values, c.expr(arg, t))
	}
	common := values[0].Type()
	for _, arg := range values[1:] {
		if ir.CanWiden(common, arg.Type()) {
			common = arg.Type()
		}
	}
	for i, arg := range values {
		values[i] = widenNumber(arg, common)
	}
	return values
}

func (c *checker) mathValue(fun syntax.Expr, decl *ir.Func, want ir.Type) ir.Expr {
	expected, ok := want.(*ir.Function)
	if !ok {
		c.errf(fun.ExprPos(), "%s needs an expected function type; annotate the signature or call it with (…)", decl.Name)
		return bad
	}
	if len(expected.Params) != len(decl.Params) {
		c.errf(fun.ExprPos(), "%s needs a signature with %d parameter(s)", decl.Name, len(decl.Params))
		return bad
	}
	p := fun.ExprPos()
	call := &syntax.Call{Pos: p, Fun: fun}
	arrow := &syntax.Arrow{Pos: p, Value: call}
	for range expected.Params {
		name := c.freshName("arg")
		arrow.Params = append(arrow.Params, &syntax.Param{Name: name, Pos: p})
		call.Args = append(call.Args, &syntax.Ident{Name: name, Pos: p})
	}
	return c.arrowExpr(arrow, expected)
}

func (c *checker) mathAssociated(sel *syntax.Selector) *ir.Func {
	if id, ok := sel.X.(*syntax.Ident); sel.Associated && ok {
		if st := c.namedStruct(id.Name); st != nil {
			if fn := c.method(st, sel.Name, true); fn.IsMathDeclaration() {
				return fn
			}
		}
	}
	return nil
}

func (c *checker) mathCallbackResult(e syntax.Expr, input ir.Type) ir.Type {
	var fn *ir.Func
	switch e := unparen(e).(type) {
	case *syntax.Ident:
		fn = c.funcs[e.Name]
	case *syntax.Selector:
		fn = c.mathAssociated(e)
	}
	if !fn.IsMathDeclaration() {
		return nil
	}
	spec, _ := ir.LookupMathOperation(fn.Name)
	if len(spec.Params) != 0 || !mathAccepts(input, spec) {
		return ir.Invalid
	}
	if spec.Predicate {
		return ir.Bool
	}
	return input
}

func (c *checker) checkClamp(call *ir.Call, pos syntax.Pos) {
	lo, hi := call.Args[0], call.Args[1]
	if lo.Type() != call.Func.Params[0].Type || hi.Type() != call.Func.Params[1].Type {
		return
	}
	lower, upper := c.numberConstant(lo, pos), c.numberConstant(hi, pos)
	if lower != nil && upper != nil && constant.Compare(constantValue(lower), token.GTR, constantValue(upper)) {
		c.errf(pos, "clamp() needs a minimum less than or equal to the maximum")
	}
}
