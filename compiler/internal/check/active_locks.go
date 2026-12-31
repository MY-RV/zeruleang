package check

import (
	"slices"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

// Una unión de caminos puede conservar la obligación de soltar sin
// conservar el derecho a usar el dato. Volver a probar err no deshace release.
type activeStatus uint8

const (
	missed activeStatus = 1 << iota
	held
	released
)

// Las copias del flujo comparten solo el aviso del punto de adquisición.
type activeOrigin struct {
	pos    syntax.Pos
	warned bool
}

type activeState struct {
	status          activeStatus
	err             *ir.Var
	scope           *scope
	block, deferred string
	origin          *activeOrigin
	targets         []*ir.LockTarget
	loans           []loan
	parents         []loan
	loops           int
}

func containsActive(t ir.Type) bool {
	return ir.ContainsOwned(t, func(t ir.Type) bool { return t == ir.ActiveLock || t == ir.LockOptionsType })
}

func (s *flowState) hasManual() bool {
	if s != nil {
		for _, a := range s.manual {
			if a.status&held != 0 {
				return true
			}
		}
	}
	return false
}

func (s *flowState) mergeActive(other *flowState) {
	for v, a := range other.manual {
		if old, ok := s.manual[v]; ok {
			a.status |= old.status
			if a.err != old.err {
				a.err = nil
			}
			if a.deferred != old.deferred {
				a.deferred = ""
			}
		} else if !s.dead {
			a.status |= missed
		}
		s.manual[v] = a
	}
	for v, a := range s.manual {
		if _, ok := other.manual[v]; !ok {
			a.status |= missed
			s.manual[v] = a
		}
	}
}

func (c *checker) activePresence(v *ir.Var, present bool) {
	for owner, a := range c.st.manual {
		if v != owner && a.err != v {
			continue
		}
		if present == (v == owner) {
			a.status &^= missed
		} else {
			a.status &= missed
		}
		c.st.manual[owner] = a
	}
}
func (c *checker) activePorts() []*ir.LockTarget {
	var ports []*ir.LockTarget
	for _, a := range c.st.manual {
		if a.status == held {
			for _, t := range a.targets {
				if t.Port != nil {
					ports = append(ports, t)
				}
			}
		}
	}
	return append(ports, c.ports...)
}

func (c *checker) manualLock(call *syntax.Call, keys ir.Expr) ir.Expr {
	m := &ir.ManualLock{Keys: keys}
	if len(call.Args) > 1 {
		c.errf(call.Pos, "lock() takes only options")
		return bad
	}
	if len(call.Args) == 1 {
		arg := call.Args[0]
		if c.typeHint(arg) == ir.LockOptionsType {
			m.Options.Forward = c.expr(arg, ir.LockOptionsType)
		} else {
			opts, condition, valid := c.lockOptions(arg)
			if !valid {
				return bad
			}
			m.Options = opts
			if condition != nil {
				frame := &lockScope{scope: c.scope, parent: c.activeLock, ports: len(c.ports), globals: len(c.locks), targets: manualTargets(keys)}
				for _, t := range frame.targets {
					if t.Port != nil {
						c.ports = append(c.ports, t)
					}
					if t.Global != nil {
						c.locks = append(c.locks, t.Global)
					}
				}
				c.setWritable(frame.targets, "")
				opts.Until.Condition = c.lockCondition(condition, frame)
				c.setWritable(frame.targets, "&")
				c.ports, c.locks = c.ports[:frame.ports], c.locks[:frame.globals]
			}
			if opts.Token != nil {
				c.checkToken(opts.Token, c.tokenOrigins(opts.Token), manualTargets(keys), call.Pos)
			}
		}
	}
	return m
}
func manualTargets(keys ir.Expr) []*ir.LockTarget {
	return ir.Destinations((&ir.LockTarget{Keys: keys}).Members())
}

func (c *checker) bindActive(m *ir.ManualLock, v, err *ir.Var, s *syntax.MultiStmt) {
	if !s.Define {
		c.errf(s.Pos, "declare the permit with active, err := keys.lock()")
		return
	}
	n := len(c.loans)
	targets := manualTargets(m.Keys)
	c.borrowKeyTargets(targets)
	a := activeState{
		origin: &activeOrigin{pos: s.Pos}, status: held | missed, scope: c.scope,
		block: c.blockScopes[len(c.blockScopes)-1], err: err, targets: targets,
		loans: slices.Clone(c.loans[n:]), parents: c.tokenOrigins(m.Options.Token), loops: len(c.loops),
	}
	c.loans = c.loans[:n]
	if v.Name == "_" {
		// Se perdió el guardián. Comprobar el error ya no permite
		// reconstruir el préstamo al dato.
		a.status |= released
	} else {
		c.st.tokenLoans[v] = append(slices.Clone(a.parents), loan{v: v})
		v.Reassigned = true
	}
	c.st.manual[v] = a
	for _, t := range targets {
		if t.Value != nil {
			c.st.invalidate(t.Value)
		}
	}
}
func (c *checker) liveToken(origins []loan, p syntax.Pos) {
	for _, l := range origins {
		if a, ok := c.st.manual[l.v]; ok && a.status != held {
			c.errf(p, "token is no longer valid after release")
			return
		}
	}
}
func (c *checker) activeField(x ir.Expr, name string, p syntax.Pos, read bool) ir.Expr {
	v := root(x)
	if v == nil || x.Type() != ir.ActiveLock {
		c.errf(p, "check that lock() succeeded before using ActiveLock")
		return bad
	}
	if !read {
		c.errf(p, "ActiveLock fields are fixed")
		return bad
	}
	if name != "token" && name != "key" {
		c.errf(p, "ActiveLock only exposes token and key; call release() to release the lock")
		return bad
	}
	if a, ok := c.st.manual[v]; ok && a.status != held {
		c.errf(p, "ActiveLock %s is no longer valid after release", name)
		return bad
	}
	c.capture(v, "")
	return &ir.ActiveField{X: x, Name: name}
}

func (c *checker) releaseActive(call *syntax.Call, x ir.Expr) ir.Expr {
	v := root(x)
	if x.Type() != ir.ActiveLock || v == nil {
		c.errf(call.Pos, "check that lock() succeeded before calling release")
		return bad
	}
	if len(call.Args) > 0 {
		c.errf(call.Pos, "release() takes no arguments")
		return bad
	}
	c.capture(v, "&")
	if v.Param && v.Mode != "&" {
		c.errf(call.Pos, "release needs an &ActiveLock parameter from zr:sync")
	}
	a, manual := c.st.manual[v]
	if !manual {
		return &ir.ActiveField{X: x, Name: "release"}
	}
	c.checkRelease(v, a, call.Pos)
	c.markRelease(v, &a, true)
	c.st.manual[v] = a
	return &ir.ActiveField{X: x, Name: "release"}
}

func (c *checker) manualRegion(s syntax.Stmt) *ir.ManualRegion {
	if !c.st.hasManual() {
		return nil
	}
	pos := syntax.StatementPos(s)
	r := &ir.ManualRegion{Line: pos.Line, Col: pos.Col, Ports: map[*ir.LockTarget]*ir.Var{}}
	for v, a := range c.st.manual {
		if a.status == held {
			for _, t := range a.targets {
				if t.Port != nil && !slices.Contains(c.ports, t) {
					if prev := r.Ports[t]; prev == nil || v.Name < prev.Name {
						r.Ports[t] = v
					}
				}
			}
		}
	}
	return r
}
func (c *checker) warnActive(v *ir.Var, a activeState) {
	if a.status&held != 0 && a.deferred == "" && a.origin != nil && !a.origin.warned && (c.arrow == nil || !c.arrow.outer[v]) {
		if v.Name == "_" {
			c.warnf(a.origin.pos, "discarding the permit may leave the lock held; keep the permit and call release()")
		} else {
			c.warnf(a.origin.pos, "permit %s may leave the lock held; use defer %s.release()", v.Name, v.Name)
		}
		a.origin.warned = true
	}
}
func (c *checker) warnActiveExit() {
	for v, a := range c.st.manual {
		c.warnActive(v, a)
	}
}
func (c *checker) closeActive(label string) {
	for v, a := range c.st.manual {
		if a.deferred == label {
			a.status = released
			c.st.manual[v] = a
		}
		if a.block == label {
			if !c.st.dead {
				c.warnActive(v, a)
			}
			if a.status&held != 0 && !c.st.dead {
				// Al perder el nombre ya no se puede acceder al dato.
				// La adquisición y los préstamos siguen vivos.
				a.status |= released
				a.err = nil
				c.st.manual[v] = a
			} else {
				delete(c.st.manual, v)
			}
		}
	}
}

func (c *checker) checkLockReturn(m *ir.ManualLock, p syntax.Pos) {
	targets := manualTargets(m.Keys)
	if len(targets) == 0 {
		c.errf(p, "cannot prove the lifetime of the [lock] targets")
	}
	for _, t := range targets {
		if t.Global != nil {
			continue
		}
		x := t.Port
		if t.Port != nil {
			c.fn.LockBorrowsReceiver = true
		}
		if a, ok := t.Address.(*ir.Address); ok {
			x = a.X
		}
		if x == nil || root(x) != c.fn.Receiver || indexed(x) || throughExclusive(x) {
			c.errf(p, "cannot prove the lifetime of the [lock] target; use a field of this or a global")
			return
		}
	}
}

// Una llamada directa a release es suficiente. Si la llamada es
// condicional, se pierde el derecho al dato, pero aún puede faltar soltar.
func directReleaseCallback(fn *ir.Func, i int) bool {
	fn = methodOrigin(fn)
	if fn.Body == nil || i >= len(fn.Params) || len(fn.Body.Stmts) == 0 {
		return false
	}
	s, ok := fn.Body.Stmts[0].(*ir.ExprStmt)
	if !ok {
		return false
	}
	switch x := s.X.(type) {
	case *ir.Invoke:
		return root(x.Fun) == fn.Params[i]
	case *ir.ActiveField:
		return x.Name == "release" && root(x.X) == fn.Params[i]
	}
	return false
}
func (c *checker) callbackRelease(x ir.Expr, sure bool, p syntax.Pos) {
	arrows := c.closureValues(x)
	for _, a := range arrows {
		if a.Func == nil || a.Func.Body == nil {
			continue
		}
		var first ir.Expr
		if len(a.Func.Body.Stmts) > 0 {
			if s, ok := a.Func.Body.Stmts[0].(*ir.ExprStmt); ok {
				first = s.X
			}
		}
		ir.Walk(a.Func.Body, func(n any) bool {
			switch x := n.(type) {
			case *ir.Arrow, *ir.Task:
				return false
			case *ir.ActiveField:
				if x.Name == "release" {
					c.callbackActive(root(x.X), sure && len(arrows) == 1 && first == x, p)
				} else if x.Name == "token" {
					c.liveToken(c.st.tokenLoans[root(x.X)], p)
				}
			}
			return true
		})
	}
}
func (c *checker) callbackActive(v *ir.Var, sure bool, p syntax.Pos) {
	a, ok := c.st.manual[v]
	if !ok {
		return
	}
	c.checkRelease(v, a, p)
	c.markRelease(v, &a, sure)
	c.st.manual[v] = a
}

func (c *checker) manualValue(v *ir.Var) bool {
	if v == nil || !v.KeyValue {
		return false
	}
	for _, a := range c.st.manual {
		if a.status == held && slices.ContainsFunc(a.targets, func(t *ir.LockTarget) bool { return t.Value == v }) {
			return true
		}
	}
	return false
}

func (c *checker) checkRelease(v *ir.Var, a activeState, p syntax.Pos) {
	for f := c.activeLock; f != nil; f = f.parent {
		if slices.Contains(f.tokens, loan{v: v}) {
			c.errf(p, "cannot release the permit while a lock uses its token")
		}
	}
	if len(c.loops) > a.loops {
		c.errf(p, "cannot prove the permit stays valid across iterations; release it outside the loop")
	}
	for _, child := range c.st.manual {
		if child.status&held != 0 && slices.ContainsFunc(child.parents, func(l loan) bool { return l.v == v }) {
			c.errf(p, "release the permit that uses this token first")
		}
	}
	for _, t := range a.targets {
		if t.Value != nil && c.tokenBorrowed(t.Value, "") {
			c.errf(p, "cannot call release while the locked data is borrowed")
		}
	}
}

func (c *checker) markRelease(v *ir.Var, a *activeState, sure bool) {
	if sure {
		a.status = released
	} else {
		a.status |= released
	}
	for _, f := range c.failureFrames {
		if old, ok := f.manual[v]; ok {
			old.status |= released
			f.manual[v] = old
		}
	}
}

// Un rescue exterior puede continuar en el mismo hilo, pero ya no
// tiene el nombre de los permisos que se perdieron durante el fallo.
func (c *checker) activeFailure() {
	for v, a := range c.st.manual {
		if a.status&held == 0 || a.deferred != "" {
			continue
		}
		caught := false
		for _, frame := range c.failureFrames {
			_, caught = frame.manual[v]
			if !caught {
				lost := a
				lost.status |= released | missed
				lost.err = nil
				frame.manual[v] = lost
			}
		}
		if !caught {
			c.warnActive(v, a)
		}
	}
}
