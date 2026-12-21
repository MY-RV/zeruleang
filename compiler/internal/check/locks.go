package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

// Un único marco por cabecera. El rescue pegado ya no ve ninguno de sus
// permisos, pero conserva los de los bloques exteriores.
type lockScope struct {
	scope                 *scope
	parent                *lockScope
	loans, ports, globals int
	targets               []*ir.LockTarget
	tokens                []loan
}

func (c *checker) inLock() bool { return c.activeLock != nil }

func (c *checker) enterLockRescue() func() {
	frame := c.activeLock
	if frame == nil || frame.scope != c.scope {
		return func() {}
	}
	ports, loans, globals, bindings := c.ports, c.loans, c.locks, c.scope.vars
	c.ports = ports[:frame.ports:frame.ports]
	c.loans = loans[:frame.loans:frame.loans]
	c.locks = globals[:frame.globals:frame.globals]
	c.activeLock, c.scope.vars = frame.parent, nil
	return func() {
		c.activeLock, c.ports, c.loans, c.locks, frame.scope.vars = frame, ports, loans, globals, bindings
	}
}

func (c *checker) lockExpr(s *syntax.LockExpr, want ir.Type, value bool) ir.Expr {
	target, options := s.X, s.Options
	if tuple, ok := unparen(target).(*syntax.TupleExpr); ok && options == nil && len(tuple.Elems) == 2 {
		// El parser solo separa el espacio literal.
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
		seenToken := false
		for _, name := range s.As.Names {
			switch name.Text {
			case "token":
				if !seenToken {
					seenToken = true
					continue
				}
				c.errf(name.Pos, "campo token repetido")
			case "key":
				c.errf(name.Pos, "todavía no: extraer la llave con as {key} en lock")
			default:
				c.errf(name.Pos, "campo desconocido %s en as de lock", name.Text)
			}
			invalidHeader = true
		}
	}
	for i, target := range targets {
		x := unparen(target)
		_, group := x.(*syntax.GroupLit)
		_, brace := x.(*syntax.BraceValue)
		_, bound := c.groupBinding(x)
		if group || brace || bound {
			if i == len(targets)-1 && len(targets) > 2 {
				c.errf(x.ExprPos(), "con varios destinos, van en su propia tupla: lock((a, b), opciones)")
			} else {
				c.errf(x.ExprPos(), "las opciones de lock van al final, en (destinos, opciones)")
			}
			invalidHeader = true
		}
	}
	if invalidHeader {
		return bad
	}

	// Los destinos se evalúan de izquierda a derecha. El siguiente ya no
	// puede mover al anterior, pero aún no tiene permiso para usar su .v.
	frame := &lockScope{parent: c.activeLock, loans: len(c.loans), ports: len(c.ports), globals: len(c.locks)}
	defer func() {
		c.loans, c.ports, c.locks = c.loans[:frame.loans], c.ports[:frame.ports], c.locks[:frame.globals]
		c.activeLock = frame.parent
	}()
	out := &ir.Lock{Line: s.Pos.Line, Col: s.Pos.Col, T: ir.Void, Value: value}
	bindings := make([]*syntax.LockDestructure, len(targets))
	for i, target := range targets {
		if d, ok := unparen(target).(*syntax.LockDestructure); ok {
			bindings[i], target = d, d.X
		}
		t := c.lockTarget(target)
		if t == nil {
			return bad
		}
		if d := bindings[i]; d != nil && t.Port == nil {
			c.errf(d.Pos, "solo se desarma una portilla de lock; usa read o write")
			return bad
		}
		for _, other := range out.Targets {
			if (t.Write || other.Write) && t.SameDestination(other) {
				c.errf(target.ExprPos(), "lock repite una pieza; solo se puede repetir para leer")
				return bad
			}
		}
		out.Targets = append(out.Targets, t)
	}
	opts, condition, valid := c.lockOptions(options)
	if !valid {
		return bad
	}
	out.Options, frame.targets = opts, out.Targets
	if opts.Token != nil {
		frame.tokens = c.tokenOrigins(opts.Token)
		c.checkToken(opts.Token, frame.tokens, out.Targets, options.ExprPos())
	}
	if result, ok := want.(*ir.Result); ok {
		want = result.Elem
	} else if pairType(want) {
		want = want.(*ir.Tuple).Elems[0].(*ir.Optional).Elem
	}
	if s.Type != nil {
		want = c.resolveType(s.Type)
	}

	failed := c.st.copy()
	c.push()
	defer c.pop()
	frame.scope, c.activeLock = c.scope, frame
	if s.As != nil {
		out.Token = c.declare("token", s.As.Names[0].Pos, ir.LockToken, true)
		frame.tokens = append(frame.tokens, loan{v: out.Token})
		c.st.tokenLoans[out.Token] = frame.tokens
	}
	for i, port := range out.Targets {
		if port.Global != nil {
			c.locks = append(c.locks, port.Global)
		}
		if port.Port == nil {
			continue
		}
		name, pos := c.freshName("locked"), s.Pos
		if destructure := bindings[i]; destructure != nil {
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
		c.ports = append(c.ports, port)
	}
	if condition != nil {
		opts.Until.Condition = c.lockCondition(condition, frame)
	}
	for _, port := range out.Targets {
		if port.Write && port.Value != nil {
			port.Value.Mode = "&"
		}
	}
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

func (c *checker) checkLockWaits(blockingWaits func(any) bool) {
	for _, fn := range append(append([]*ir.Func{}, c.module.Funcs...), c.module.Defaults...) {
		ir.Walk(fn.Body, func(node any) bool {
			if l, ok := node.(*ir.Lock); ok {
				pos := syntax.Pos{Line: l.Line, Col: l.Col}
				if u := l.Options.Until; u != nil {
					c.checkLockCondition(u, blockingWaits)
				}
				if blockingWaits(l.Body.Stmts) {
					c.errf(pos, "dentro de lock nada puede esperar; espera antes de tomar el candado")
					return false
				}
			}
			return true
		})
	}
}
