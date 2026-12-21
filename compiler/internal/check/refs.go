package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) isRefCall(call *syntax.Call) bool {
	return c.languageName(call.Fun) == "ref"
}

func sharedName(x ir.Expr) string {
	v, p := place(x)
	if v == nil {
		return "x"
	}
	n := v.Name
	if p != "" {
		n += "." + p
	}
	return n
}
func (c *checker) refCall(call *syntax.Call) ir.Expr {
	if len(call.Args) < 1 || len(call.Args) > 2 {
		c.errf(call.Pos, "ref recibe un valor y opciones { autolock: true }")
		return bad
	}
	auto := false
	autoSpecified := false
	if len(call.Args) == 2 {
		g, ok := call.Args[1].(*syntax.GroupLit)
		if !ok {
			c.errf(call.Pos, "ref necesita opciones { autolock: true }")
			return bad
		}
		for _, f := range g.Fields {
			b, ok := f.Value.(*syntax.BoolLit)
			if f.Name != "autolock" || !ok {
				c.errf(f.Pos, "todavía no: esta opción de ref; usa { autolock: true }")
			} else {
				auto = b.Value
				autoSpecified = true
			}
		}
	}
	x := c.expr(call.Args[0], ir.Invalid)
	if ir.ContainsOwned(x.Type(), ir.IsHandleType) {
		c.errf(call.Pos, "ref no acepta %s; usa clone para duplicar una manija o Ref:new para una caja nueva", x.Type())
		return bad
	}
	if a, ok := x.(*ir.SharedAccess); ok && len(a.Fields) == 0 {
		x = a.Key
	}
	// Async already owns a shared receipt. Another handle keeps its identity
	// in both the wait checker and the runtime.
	if _, ok := x.Type().(*ir.Async); ok {
		return &ir.Clone{X: x}
	}
	if r, ok := x.Type().(*ir.Ref); ok {
		if autoSpecified {
			r = ir.RefOf(r.Elem, auto)
		}
		return &ir.RefNew{X: x, T: r}
	}
	if x.Type() == ir.Invalid {
		return bad
	}
	if !threadTransfer(x.Type(), map[ir.Type]bool{}, false) {
		c.errf(call.Pos, "todavía no: ref de este tipo; comparte datos concretos sin préstamos ni funciones")
		return bad
	}
	r := ir.RefOf(x.Type(), auto)
	if v, ok := x.(*ir.VarRef); ok {
		if c.refDeclaration != call {
			c.errf(call.Pos, "todavía no: convertir un dueño dentro de otra expresión; declara primero una llave con compartido := ref(x)")
			return bad
		}
		vi := c.lookup(v.Var.Name)
		if v.Var.Borrowed || v.Var.Param && v.Var.Mode != "*" || c.borrowed(v.Var) {
			c.errf(call.Pos, "ref no puede compartir un préstamo; crea clone antes de compartir")
			return bad
		}
		if vi == nil || vi.v != v.Var || c.scope.vars[v.Var.Name] != vi {
			c.errf(call.Pos, "todavía no: convertir en ref un dueño de otro scope; crea ref antes de entrar al bloque")
			return bad
		}
		c.checkLoans(v.Var, "", "*", call.Pos)
		key := &ir.Var{Name: v.Var.Name, Type: r}
		c.refPrelude = append(c.refPrelude, &ir.Let{Var: key, Value: &ir.RefNew{X: x, T: r, Create: true}})
		next := *vi
		next.v = key
		c.scope.vars[v.Var.Name] = &next
		c.depth[key] = c.depth[v.Var]
		c.varScopes[key] = c.varScopes[v.Var]
		return &ir.RefNew{X: &ir.VarRef{Var: key}, T: r}
	}
	if root(x) != nil {
		c.errf(call.Pos, "todavía no: convertir una pieza en llave; comparte el dueño con ref(x) y usa lock(x.pieza), o copia la pieza con clone")
		return bad
	}
	return &ir.RefNew{X: c.consume(x, transferPurpose{kind: moveRef}, call.Pos), T: r, Create: true}
}
func (c *checker) sharedAccess(x ir.Expr, p syntax.Pos) *ir.SharedAccess {
	r := x.Type().(*ir.Ref)
	return &ir.SharedAccess{Key: x, T: r.Elem, Line: p.Line, Col: p.Col}
}
func sharedAccessOf(x ir.Expr) *ir.SharedAccess {
	switch x := x.(type) {
	case *ir.SharedAccess:
		return x
	case *ir.FieldRef:
		return sharedAccessOf(x.X)
	case *ir.Index:
		return sharedAccessOf(x.X)
	case *ir.Unwrap:
		return sharedAccessOf(x.X)
	}
	return nil
}

func (c *checker) sharedAssign(s *syntax.AssignStmt, a *ir.SharedAccess) ir.Stmt {
	c.fieldReassignment(a, s.Pos)
	op := assignOps[s.Op]
	val := c.expr(s.Value, c.compoundWant(a.Type(), op))
	c.assignable(val, c.compoundWant(a.Type(), op), s.Pos)
	if op != "=" && !ir.IsNumeric(a.Type()) && !(op == "+=" && a.Type() == ir.String) {
		c.errf(s.Pos, "todavía no: este operador sobre una pieza compartida; usa un método exclusivo")
	}
	val = c.compoundValue(a.Type(), op, val, s.Pos)
	if op == "=" {
		val = c.consume(val, transferPurpose{kind: moveSharedPiece}, s.Pos)
	}
	return &ir.SharedAssign{Target: a, Op: op, Value: val}
}

func sharedContent(t ir.Type) ir.Type {
	if r, ok := t.(*ir.Ref); ok {
		return r.Elem
	}
	return t
}

func (c *checker) readShared(x ir.Expr, p syntax.Pos) ir.Expr {
	if _, ok := x.Type().(*ir.Ref); ok {
		return c.sharedAccess(x, p)
	}
	return x
}
