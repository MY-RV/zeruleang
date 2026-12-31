package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
	"go/constant"
	"go/token"
	"math"
	"strconv"
)

type constantInfo struct {
	extern map[string]*ir.Func
	owner  *checker
	syntax *syntax.ConstDecl
	active bool
}

func (c *checker) resolveConstant(v *ir.Constant) {
	info := c.constantDecls[v]
	if info == nil || v.Value != nil {
		return
	}
	c = info.owner
	if info.active {
		c.errf(info.syntax.Pos, "constant %s depends on itself; break the cycle", v.Name)
		v.Value = bad
		return
	}
	info.active = true
	defer func() { info.active = false }()
	v.Value = c.constantInitializer(info.syntax.Value, ir.Invalid)
	v.T = v.Value.Type()
}

func (c *checker) resolveGlobal(g *ir.Global, d *syntax.GlobalDecl) {
	want := ir.Invalid
	if d.Type != nil {
		want = c.resolveType(d.Type)
	}
	g.Value = c.constantInitializer(d.Value, want)
	g.Var.Type = want
	if d.Type == nil {
		g.Var.Type = g.Value.Type()
	}
}

func (c *checker) constantInitializer(e syntax.Expr, want ir.Type) ir.Expr {
	if !c.topConstantSyntax(e) {
		return bad
	}
	if c.st == nil {
		c.st = newFlowState()
	}
	x := c.expr(e, want)
	c.assignable(x, want, e.ExprPos())
	return c.foldConstant(x, e.ExprPos())
}

func (c *checker) topConstantSyntax(e syntax.Expr) bool {
	if call, _ := c.externNew(e); call != nil {
		c.errf(call.Pos, externPlacement)
		return false
	}
	switch e := unparen(e).(type) {
	case *syntax.Call:
		fun := e.Fun
		if app, ok := fun.(*syntax.TypeApply); ok {
			fun = app.X
		}
		if sel, ok := fun.(*syntax.Selector); ok && sel.Associated && !e.HandleWord {
			if id, ok := sel.X.(*syntax.Ident); ok && c.nameHint(id.Pos, id.Name) {
				return false
			}
		}
	case *syntax.Ident:
		if c.constants[e.Name] != nil {
			return true
		}
	case *syntax.IntLit, *syntax.FloatLit, *syntax.BoolLit, *syntax.RuneLit, *syntax.NilLit:
		return true
	case *syntax.StringLit:
		for _, p := range e.Parts {
			if p.Expr != nil {
				c.errf(e.Pos, "constant cannot contain interpolation; use a literal")
				return false
			}
		}
		return true
	case *syntax.CloneExpr:
		return c.topConstantSyntax(e.X)
	case *syntax.Unary:
		return c.topConstantSyntax(e.X)
	case *syntax.Binary:
		a := c.topConstantSyntax(e.X)
		b := c.topConstantSyntax(e.Y)
		return a && b
	case *syntax.ArrayLit:
		valid := true
		for _, x := range e.Elems {
			valid = c.topConstantSyntax(x) && valid
		}
		return valid
	case *syntax.StructLit:
		valid := true
		for _, field := range e.Fields {
			valid = c.topConstantSyntax(field.Value) && valid
		}
		return valid
	case *syntax.Selector:
		if id, ok := unparen(e.X).(*syntax.Ident); ok && c.constants[id.Name] != nil {
			return true
		}
		return c.constantSyntax(e)
	}
	c.errf(e.ExprPos(), "constant needs a constant expression; use literals and operators")
	return false
}

func (c *checker) foldConstant(x ir.Expr, pos syntax.Pos) (result ir.Expr) {
	result = x
	defer func() {
		if recover() != nil {
			c.errf(pos, "invalid constant expression; check division, range, and operators")
			result = bad
		}
	}()
	switch v := x.(type) {
	case *ir.ConstantRef:
		if v.Decl.Value == nil {
			return bad
		}
		return v.Decl.Value
	case *ir.NumberWiden:
		v.X = c.foldConstant(v.X, pos)
		if n, ok := v.X.(*ir.Const); ok {
			if ir.IsInt(v.T) {
				return c.intLit(pos, n.Text, v.T.String(), false, v.T)
			}
			text := n.Text
			if n.T == ir.F32 {
				value, _ := strconv.ParseFloat(text, 32)
				text = strconv.FormatFloat(value, 'g', -1, 64)
			}
			return c.floatLit(pos, text, v.T.String(), false, v.T)
		}
		return v
	case *ir.Some:
		v.X = c.foldConstant(v.X, pos)
		return v
	case *ir.Clone:
		v.X = c.foldConstant(v.X, pos)
		return v
	case *ir.FieldRef:
		v.X = c.foldConstant(v.X, pos)
		if s, ok := v.X.(*ir.StructLit); ok {
			for _, field := range s.Fields {
				if field.Field == v.Field {
					return field.Value
				}
			}
		}
		return v
	case *ir.ArrayLit:
		for i, elem := range v.Elems {
			v.Elems[i] = c.foldConstant(elem, pos)
		}
		return v
	case *ir.StructLit:
		for i, field := range v.Fields {
			v.Fields[i].Value = c.foldConstant(field.Value, pos)
		}
		return v
	case *ir.Binary:
		v.X = c.foldConstant(v.X, pos)
		if a := constantValue(v.X); a != nil && a.Kind() == constant.Bool {
			if v.Op == "&&" && !constant.BoolVal(a) || v.Op == "||" && constant.BoolVal(a) {
				return v.X
			}
		}
		v.Y = c.foldConstant(v.Y, pos)
		a, b := constantValue(v.X), constantValue(v.Y)
		if a == nil || b == nil {
			return v
		}
		ops := map[string]token.Token{
			"&": token.AND, "|": token.OR, "^": token.XOR, "<<": token.SHL, ">>": token.SHR,
			"+": token.ADD, "-": token.SUB, "*": token.MUL, "/": token.QUO, "%": token.REM, "&&": token.LAND, "||": token.LOR, "==": token.EQL, "!=": token.NEQ, "<": token.LSS, "<=": token.LEQ, ">": token.GTR, ">=": token.GEQ,
		}
		op := ops[v.Op]
		var out constant.Value
		switch {
		case op == token.SHL || op == token.SHR:
			count, ok := constant.Uint64Val(b)
			width := ir.Bits(v.Type())
			if !ok || count >= uint64(width) {
				// checkShift ya señaló la cantidad fuera de rango.
				return bad
			}
			out = constant.Shift(a, op, uint(count))
			if op == token.SHL {
				// Al desplazar se descartan los bits que salgan del tipo.
				one := constant.MakeInt64(1)
				modulus := constant.Shift(one, token.SHL, width)
				out = constant.BinaryOp(out, token.AND, constant.BinaryOp(modulus, token.SUB, one))
				if ir.IsSigned(v.Type()) && constant.BitLen(out) == int(width) {
					out = constant.BinaryOp(out, token.SUB, modulus)
				}
			}
		case v.Type() == ir.Bool && bitOperator(v.Op):
			left, right := constant.BoolVal(a), constant.BoolVal(b)
			switch op {
			case token.AND:
				out = constant.MakeBool(left && right)
			case token.OR:
				out = constant.MakeBool(left || right)
			case token.XOR:
				out = constant.MakeBool(left != right)
			}
		case op == token.QUO && ir.IsInt(v.Type()):
			out = constant.BinaryOp(a, token.QUO_ASSIGN, b)
		case op >= token.EQL && op <= token.GEQ:
			out = constant.MakeBool(constant.Compare(a, op, b))
		default:
			out = constant.BinaryOp(a, op, b)
		}
		if out.Kind() == constant.Unknown {
			panic("invalid constant")
		}
		if v.Type() == ir.String {
			return &ir.Str{Value: constant.StringVal(out)}
		}
		if v.Type() == ir.Bool {
			return &ir.Const{T: ir.Bool, Text: strconv.FormatBool(constant.BoolVal(out))}
		}
		if ir.IsInt(v.Type()) {
			return c.intLit(pos, out.ExactString(), v.Type().String(), false, v.Type())
		}
		n, _ := constant.Float64Val(out)
		if math.IsInf(n, 0) || v.Type() == ir.F32 && math.IsInf(float64(float32(n)), 0) {
			c.errf(pos, "constant does not fit in %s", v.Type())
			return bad
		}
		return c.floatLit(pos, strconv.FormatFloat(n, 'g', -1, 64), v.Type().String(), false, v.Type())
	case *ir.Unary:
		v.X = c.foldConstant(v.X, pos)
		a := constantValue(v.X)
		if a == nil {
			return v
		}
		if v.Op == "!" {
			return &ir.Const{T: ir.Bool, Text: strconv.FormatBool(!constant.BoolVal(a))}
		}
		if v.Op == "~" {
			bits := uint(0)
			if !ir.IsSigned(v.Type()) {
				bits = ir.Bits(v.Type())
			}
			return c.intLit(pos, constant.UnaryOp(token.XOR, a, bits).ExactString(), v.Type().String(), false, v.Type())
		}
		if v.Op == "-" {
			out := constant.UnaryOp(token.SUB, a, 0)
			if ir.IsInt(v.Type()) {
				return c.intLit(pos, out.ExactString(), v.Type().String(), false, v.Type())
			}
			n, _ := constant.Float64Val(out)
			return c.floatLit(pos, strconv.FormatFloat(n, 'g', -1, 64), v.Type().String(), false, v.Type())
		}
	}
	return result
}
func constantValue(x ir.Expr) constant.Value {
	switch v := x.(type) {
	case *ir.Const:
		if v.T == ir.Rune {
			return constant.MakeInt64(int64([]rune(v.Text)[0]))
		}
		if v.Type() == ir.Bool {
			return constant.MakeBool(v.Text == "true")
		}
		kind := token.INT
		if ir.IsFloat(v.Type()) {
			kind = token.FLOAT
		}
		return constant.MakeFromLiteral(v.Text, kind, 0)
	case *ir.Str:
		return constant.MakeString(v.Value)
	}
	return nil
}

// Inspect literal expressions without changing the expression emitted for Rust.
func (c *checker) constantTruth(x ir.Expr) (bool, bool) {
	probe := checker{module: c.module}
	n, ok := probe.conditionLiteral(x).(*ir.Const)
	if !ok || len(probe.errs) != 0 || n.T != ir.Bool {
		return false, false
	}
	return n.Text == "true", true
}

func (c *checker) conditionLiteral(x ir.Expr) ir.Expr {
	switch n := x.(type) {
	case *ir.Const:
		return roundedLiteral(n)
	case *ir.Str:
		return n
	case *ir.AlwaysTrue:
		return &ir.Const{T: ir.Bool, Text: "true"}
	case *ir.Unary:
		if a := c.conditionLiteral(n.X); a != nil {
			return c.foldConstant(&ir.Unary{X: a, Op: n.Op}, syntax.Pos{})
		}
	case *ir.NumberWiden:
		if a := c.conditionLiteral(n.X); a != nil {
			if k, ok := c.foldConstant(&ir.NumberWiden{X: a, T: n.T}, syntax.Pos{}).(*ir.Const); ok {
				return roundedLiteral(k)
			}
		}
	case *ir.Binary:
		if n.Protocol != nil {
			return nil
		}
		a, b := c.conditionLiteral(n.X), c.conditionLiteral(n.Y)
		if a == nil || b == nil {
			return nil
		}
		if ir.IsFloat(n.T) {
			// Native arithmetic rounds after every operation, including intermediate results.
			left, lok := a.(*ir.Const)
			right, rok := b.(*ir.Const)
			if !lok || !rok {
				return nil
			}
			f, _ := strconv.ParseFloat(left.Text, 64)
			g, _ := strconv.ParseFloat(right.Text, 64)
			var result float64
			switch n.Op {
			case "+":
				result = f + g
			case "-":
				result = f - g
			case "*":
				result = f * g
			case "/":
				result = f / g
			case "%":
				result = math.Mod(f, g)
			default:
				return nil
			}
			if math.IsNaN(result) || math.IsInf(result, 0) {
				return nil
			}
			return roundedLiteral(&ir.Const{T: n.T, Text: strconv.FormatFloat(result, 'g', -1, 64)})
		}
		return c.foldConstant(&ir.Binary{X: a, Y: b, Op: n.Op, T: n.T}, syntax.Pos{})
	}
	return nil
}

func roundedLiteral(n *ir.Const) ir.Expr {
	if !ir.IsFloat(n.T) {
		return n
	}
	bits := 64
	if n.T == ir.F32 {
		bits = 32
	}
	f, err := strconv.ParseFloat(n.Text, bits)
	if err != nil {
		return nil
	}
	return &ir.Const{T: n.T, Text: strconv.FormatFloat(f, 'g', -1, 64)}
}
