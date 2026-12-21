package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

type portScope struct {
	*ir.LockTarget
	scope     *scope
	loanStart int
}

// Un cuerpo capturante hereda los nombres para comprobar los préstamos,
// pero sus propias salidas no pertenecen al lock que lo creó.
func (c *checker) inLock() bool {
	n := len(c.ports)
	return len(c.locks) != 0 || n != 0 && (c.arrow == nil || !c.arrow.outer[c.ports[n-1].Value])
}

// El rescue pegado al lock ya no tiene ni el permiso ni el nombre
// desarmado. Los rescates interiores conservan ambos.
func (c *checker) enterLockRescue() func() {
	n := len(c.ports)
	if n == 0 || c.ports[n-1].scope != c.scope || !c.inLock() {
		return func() {}
	}
	port := c.ports[n-1]
	ports, loans, bindings := c.ports, c.loans, c.scope.vars
	c.ports = ports[: n-1 : n-1]
	c.loans = loans[:port.loanStart:port.loanStart]
	c.scope.vars = nil
	return func() { c.ports, c.loans, port.scope.vars = ports, loans, bindings }
}

func (c *checker) hasLock(a *ir.SharedAccess) bool {
	for _, l := range c.locks {
		if ir.SharedRelation(l, a).Covers() {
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
		}
	}
	for _, field := range c.optionFields(options) {
		switch field.Name {
		case "entry", "token":
			c.errf(field.Pos, "todavía no: la opción %s de lock", field.Name)
			invalidHeader = true
		default:
			c.errf(field.Pos, "opción desconocida %s; quita la opción", field.Name)
			invalidHeader = true
		}
	}
	if invalidHeader {
		return bad
	}

	var accesses []*ir.SharedAccess
	var port *ir.LockTarget
	var destructure *syntax.LockDestructure
	for _, target := range targets {
		// La cabecera toma la identidad del lugar sin leer su valor.
		if addr, ok := unparen(target).(*syntax.AddressExpr); ok {
			if id, ok := unparen(addr.X).(*syntax.Ident); ok {
				if vi := c.lookup(id.Name); vi != nil && vi.v.Global != nil {
					accesses = append(accesses, &ir.SharedAccess{Key: &ir.VarRef{Var: vi.v}, T: vi.v.Type, Line: id.Pos.Line, Col: id.Pos.Col})
					continue
				}
			}
			c.errf(addr.Pos, "todavía no: lock de esta dirección; usa @nombre de una variable del módulo")
			continue
		}
		if id, ok := unparen(target).(*syntax.Ident); ok {
			if vi := c.lookup(id.Name); vi != nil && vi.v.Global != nil {
				c.errf(id.Pos, "todavía no: lock de un valor suelto; usa lock @%s", id.Name)
				continue
			}
		}
		if d, ok := unparen(target).(*syntax.LockDestructure); ok {
			destructure, target = d, d.X
		}
		x := c.expr(target, ir.Invalid)
		if ir.HandleName(x.Type()) == "RefLock" {
			if len(targets) != 1 {
				c.errf(s.Pos, "todavía no: lock con varios destinos de portillas")
				return bad
			}
			if options != nil {
				c.errf(options.ExprPos(), "todavía no: opciones de lock sobre una portilla")
				return bad
			}
			port = &ir.LockTarget{Port: x, Write: x.Type().(*ir.Struct).Args[0].Kind() == ir.KExclusive}
			if field, ok := x.(*ir.FieldRef); ok && ir.HandleName(field.X.Type()) == "IRef" {
				port.Frozen = true
				c.warnf(s.Pos, "lock sobre IRef.read es innecesario; lee directamente con .v")
			}
			continue
		}
		if destructure != nil {
			c.errf(destructure.Pos, "solo se desarma una portilla de lock; usa read o write")
			return bad
		}
		if ir.IsHandleType(x.Type()) {
			c.errf(target.ExprPos(), "lock necesita una portilla, no una manija %s; usa .read o .write según el permiso", x.Type())
			continue
		}
		a := sharedAccessOf(x)
		if _, ok := x.Type().(*ir.Ref); ok {
			a = c.sharedAccess(x, target.ExprPos())
		}
		if a == nil {
			if x.Type().Kind() == ir.KTuple {
				c.errf(target.ExprPos(), "lock necesita una tupla literal; escribe las piezas dentro de lock")
			} else {
				c.errf(target.ExprPos(), "todavía no: lock de un valor suelto; usa una llave ref o @nombre de una variable del módulo")
			}
			continue
		}
		c.capturePlace(a, "")
		accesses = append(accesses, a)
	}
	if port == nil && len(accesses) != len(targets) {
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
	if port != nil {
		c.push()
		defer c.pop()
		name, pos := c.freshName("locked"), s.Pos
		if destructure != nil {
			if len(destructure.Fields) != 1 || destructure.Fields[0].Field.Text != "v" {
				c.errf(destructure.Pos, "la portilla de lock solo se desarma con :{v} o :{v: nombre}")
				return bad
			}
			if binding := destructure.Fields[0].Name; binding.Text != "_" {
				name, pos = binding.Text, binding.Pos
			}
		}
		elem := ir.ProjectedType(port.Port.Type().(*ir.Struct).Args[0])
		port.Value = c.declare(name, pos, elem, !port.Write)
		port.Value.LockValue = true
		if port.Write {
			port.Value.Mode = "&"
		}
		previous := c.ports
		c.ports = append(c.ports, portScope{port, c.scope, len(c.loans)})
		defer func() { c.ports = previous }()
		defer c.hold(port.Port)()
	}
	out := &ir.Lock{Target: port, Accesses: accesses, Line: s.Pos.Line, Col: s.Pos.Col, T: ir.Void, Value: value}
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

func (c *checker) checkSharedWaits(blockingWaits func(any) bool) {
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
		canonicalAccess := func(a *ir.SharedAccess) *ir.SharedAccess {
			copy := *a
			copy.Key = canonical(a.Key)
			return &copy
		}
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
				return canonicalAccess(x)
			}
			return key
		}
		ir.Walk(fn.Body, func(node any) bool {
			if l, ok := node.(*ir.Lock); ok {
				pos := syntax.Pos{Line: l.Line, Col: l.Col}
				var seen []*ir.SharedAccess
				for _, a := range l.Accesses {
					access := canonicalAccess(a)
					for _, b := range seen {
						if ir.SharedRelation(access, b) == ir.SharedEqual {
							c.errf(pos, "lock repite una pieza; escribe cada pieza una vez")
							break
						}
					}
					seen = append(seen, access)
				}
				var protected any = l.Body
				if l.Target != nil {
					protected = l.Body.Stmts
				}
				if blockingWaits(protected) {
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
				atomic, _ := node.(*ir.AtomicCall)
				if !ir.Waits(node) && (atomic == nil || !atomic.Blocking) {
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
