package check

import (
	"slices"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func containsToken(t ir.Type) bool {
	return ir.ContainsOwned(t, func(t ir.Type) bool { return t == ir.LockToken })
}

// Cada origen es el token de una cabecera o un parámetro. Los alias y
// opcionales conservan los orígenes posibles al unir caminos.
func (c *checker) tokenOrigins(x ir.Expr) []loan {
	var origins []loan
	ir.Walk(x, func(n any) bool {
		if field, ok := n.(*ir.ActiveField); ok && field.Name == "token" {
			if v := root(field.X); v != nil {
				origins = append(origins, c.st.tokenLoans[v]...)
			}
		}
		if ref, ok := n.(*ir.VarRef); ok && ir.IsLockToken(ref.Var.Type) {
			ls := c.st.tokenLoans[ref.Var]
			if ref.Var.Param {
				ls = []loan{{v: ref.Var}}
			}
			for _, l := range ls {
				if !slices.Contains(origins, l) {
					origins = append(origins, l)
				}
			}
		}
		return true
	})
	return origins
}

func (c *checker) bindToken(v *ir.Var, x ir.Expr, p syntax.Pos) {
	if !ir.IsLockToken(v.Type) || v.Name == "_" {
		return
	}
	origins := c.tokenOrigins(x)
	for _, l := range origins {
		if v.Global != nil || v.LockValue || c.outlivesToken(v, l.v) {
			c.errf(p, "el token no se puede guardar fuera del lock que lo entregó")
			return
		}
	}
	c.st.tokenLoans[v] = origins
}

func (c *checker) outlivesToken(v, origin *ir.Var) bool {
	for s := c.scope; s != nil; s = s.parent {
		if info := s.vars[v.Name]; info != nil && info.v == v {
			return false
		}
		if info := s.vars[origin.Name]; info != nil && info.v == origin {
			return true
		}
	}
	return false
}

func (c *checker) checkCapturedToken(x ir.Expr, p syntax.Pos) {
	for _, a := range c.closureValues(x) {
		for _, cap := range a.Captures {
			if ir.IsLockToken(cap.Var.Type) {
				origins := c.tokenOrigins(cap.Value)
				c.liveToken(origins, p)
				c.checkToken(x, origins, nil, p)
			}
		}
	}
}

func (c *checker) checkTokenArgs(args []ir.Expr, params []*ir.Var, p syntax.Pos) {
	for i, arg := range args {
		if arg.Type().Kind() == ir.KFunction {
			c.checkCapturedToken(arg, p)
		}
		if !ir.IsLockToken(arg.Type()) {
			continue
		}
		if i < len(params) && (params[i].Generic || params[i].Mode == "&") {
			c.errf(p, "pasa el token con un parámetro @LockToken o @LockToken? de zr:sync")
			continue
		}
		c.checkToken(arg, c.tokenOrigins(arg), nil, p)
	}
}

// El dato prestado es el .v de la cabecera, no la manija. Reentrar con
// un parámetro también asocia el permiso nuevo con el token recibido.
func (c *checker) checkToken(use ir.Expr, origins []loan, targets []*ir.LockTarget, p syntax.Pos) {
	frames := c.activeLock
	for v, a := range c.st.manual {
		if a.status == held {
			frames = &lockScope{parent: frames, targets: a.targets, tokens: c.st.tokenLoans[v]}
		}
	}
	for f := frames; f != nil; f = f.parent {
		if !slices.ContainsFunc(origins, func(l loan) bool { return slices.Contains(f.tokens, l) }) {
			continue
		}
		for _, t := range f.targets {
			if t.Reentries == nil {
				t.Reentries = map[ir.Expr]bool{}
			}
			t.Reentries[use] = true
			for _, next := range targets {
				if next.Write && !t.Write && next.SameDestination(t) {
					c.errf(p, "el token no puede subir un permiso de lectura a escritura")
					return
				}
			}
			v, path := t.Value, ""
			if a, ok := t.Address.(*ir.Address); ok {
				v, path = place(a.X)
			}
			if v != nil && c.tokenBorrowed(v, path) {
				c.errf(p, "no se puede pasar el token mientras el dato del lock está prestado")
				return
			}
		}
	}
}

func (c *checker) tokenBorrowed(v *ir.Var, path string) bool {
	uses := func(loans []loan) bool {
		for _, l := range loans {
			if !l.pinned && l.v == v && overlap(path, l.path) {
				return true
			}
		}
		return false
	}
	if c.borrowedPath(v, path) || uses(c.loans) {
		return true
	}
	for _, loop := range c.loops {
		if uses(loop.cursorLoans) {
			return true
		}
	}
	for view, ls := range c.st.viewLoans {
		if c.viewLive(view) && uses(ls) {
			return true
		}
	}
	for _, ls := range c.st.ownerLoans {
		if uses(ls) {
			return true
		}
	}
	for _, ls := range c.st.arrowLoans {
		if uses(ls) {
			return true
		}
	}
	return false
}

func (c *checker) checkTokenTransfer(to transferPurpose, p syntax.Pos) {
	switch to.kind {
	case moveAssignment, moveConditional, moveGroup, moveDestructure, moveCallArgument, moveInvokeArgument, moveCoalesce:
		return
	case moveReturn, moveBlock:
		c.errf(p, "no se puede devolver el token de lock")
	default:
		c.errf(p, "el token de lock no se puede guardar en %s", to.destination())
	}
}
