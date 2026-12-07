package check

import (
	"fmt"
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
	"math/big"
	"strings"
)

func (c *checker) cond(e syntax.Expr) ir.Expr {
	x := c.expr(e, ir.Bool)
	if t := x.Type(); t != ir.Bool && t != ir.Invalid {
		c.errf(e.ExprPos(), "la condición debe ser bool, es %s (zerulean no convierte números a bool)", t)
	}
	return x
}

func (c *checker) assignable(x ir.Expr, want ir.Type, p syntax.Pos) {
	got := x.Type()
	if got == ir.Invalid || want == ir.Invalid || got == ir.Never || got == want {
		return
	}
	c.errf(p, "esperaba %s, llegó %s", want, got)
}

var bad = &ir.Const{T: ir.Invalid}

func isUntyped(e syntax.Expr) bool {
	switch e := e.(type) {
	case *syntax.IntLit:
		return e.Suffix == ""
	case *syntax.FloatLit:
		return e.Suffix == ""
	case *syntax.Unary:
		return e.Op == syntax.SUB && isUntyped(e.X)
	case *syntax.Paren:
		return isUntyped(e.X)
	}
	return false
}

// operands revisa dos lados; un literal sin sufijo toma el tipo del otro lado.
func (c *checker) operands(x, y syntax.Expr, want ir.Type) (ir.Expr, ir.Expr) {
	if isUntyped(x) && !isUntyped(y) {
		ye := c.expr(y, want)
		return c.expr(x, ye.Type()), ye
	}
	xe := c.expr(x, want)
	return xe, c.expr(y, xe.Type())
}

var binOps = map[syntax.Kind]string{
	syntax.ADD: "+", syntax.SUB: "-", syntax.MUL: "*", syntax.QUO: "/", syntax.REM: "%",
	syntax.EQL: "==", syntax.NEQ: "!=", syntax.LSS: "<", syntax.LEQ: "<=", syntax.GTR: ">",
	syntax.GEQ: ">=", syntax.LAND: "&&", syntax.LOR: "||",
}

func (c *checker) expr(e syntax.Expr, want ir.Type) ir.Expr {
	switch e := e.(type) {
	case *syntax.Paren:
		return c.expr(e.X, want)
	case *syntax.IntLit:
		return c.intLit(e.Pos, e.Text, e.Suffix, false, want)
	case *syntax.FloatLit:
		return c.floatLit(e.Pos, e.Text, e.Suffix, false, want)
	case *syntax.BoolLit:
		return &ir.Const{T: ir.Bool, Text: fmt.Sprint(e.Value)}
	case *syntax.NilLit:
		c.errf(e.Pos, "todavía no: nil (llega con los opcionales T?)")
		return bad
	case *syntax.StringLit:
		return c.stringLit(e)
	case *syntax.Ident:
		return c.ident(e)
	case *syntax.Binary:
		return c.binary(e, want)
	case *syntax.Unary:
		return c.unary(e, want)
	case *syntax.CloneExpr:
		x := c.expr(e.X, want)
		if x.Type() == ir.Void {
			c.errf(e.Pos, "no hay valor que clonar")
			return bad
		}
		return &ir.Clone{X: x}
	case *syntax.Call:
		return c.call(e)
	case *syntax.Selector:
		if id, ok := e.X.(*syntax.Ident); ok && prelude[id.Name] && c.lookup(id.Name) == nil {
			c.errf(e.Pos, "%s.%s es una instrucción, no un valor", id.Name, e.Name)
		} else {
			c.errf(e.Pos, "todavía no: campos y métodos (.%s)", e.Name)
		}
		return bad
	case *syntax.Ternary:
		cond := c.cond(e.Cond)
		a, b := c.operands(e.A, e.B, want)
		if a.Type() != ir.Invalid && b.Type() != ir.Invalid && a.Type() != b.Type() {
			c.errf(e.Pos, "las dos ramas deben ser del mismo tipo: %s y %s", a.Type(), b.Type())
			return bad
		}
		if a.Type() == ir.Invalid || b.Type() == ir.Invalid {
			return bad
		}
		c.consume(a, "el ternario", e.A.ExprPos())
		c.consume(b, "el ternario", e.B.ExprPos())
		return &ir.Cond{C: cond, A: a, B: b}
	case *syntax.RangeExpr:
		c.errf(e.Pos, "un rango a..b solo va en for … in")
		return bad
	}
	panic(fmt.Sprintf("expr desconocida %T", e))
}

func (c *checker) stringLit(e *syntax.StringLit) ir.Expr {
	interp := false
	for _, p := range e.Parts {
		if p.Expr != nil {
			interp = true
		}
	}
	if !interp {
		var sb strings.Builder
		for _, p := range e.Parts {
			sb.WriteString(p.Lit)
		}
		return &ir.Str{Value: sb.String()}
	}
	out := &ir.Interp{}
	for _, p := range e.Parts {
		if p.Expr == nil {
			out.Parts = append(out.Parts, ir.Part{Lit: p.Lit})
			continue
		}
		x := c.expr(p.Expr, ir.Invalid)
		if t := x.Type(); t != ir.Invalid && !ir.IsPrintable(t) {
			c.errf(p.Expr.ExprPos(), "eso no tiene valor para interpolar")
		}
		out.Parts = append(out.Parts, ir.Part{Expr: x})
	}
	return out
}

func (c *checker) ident(e *syntax.Ident) ir.Expr {
	vi := c.lookup(e.Name)
	if vi == nil {
		switch {
		case c.funcs[e.Name] != nil:
			c.errf(e.Pos, "%s es una función; llámala: %s(…)", e.Name, e.Name)
		case prelude[e.Name]:
			c.errf(e.Pos, "%s se usa así: %s.line(…)", e.Name, e.Name)
		default:
			c.errf(e.Pos, "%s no existe", e.Name)
		}
		return bad
	}
	c.use(vi, e.Pos)
	return &ir.VarRef{Var: vi.v}
}

func (c *checker) binary(e *syntax.Binary, want ir.Type) ir.Expr {
	op := binOps[e.Op]
	switch e.Op {
	case syntax.LAND, syntax.LOR:
		x, y := c.expr(e.X, ir.Bool), c.expr(e.Y, ir.Bool)
		for _, s := range []ir.Expr{x, y} {
			if t := s.Type(); t != ir.Bool && t != ir.Invalid {
				c.errf(e.Pos, "%s necesita bool a los dos lados, hay %s", op, t)
				return bad
			}
		}
		return &ir.Binary{Op: op, X: x, Y: y, T: ir.Bool}
	case syntax.EQL, syntax.NEQ, syntax.LSS, syntax.LEQ, syntax.GTR, syntax.GEQ:
		x, y := c.operands(e.X, e.Y, ir.Invalid)
		t := x.Type()
		if t == ir.Invalid || y.Type() == ir.Invalid {
			return bad
		}
		if t != y.Type() {
			c.errf(e.Pos, "no se comparan %s y %s", t, y.Type())
			return bad
		}
		ordering := e.Op != syntax.EQL && e.Op != syntax.NEQ
		if ordering && !(ir.IsNumeric(t) || t == ir.String) || !ir.IsPrintable(t) {
			c.errf(e.Pos, "%s no aplica a %s", op, t)
			return bad
		}
		return &ir.Binary{Op: op, X: x, Y: y, T: ir.Bool}
	}
	x, y := c.operands(e.X, e.Y, want)
	t := x.Type()
	if t == ir.Invalid || y.Type() == ir.Invalid {
		return bad
	}
	if t != y.Type() {
		c.errf(e.Pos, "no se mezclan %s y %s en %s", t, y.Type(), op)
		return bad
	}
	if !(ir.IsNumeric(t) || (t == ir.String && op == "+")) {
		c.errf(e.Pos, "%s no aplica a %s", op, t)
		return bad
	}
	return &ir.Binary{Op: op, X: x, Y: y, T: t}
}

func (c *checker) unary(e *syntax.Unary, want ir.Type) ir.Expr {
	if e.Op == syntax.NOT {
		x := c.expr(e.X, ir.Bool)
		if t := x.Type(); t != ir.Bool && t != ir.Invalid {
			c.errf(e.Pos, "! necesita bool, hay %s", t)
			return bad
		}
		return &ir.Unary{Op: "!", X: x}
	}
	switch lit := unparen(e.X).(type) {
	case *syntax.IntLit:
		return c.intLit(lit.Pos, lit.Text, lit.Suffix, true, want)
	case *syntax.FloatLit:
		return c.floatLit(lit.Pos, lit.Text, lit.Suffix, true, want)
	}
	x := c.expr(e.X, want)
	if t := x.Type(); t != ir.Invalid && !(ir.IsSigned(t) || ir.IsFloat(t)) {
		c.errf(e.Pos, "- necesita un número con signo, hay %s", t)
		return bad
	}
	return &ir.Unary{Op: "-", X: x}
}

func unparen(e syntax.Expr) syntax.Expr {
	for {
		p, ok := e.(*syntax.Paren)
		if !ok {
			return e
		}
		e = p.X
	}
}

func (c *checker) intLit(p syntax.Pos, text, suffix string, neg bool, want ir.Type) ir.Expr {
	t := ir.I32
	fromInt := false
	switch {
	case suffix != "":
		t, _ = ir.Lookup(suffix)
		fromInt = ir.IsFloat(t)
	case ir.IsInt(want):
		t = want
	case ir.IsFloat(want):
		t, fromInt = want, true
	}
	sign := ""
	if neg {
		sign = "-"
	}
	if ir.IsInt(t) {
		v, ok := new(big.Int).SetString(strings.ReplaceAll(text, "_", ""), 10)
		if !ok {
			c.errf(p, "entero inválido %s", text)
			return bad
		}
		if neg {
			v.Neg(v)
		}
		bits := map[ir.Type]uint{ir.I8: 8, ir.I16: 16, ir.I32: 32, ir.I64: 64, ir.U8: 8, ir.U16: 16, ir.U32: 32, ir.U64: 64}[t]
		lo, hi := new(big.Int), new(big.Int).Lsh(big.NewInt(1), bits)
		if ir.IsSigned(t) {
			hi.Rsh(hi, 1)
			lo.Neg(hi)
		}
		hi.Sub(hi, big.NewInt(1))
		if v.Cmp(lo) < 0 || v.Cmp(hi) > 0 {
			c.errf(p, "%s%s no cabe en %s (va de %s a %s)", sign, text, t, lo, hi)
			return bad
		}
	}
	return &ir.Const{T: t, Text: sign + text, FromInt: fromInt}
}

func (c *checker) floatLit(p syntax.Pos, text, suffix string, neg bool, want ir.Type) ir.Expr {
	t := ir.F64
	switch {
	case suffix != "":
		t, _ = ir.Lookup(suffix)
		if !ir.IsFloat(t) {
			c.errf(p, "%s%s: un decimal no puede ser %s", text, suffix, t)
			return bad
		}
	case ir.IsFloat(want):
		t = want
	}
	if neg {
		text = "-" + text
	}
	return &ir.Const{T: t, Text: text}
}

func (c *checker) call(e *syntax.Call) ir.Expr {
	switch f := e.Fun.(type) {
	case *syntax.Ident:
		fn := c.funcs[f.Name]
		if fn == nil {
			if c.lookup(f.Name) != nil {
				c.errf(f.Pos, "%s no es una función", f.Name)
			} else {
				c.errf(f.Pos, "la función %s no existe", f.Name)
			}
			for _, a := range e.Args {
				c.expr(a, ir.Invalid)
			}
			return bad
		}
		if f.Name == "main" {
			c.errf(f.Pos, "main() no se llama: el programa arranca ahí")
		}
		if len(e.Args) != len(fn.Params) {
			c.errf(e.Pos, "%s() pide %d argumento(s), recibió %d", f.Name, len(fn.Params), len(e.Args))
			return bad
		}
		out := &ir.Call{Func: fn}
		for i, a := range e.Args {
			x := c.expr(a, fn.Params[i].Type)
			c.assignable(x, fn.Params[i].Type, a.ExprPos())
			out.Args = append(out.Args, x)
		}
		return out
	case *syntax.Selector:
		c.expr(f, ir.Invalid) // reporta el error que toque
		return bad
	}
	c.errf(e.Pos, "eso no se puede llamar")
	return bad
}
