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

func (c *checker) inLock() bool { return c.activeLock != nil || c.st.hasManual() }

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
		seen := map[string]bool{}
		for _, name := range s.As.Names {
			switch {
			case name.Text != "token" && name.Text != "key" && name.Text != "release":
				c.errf(name.Pos, "campo desconocido %s en as de lock", name.Text)
			case seen[name.Text]:
				c.errf(name.Pos, "campo %s repetido", name.Text)
			default:
				seen[name.Text] = true
				continue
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
	pieces, bindings := c.lockTargets(targets)
	if pieces == nil {
		return bad
	}
	out.Targets = pieces
	opts, condition, valid := c.lockOptions(options)
	if !valid {
		return bad
	}
	out.Options, frame.targets = opts, ir.Destinations(out.Targets)
	if opts.Token != nil {
		frame.tokens = c.tokenOrigins(opts.Token)
		c.checkToken(opts.Token, frame.tokens, frame.targets, options.ExprPos())
	}
	if result, ok := want.(*ir.Result); ok {
		want = result.Elem
	} else if pairType(want) {
		want = want.(*ir.Tuple).Elems[0].(*ir.Optional).Elem
	} else if want == c.errorType {
		want = ir.Invalid // err = lock …: el error es de la toma, no del cuerpo
	}
	if s.Type != nil {
		want = c.resolveType(s.Type)
	}

	failed := c.st.copy()
	c.push()
	defer c.pop()
	frame.scope, c.activeLock = c.scope, frame
	if name := s.Active; name != nil {
		out.Active = c.declare(name.Text, name.Pos, ir.ActiveLock, true)
		frame.tokens = append(frame.tokens, loan{v: out.Active})
		c.st.tokenLoans[out.Active] = frame.tokens
		c.st.viewLoans[out.Active] = append([]loan(nil), c.loans[frame.loans:]...)
	}
	if s.As != nil {
		for _, name := range s.As.Names {
			if name.Text == "release" {
				out.Active = c.declare("release", name.Pos, ir.ActiveLock, true)
			} else if name.Text == "key" {
				out.Key = c.declare("key", name.Pos, ir.LockKey, true)
				c.st.viewLoans[out.Key] = append([]loan(nil), c.loans[frame.loans:]...)
			} else {
				out.Token = c.declare("token", name.Pos, ir.LockToken, true)
				frame.tokens = append(frame.tokens, loan{v: out.Token})
				c.st.tokenLoans[out.Token] = frame.tokens
			}
		}
	}
	for i, t := range out.Targets {
		if t.Port != nil && !c.lockBinding(t, bindings[i], s.Pos) {
			return bad
		}
	}
	for _, port := range frame.targets {
		if port.Global != nil {
			c.locks = append(c.locks, port.Global)
		}
		if port.Port != nil {
			if port.Value.KeyValue {
				c.st.invalidate(port.Value)
			}
			c.ports = append(c.ports, port)
		}
	}
	if condition != nil {
		// La condición lee con el permiso tomado, pero nunca escribe.
		c.setWritable(frame.targets, "")
		opts.Until.Condition = c.lockCondition(condition, frame)
		c.setWritable(frame.targets, "&")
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

func (c *checker) setWritable(targets []*ir.LockTarget, mode string) {
	for _, t := range targets {
		if t.Write && t.Value != nil {
			t.Value.Mode = mode
		}
	}
}

func (c *checker) checkLockWaits(blockingWaits func(any) bool) {
	for _, fn := range append(append([]*ir.Func{}, c.module.Funcs...), c.module.Defaults...) {
		ir.Walk(fn.Body, func(node any) bool {
			if b, ok := node.(*ir.Block); ok {
				for _, s := range b.Stmts {
					if r := b.Manual[s]; r != nil {
						var check any = s
						switch v := s.(type) {
						case *ir.If:
							check = v.Cond
						case *ir.Block:
							continue
						}
						if blockingWaits(check) {
							c.errf(syntax.Pos{Line: r.Line, Col: r.Col}, "con un permiso manual nada puede esperar; llama a release primero")
						}
					}
				}
			}
			if m, ok := node.(*ir.ManualLock); ok && m.Options.Until != nil {
				c.checkLockCondition(m.Options.Until, blockingWaits)
			}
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

func (c *checker) lockBuiltin(e *syntax.Call, f *syntax.Selector, recv ir.Expr, explicit []*syntax.TypeExpr) ir.Expr {
	if f.Name == "[lock]" {
		c.errf(f.Pos, "[lock] entrega el permiso al bloque; usa lock o llaves.lock()")
		return bad
	}
	if f.Name == "lock" && recv.Type() == ir.LockType {
		return c.manualLock(e, recv)
	}
	if f.Name == "release" && (recv.Type() == ir.ActiveLock || recv.Type() == ir.OptionalOf(ir.ActiveLock)) {
		return c.releaseActive(e, recv)
	}
	if ir.IsKeyType(recv.Type()) && (f.Name == "anyPoisoned" || f.Name == "clearPoison") {
		if len(e.Args) != 0 || len(explicit) != 0 {
			c.errf(f.Pos, "%s() no recibe argumentos ni tipos", f.Name)
			return bad
		}
		return &ir.Poison{X: recv, Clear: f.Name == "clearPoison"}
	}
	return nil
}
