package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
	"strings"
)

func isRefCall(call *syntax.Call) bool {
	if id, ok := call.Fun.(*syntax.Ident); ok {
		return id.Name == "ref"
	}
	if s, ok := call.Fun.(*syntax.Selector); ok {
		if id, ok := s.X.(*syntax.Ident); ok {
			return id.Name == "zr" && s.Name == "ref"
		}
	}
	return false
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
	if a, ok := x.(*ir.SharedAccess); ok && len(a.Fields) == 0 {
		x = a.Key
	}
	if r, ok := x.Type().(*ir.Ref); ok {
		if autoSpecified {
			r = ir.RefOf(r.Elem, auto)
		}
		return &ir.RefNew{X: x, T: r}
	}
	if t, ok := x.Type().(*ir.Sync); ok && (t.Flavor == "Queue" || t.Flavor == "Topic" || t.Flavor == "CancelToken") {
		return &ir.Clone{X: x}
	}
	if x.Type() == ir.Invalid {
		return bad
	}
	if !threadTransfer(x.Type(), map[ir.Type]bool{}) {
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
		if vi == nil || c.scope.vars[v.Var.Name] != vi {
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
	return &ir.RefNew{X: c.consume(x, "ref", call.Pos), T: r, Create: true}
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
	}
	return nil
}
func (c *checker) hasLock(a *ir.SharedAccess) bool {
	_, p := place(a)
	for _, l := range c.locks {
		_, lp := place(l)
		if ir.SameSharedKey(a.Key, l.Key) && (lp == "" || lp == p || strings.HasPrefix(p, lp+".")) {
			return true
		}
	}
	return false
}
func (c *checker) lockExpr(s *syntax.LockExpr, want ir.Type, value bool) ir.Expr {
	x := c.expr(s.X, ir.Invalid)
	var a *ir.SharedAccess
	if _, ok := x.Type().(*ir.Ref); ok {
		a = c.sharedAccess(x, s.Pos)
	} else {
		a = sharedAccessOf(x)
	}
	if a == nil {
		c.errf(s.Pos, "lock necesita una llave ref o una pieza compartida; usa ref(x)")
		return bad
	}
	c.capturePlace(a, "")
	if s.Type != nil {
		want = c.resolveType(s.Type)
		value = true
	}

	old := c.locks
	c.locks = append(append([]*ir.SharedAccess{}, old...), a)
	defer func() { c.locks = old }()
	out := &ir.Lock{Access: a, T: ir.Void, Value: value}
	if value {
		b := *s.Body
		b.Label = s.Label
		result := c.blockExpr(&syntax.BlockExpr{Pos: s.Pos, Body: &b}, want).(*ir.BlockExpr)
		out.Body, out.Label, out.T = result.Body, result.Label, result.T
	} else {
		if s.Label != "" {
			ctx := c.returnContext(s.Label, ir.Invalid, false, false, s.Pos)
			out.Body = c.block(s.Body)
			c.finishValue(ctx, out.Body, ir.Invalid, s.Pos, "el lock puede terminar sin valor", true)
			c.closeReturn(ctx)
			out.Label, out.T = ctx.label, ctx.want
			out.Value = ctx.want != ir.Void
		} else {
			out.Body = c.block(s.Body)
		}
	}
	return out
}
func (c *checker) sharedAssign(s *syntax.AssignStmt, a *ir.SharedAccess) ir.Stmt {
	c.mutable(a, s.Pos)
	op := assignOps[s.Op]
	val := c.expr(s.Value, c.compoundWant(a.Type(), op))
	c.assignable(val, c.compoundWant(a.Type(), op), s.Pos)
	if op != "=" && !ir.IsNumeric(a.Type()) && !(op == "+=" && a.Type() == ir.String) {
		c.errf(s.Pos, "todavía no: este operador sobre una pieza compartida; usa un método exclusivo")
	}
	val = c.compoundValue(a.Type(), op, val, s.Pos)
	if op == "=" {
		val = c.consume(val, "la pieza compartida", s.Pos)
	}
	return &ir.SharedAssign{Target: a, Op: op, Value: val}
}
func (c *checker) checkSharedWaits() {
	for _, fn := range append(append([]*ir.Func{}, c.module.Funcs...), c.module.Defaults...) {
		ir.Walk(fn.Body, func(node any) bool {
			if l, ok := node.(*ir.Lock); ok {
				if ir.Waits(l.Body) {
					c.errf(syntax.Pos{Line: l.Access.Line, Col: l.Access.Col}, "dentro de lock nada puede esperar; espera antes de tomar el candado")
					return false
				}
			}
			switch node.(type) {
			case *ir.BlockExpr, *ir.Checked:
				return true
			case ir.Expr, *ir.SharedAssign, *ir.FieldAssign, *ir.IndexAssign, *ir.Print:
				if _, ok := node.(*ir.Task); ok {
					return true
				}
				if _, ok := node.(*ir.TaskCall); ok {
					return true
				}
				if !ir.Waits(node) {
					return true
				}
				var access *ir.SharedAccess
				ir.Walk(node, func(n any) bool {
					switch n.(type) {
					case *ir.Task, *ir.Arrow, *ir.Lock:
						return false
					}
					if a, ok := n.(*ir.SharedAccess); ok {
						access = a
					}
					return true
				})
				if access != nil {
					c.errf(syntax.Pos{Line: access.Line, Col: access.Col}, "un acceso compartido no puede esperar con el candado activo; espera primero y guarda el resultado")
					return false
				}
			}
			return true
		})
	}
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
