package rust

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

func (e *emitter) activeOptions(opts ir.LockOptions) string {
	if opts.Forward != nil {
		return e.expr(opts.Forward, natural)
	}
	if u := opts.Until; u != nil && u.Cancel != nil {
		return "::zrrt::refs::Options::new_cancel(" + e.lockOptions(opts) + ", &" + e.cancelOptions(u.WaitOptions) + ")"
	}
	timeout := e.none
	if u := opts.Until; u != nil && u.Timeout != nil {
		timeout = e.some + "(" + e.timeTicks(u.Timeout) + ")"
	}
	return "::zrrt::refs::Options::new(" + e.lockOptions(opts) + ", " + timeout + ")"
}

func (e *emitter) manualLock(m *ir.ManualLock) string {
	var key string
	if k, ok := m.Keys.(*ir.LockKeys); ok {
		key = e.lockKeys(k)
	} else {
		key = e.expr(m.Keys, natural)
	}
	var views []lockView
	if m.Options.Until != nil {
		for _, t := range ir.Destinations((&ir.LockTarget{Keys: m.Keys}).Members()) {
			if t.Port != nil {
				views = append(views, lockView{t, t.Saved, e.fresh("locked")})
			}
		}
	}
	args := "(" + e.activeOptions(m.Options) + ", " + e.lockTest(m.Options.Until, views) + ")"
	take := "(" + key + ").__zr_manual" + args
	if e.usesTasks && !m.Options.AlwaysImmediate() {
		future := "(" + key + ").__zr_manual_async" + args
		if e.async {
			take = future + ".await"
		} else {
			take = e.blockOnCallback(future)
		}
	}
	return take + ".map_err(|msg| " + e.basicError(e.stringType+"::from(msg)") + ")"
}

// La guarda de cada préstamo termina antes de la siguiente llamada que
// pueda reentrar o soltar. Las ramas tienen su propio estado de flujo.
func (e *emitter) enterManual(r *ir.ManualRegion, s ir.Stmt) func() {
	prior := e.async
	e.async = false
	old := map[*ir.Var]string{}
	var guards []string
	bind := func(v *ir.Var) {
		if v == nil || !v.KeyValue {
			return
		}
		if _, ok := old[v]; ok {
			return
		}
		for t, owner := range r.Ports {
			if t.Value != v {
				continue
			}
			old[v] = e.captureNames[v]
			if t.Frozen {
				e.captureNames[v] = "(*" + t.Saved + ".__zr_get())"
				return
			}
			p := e.fresh("permit")
			e.line("let %s = (%s).as_ref().unwrap().__zr_permit();", p, e.varName(owner))
			guard := e.fresh("loan")
			mut, method := "", "__zr_get"
			if t.Write {
				mut, method = "mut ", "__zr_get_mut"
			}
			e.line("let %s%s = %s.%s(&%s);", mut, guard, t.Saved, method, p)
			e.captureNames[v] = "(*" + guard + ")"
			guards = append(guards, guard, p)
			return
		}
	}
	ir.Walk(s, func(n any) bool {
		switch x := n.(type) {
		case *ir.Task, *ir.Block, *ir.Defer:
			return false
		case *ir.VarRef:
			bind(x.Var)
		case *ir.Assign:
			bind(x.Var)
		}
		return true
	})
	return func() {
		e.async = prior
		for _, g := range guards {
			e.line("::std::mem::drop(%s);", g)
		}
		for v, name := range old {
			if name == "" {
				delete(e.captureNames, v)
			} else {
				e.captureNames[v] = name
			}
		}
	}
}

func (e *emitter) activeField(x *ir.ActiveField, c ctx) string {
	recv := e.readPlace(x.X)
	if x.Name == "release" {
		recv = e.place(x.X)
	}
	return e.valueAdapt("("+recv+").__zr_"+x.Name+"()", x.Type(), c)
}

func (e *scanState) scanManualLock(x *ir.ManualLock) {
	e.needsZrrt, e.usesHandles, e.usesError = true, true, true
	e.scanExpr(x.Keys)
	e.scanExpr(x.Options.Forward)
	e.scanExpr(x.Options.Token)
	e.scanExpr(x.Options.Immediate)
	e.scanExpr(x.Options.PoisonedError)
	if u := x.Options.Until; u != nil {
		e.scanExpr(u.Timeout)
		e.scanExpr(u.Cancel)
		e.scanExpr(u.Condition)
	}
}
