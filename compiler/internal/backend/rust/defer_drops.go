package rust

import "github.com/my-rv/zeruleang/compiler/internal/ir"

// Las secuencias no abren un ámbito nuevo. Tanto el almacenamiento como el
// orden de limpieza siguen las declaraciones directas del bloque.
func directLocals(stmts []ir.Stmt) []*ir.Var {
	return declarationOrder(stmts, nil)
}

func declarationOrder(stmts []ir.Stmt, atDefer func(*ir.Defer, int)) []*ir.Var {
	var vars []*ir.Var
	add := func(v *ir.Var) {
		if v.Name != "_" {
			vars = append(vars, v)
		}
	}
	var walk func([]ir.Stmt)
	walk = func(stmts []ir.Stmt) {
		for _, s := range stmts {
			switch s := s.(type) {
			case *ir.Sequence:
				walk(s.Stmts)
			case *ir.Let:
				add(s.Var)
			case *ir.Destructure:
				if s.Declare {
					for _, v := range s.Vars {
						add(v)
					}
				}
			case *ir.Defer:
				if atDefer != nil {
					atDefer(s, len(vars))
				}
			}
		}
	}
	walk(stmts)
	return vars
}

func (e *emitter) cleanupOrder(root any, actions []*deferAction) ([]*ir.Var, []*deferAction, bool) {
	stmts, ok := root.([]ir.Stmt)
	if !ok {
		return nil, actions, false
	}
	positions := map[*ir.Defer]int{}
	locals := declarationOrder(stmts, func(d *ir.Defer, index int) { positions[d] = index })
	owner := func(v *ir.Var) bool { return !v.IsView && ir.IsOwned(v.Type) }
	for _, a := range actions {
		if _, direct := positions[a.statement]; direct {
			continue
		}
		// Un defer# desde una rama o un bucle se registra en ejecución.
		// Cada declaración agrega su marca a la misma pila.
		if e.deferDrops == nil {
			e.deferDrops = map[*ir.Var]*deferAction{}
		}
		for _, v := range locals {
			if owner(v) {
				drop := &deferAction{drop: v}
				e.deferDrops[v] = drop
				actions = append(actions, drop)
			}
		}
		return locals, actions, false
	}

	// Rust suelta el prefijo al salir del marco y el sufijo al salir del
	// cuerpo protegido. Solo se intercalan los dueños entre registros.
	first := positions[actions[0].statement]
	last := positions[actions[len(actions)-1].statement]
	for i := last; i < len(locals); i++ {
		if locals[i].DeferredTake {
			last = i + 1
		}
	}
	var ordered []*deferAction
	next := first
	until := func(end int) {
		for _, v := range locals[next:end] {
			if owner(v) {
				ordered = append(ordered, &deferAction{drop: v})
			}
		}
		next = end
	}
	for _, a := range actions {
		until(positions[a.statement])
		ordered = append(ordered, a)
	}
	until(last)
	return locals[:last], ordered, true
}

func (e *emitter) registerDrop(v *ir.Var) {
	if a := e.deferDrops[v]; a != nil {
		e.line("%s.push(%s::%s(()));", a.stack, a.enum, a.variant)
	}
}

func (a *deferAction) captures() []*ir.Var {
	if a.drop != nil {
		return []*ir.Var{a.drop}
	}
	return a.statement.Captures
}

func (e *emitter) dropLive(v *ir.Var, result, failed string) {
	slot := e.storageNames[v] + ".0"
	// take deja el lugar vacío tanto para un movimiento como para Drop.
	e.line("crate::zr_rt::cleanup(&mut %s, %s, || ::std::mem::drop(%s.take()));", result, failed, slot)
}
