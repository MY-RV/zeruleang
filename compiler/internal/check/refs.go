package check

import (
	"slices"
	"strings"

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
	case *ir.Unwrap:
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
	target, options := s.X, s.Options
	if tuple, ok := unparen(target).(*syntax.TupleExpr); ok && options == nil && len(tuple.Elems) == 2 {
		// Un espacio declarado también servía como opciones en lock(x, opciones).
		if _, bound := c.groupBinding(tuple.Elems[1]); bound {
			target, options = tuple.Elems[0], tuple.Elems[1]
		}
	}
	targets := []syntax.Expr{target}
	if tuple, ok := unparen(target).(*syntax.TupleExpr); ok {
		targets = tuple.Elems
	}
	invalidHeader := false
	if s.As != nil {
		c.errf(s.As.Pos, "todavía no: extraer el token o la llave con as {…} en lock")
		invalidHeader = true
	}
	for i, target := range targets {
		switch x := unparen(target).(type) {
		case *syntax.GroupLit, *syntax.BraceValue:
			if i == len(targets)-1 && len(targets) > 2 {
				c.errf(x.ExprPos(), "con varios destinos, van en su propia tupla: lock((a, b), opciones)")
			} else {
				c.errf(x.ExprPos(), "las opciones de lock van al final, en (destinos, opciones)")
			}
			invalidHeader = true
		case *syntax.LockDestructure:
			c.expr(x, ir.Invalid)
			invalidHeader = true
		}
	}
	for _, field := range c.optionFields(options) {
		switch field.Name {
		case "entry", "token":
			c.errf(field.Pos, "todavía no: la opción %s de lock", field.Name)
			invalidHeader = true
		default:
			c.errf(field.Pos, "opción desconocida %s; quita la opción", field.Name)
		}
	}
	if invalidHeader {
		return bad
	}

	var accesses []*ir.SharedAccess
	for _, target := range targets {
		x := c.expr(target, ir.Invalid)
		a := sharedAccessOf(x)
		if _, ok := x.Type().(*ir.Ref); ok {
			a = c.sharedAccess(x, target.ExprPos())
		}
		if a == nil {
			if x.Type().Kind() == ir.KTuple {
				c.errf(target.ExprPos(), "lock necesita una tupla literal; escribe las piezas dentro de lock")
			} else {
				c.errf(target.ExprPos(), "lock necesita una llave ref o una pieza compartida; usa ref(x)")
			}
			continue
		}
		c.capturePlace(a, "")
		accesses = append(accesses, a)
	}
	if len(accesses) != len(targets) {
		return bad
	}
	if result, ok := want.(*ir.Result); ok {
		want = result.Elem
	} else if pairType(want) {
		want = want.(*ir.Tuple).Elems[0].(*ir.Optional).Elem
	}
	if s.Type != nil {
		want = c.resolveType(s.Type)
	}

	old := c.locks
	c.locks = append(append([]*ir.SharedAccess{}, old...), accesses...)
	defer func() { c.locks = old }()
	failed := c.st.copy()
	out := &ir.Lock{Accesses: accesses, Line: s.Pos.Line, Col: s.Pos.Col, T: ir.Void, Value: value}
	if value {
		b := *s.Body
		b.Label = s.Label
		result := c.blockValue(&syntax.BlockExpr{Pos: s.Pos, Body: &b}, want, false).(*ir.BlockExpr)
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
	// A failed acquisition leaves all of the body's effects unapplied.
	c.st = merge(failed, c.st)
	return out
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
		val = c.consume(val, "la pieza compartida", s.Pos)
	}
	return &ir.SharedAssign{Target: a, Op: op, Value: val}
}
func (c *checker) checkSharedWaits(waits func(any) bool) {
	for _, fn := range append(append([]*ir.Func{}, c.module.Funcs...), c.module.Defaults...) {
		aliases := map[*ir.Var]*ir.Var{}
		ir.Walk(fn.Body, func(node any) bool {
			if let, ok := node.(*ir.Let); ok {
				if alias, ok := let.Value.(*ir.RefNew); ok && !alias.Create {
					if key, ok := alias.X.(*ir.VarRef); ok {
						aliases[let.Var] = key.Var
					}
				}
			}
			return true
		})
		var canonical func(ir.Expr) ir.Expr
		canonical = func(key ir.Expr) ir.Expr {
			switch x := key.(type) {
			case *ir.VarRef:
				source := x.Var
				for aliases[source] != nil {
					source = aliases[source]
				}
				return &ir.VarRef{Var: source}
			case *ir.RefNew:
				if !x.Create {
					return canonical(x.X)
				}
			case *ir.SharedAccess:
				copy := *x
				copy.Key = canonical(x.Key)
				return &copy
			}
			return key
		}
		ir.Walk(fn.Body, func(node any) bool {
			if l, ok := node.(*ir.Lock); ok {
				pos := syntax.Pos{Line: l.Line, Col: l.Col}
				for i, a := range l.Accesses {
					key := canonical(a.Key)
					for _, b := range l.Accesses[:i] {
						if ir.SameSharedKey(key, canonical(b.Key)) && slices.Equal(a.Fields, b.Fields) {
							c.errf(pos, "lock repite una pieza; escribe cada pieza una vez")
							break
						}
					}
				}
				if waits(l.Body) {
					c.errf(pos, "dentro de lock nada puede esperar; espera antes de tomar el candado")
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
