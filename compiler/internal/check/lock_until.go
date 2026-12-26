package check

import (
	"slices"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) lockUntilCall(value syntax.Expr) *syntax.Call {
	call, ok := unparen(value).(*syntax.Call)
	if !ok {
		return nil
	}
	sel, ok := call.Fun.(*syntax.Selector)
	if ok && sel.Associated && sel.Name == "until" && c.languageName(sel.X) == "Async" {
		return call
	}
	return nil
}

// Las opciones ya se evaluaron fuera. Solo la condición ve los nombres desarmados,
// todavía sin el permiso de escritura que tendrá el cuerpo.
func (c *checker) lockCondition(arg syntax.Expr, frame *lockScope) ir.Expr {
	pos := arg.ExprPos()
	if !slices.ContainsFunc(frame.targets, func(t *ir.LockTarget) bool { return !t.Frozen }) {
		c.errf(pos, "entry con Async:until necesita un destino con candado; para IRef usa waitWhileEq")
	}
	want := ir.FunctionOf(nil, ir.Bool, "&")
	arrow, ok := unparen(arg).(*syntax.Arrow)
	if !ok {
		x := c.expr(arg, want)
		c.assignable(x, want, pos)
		if _, named := x.(*ir.FuncRef); !named && x.Type() != ir.Invalid {
			c.errf(pos, "la condición de entry debe ser una arrow o una función sin capturas externas")
		}
		return x
	}
	inner := c.arrowChecker()
	inner.activeLock = frame // con las llaves de este lock, también sus nombres
	inner.locks = c.locks[frame.globals:]
	inner.ports = c.ports[frame.ports:]
	for _, t := range frame.targets {
		if t.Custom != nil {
			inner.borrowExpr(t.Custom)
		} else if t.Global != nil {
			inner.loans = append(inner.loans, loan{v: t.Global.Var})
		} else if addr, ok := t.Address.(*ir.Address); ok {
			inner.borrowExpr(addr.X)
		}
	}
	before := len(c.errs)
	a := c.checkArrow(arrow, want, inner, false)
	c.assignable(a, want, pos)
	if !slices.ContainsFunc(c.errs[before:], func(e syntax.Error) bool { return e.Severity != syntax.Warning }) {
		c.checkConditionCaptures(a, inner.arrow.outer, frame.targets, pos)
	}
	return a
}

// Una captura de xs[0] puede conservar xs entero. Comprobar cada lectura
// por su ruta en el cuerpo, no por la captura ya fusionada.
func (c *checker) checkConditionCaptures(a *ir.Arrow, outer map[*ir.Var]bool, targets []*ir.LockTarget, pos syntax.Pos) {
	for _, cap := range a.Captures {
		if cap.Mode != "" {
			c.errf(pos, "la condición de entry solo puede leer; no puede modificar ni prestar con &")
			return
		}
	}
	var external *ir.Var
	ir.Walk(a.Func.Body, func(node any) bool {
		if external != nil {
			return false
		}
		x, ok := node.(ir.Expr)
		if !ok {
			return true
		}
		for _, t := range targets {
			if t.Custom != nil && ir.SameSharedKey(t.Custom, x) {
				return false
			}
			if addr, ok := t.Address.(*ir.Address); ok && ir.SameSharedKey(addr.X, x) {
				return false
			}
			switch ref := x.(type) {
			case *ir.VarRef:
				if ref.Var == t.Value || t.Global != nil && ref.Var.Global == t.Global {
					return false
				}
			case *ir.FieldRef:
				if t.Frozen && ref.Field.Name == "v" && ir.SameSharedKey(ir.PortProjection(t.Port).X, ref.X) {
					return false
				}
			case *ir.Deref:
				if t.Address != nil && ir.SameSharedKey(t.Address, ref.X) {
					return false
				}
			}
		}
		if ref, ok := x.(*ir.VarRef); ok && (outer[ref.Var] || ref.Var.Global != nil) {
			external = ref.Var
		}
		return true
	})
	if external != nil {
		c.errf(pos, "la condición de entry solo puede leer los destinos de este lock; %s viene de afuera", external.Name)
	}
}

// Los cuerpos llamados ya están resueltos. Las globales y la mutación
// interior (p. ej. Atomic.set) no requieren una captura exclusiva.
func (c *checker) checkLockCondition(u *ir.LockUntil, blockingWaits func(any) bool) {
	pos := syntax.Pos{Line: u.Line, Col: u.Col}
	if c.untilWaits(u.Condition, pos, blockingWaits) {
		return
	}
	// El permiso sobre una global es léxico. Los ayudantes solo pueden
	// consultar lo que se les pasa, sin acceder a globales por su cuenta.
	indirect := false
	seen := map[*ir.Func]bool{}
	invalid := false
	var visit func(any) bool
	follow := func(f *ir.Func) {
		if f == nil {
			return
		}
		f = methodOrigin(f)
		if seen[f] {
			return
		}
		seen[f] = true
		prior := indirect
		indirect = true
		ir.Walk(f.Body, visit)
		indirect = prior
	}
	visit = func(node any) bool {
		if invalid {
			return false
		}
		switch x := node.(type) {
		case *ir.VarRef:
			invalid = indirect && x.Var.Global != nil
		case *ir.Assign:
			invalid = x.Var.Global != nil
		case *ir.TimeCall:
			invalid = ir.IsMoment(x.T) && x.X == nil
		case *ir.CancelCall:
			invalid = x.Name == "cancel" || x.Name == "child"
		case *ir.AtomicCall:
			invalid = x.Receiver != nil && x.Name != "get"
		case *ir.Lock, *ir.ManualLock, *ir.ActiveField, *ir.Address, *ir.PointerAssign, *ir.Task, *ir.TaskUntil, *ir.TaskSleep, *ir.Print:
			invalid = true
		case *ir.Call:
			follow(x.Func)
		case *ir.FuncRef:
			follow(x.Func)
		case *ir.Binary:
			follow(x.Protocol)
		case *ir.Stringify:
			follow(x.Method)
		}
		return !invalid
	}
	ir.Walk(u.Condition, visit)
	if invalid {
		c.errf(pos, "la condición de entry solo puede leer los destinos de este lock")
	}
}
