package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func builtinDispose(t ir.Type) bool {
	return t != nil && (ir.IsArenaMem(t) || t.Kind() == ir.KOwner || t.Kind() == ir.KArray && !ir.IsFixedArray(t))
}

// También en ?.dispose() el cierre consume el dueño, sin copiarlo al reusarlo.
func (c *checker) disposeReceiver(x ir.Expr, pos syntax.Pos, deferred bool) ir.Expr {
	if x.Type().Kind() == ir.KArray {
		if view, _ := c.viewOf(x); view != nil {
			c.errf(pos, "es una vista; dispose necesita el dueño del array")
			return x
		}
	}
	v, _ := place(x)
	if v != nil && (v.IsView || v.Borrowed || v.Param && v.Mode != "*" || indexed(x) || v.Type.Kind() == ir.KRef) {
		c.errf(pos, "dispose necesita el dueño; entrega el valor con * o sácalo de su contenedor")
		return x
	}
	if deferred && v != nil {
		return x
	}
	return c.consume(x, transferPurpose{kind: moveDispose}, pos)
}

// Record possible implicit cleanups now, and check their effects after the
// whole-program wait analysis has resolved calls (including callbacks).
type cleanupSite struct {
	exitVar   *ir.Var
	fn        *ir.Func
	erased    ir.Type
	pos       syntax.Pos
	block     *ir.Block
	owner     *ir.Func
	container bool
}

func (c *checker) recordCleanup(t ir.Type, pos syntax.Pos) {
	c.recordPlaceCleanup(t, pos, fieldPlace{}, false)
}

// Bind erased types to the concrete types that reach them, including generic
// forwarding chains. An owned parameter of T can drop its caller's value.
func cleanupBindings(prog *ir.Program) map[ir.Type][]ir.Type {
	out := map[ir.Type][]ir.Type{}
	add := func(key, typ ir.Type) {
		if key == typ || key == nil || typ == nil {
			return
		}
		for _, t := range out[key] {
			if t == typ {
				return
			}
		}
		out[key] = append(out[key], typ)
	}
	for _, fn := range prog.Funcs {
		ir.Walk(fn.Body, func(node any) bool {
			var f *ir.Func
			switch x := node.(type) {
			case *ir.Call:
				f = x.Func
			case *ir.FuncRef:
				f = x.Func
			case *ir.InterfaceValue:
				add(x.Interface, x.X.Type())
			}
			if f != nil && f.Origin != nil {
				for i, t := range f.TypeArgs {
					if i < len(f.Origin.TypeParams) {
						add(f.Origin.TypeParams[i], t)
					}
				}
				if owner, ok := f.Owner.(*ir.Struct); ok && owner.Base != nil {
					for i, t := range owner.Args {
						add(owner.Base.TypeParams[i], t)
					}
				}
			}
			return true
		})
	}
	return out
}

func (c *checker) checkAutomaticCleanups(bindings map[ir.Type][]ir.Type, waits map[*ir.Func]bool, effects map[*ir.Block][]cleanupSite) {
	var pending []cleanupSite
	for site := range c.autoCleanups {
		pending = append(pending, site)
		block := site.block
		if block == nil && site.owner != nil {
			block = site.owner.Body
		}
		if block != nil {
			effects[block] = append(effects[block], site)
		}
	}
	reported := map[syntax.Pos]bool{}
	// La reserva y la variable que recibe el valor pueden registrar la
	// misma limpieza en dos columnas de la declaración.
	containers := map[int]syntax.Pos{}
	for len(pending) > 0 {
		site := pending[len(pending)-1]
		pending = pending[:len(pending)-1]
		if site.fn != nil {
			_, receipt := site.fn.Ret.(*ir.Async)
			if !receipt && !waits[site.fn] {
				continue
			}
			if site.container {
				if p, ok := containers[site.pos.Line]; !ok || site.pos.Col < p.Col {
					containers[site.pos.Line] = site.pos
				}
			} else if !reported[site.pos] {
				reported[site.pos] = true
				c.errf(site.pos, "[dispose] no puede esperar en la limpieza automática; llama dispose() antes de salir")
			}
			continue
		}
		// The lexical place was already checked while collecting this site.
		probe := *c
		probe.st = newFlowState()
		probe.cleanupBlock, probe.fn = site.block, site.owner
		probe.autoCleanups = map[cleanupSite]bool{}
		for _, t := range bindings[site.erased] {
			probe.recordCleanup(t, site.pos)
		}
		for found := range probe.autoCleanups {
			found.container = found.container || site.container
			if !c.autoCleanups[found] {
				c.autoCleanups[found] = true
				pending = append(pending, found)
			}
		}
	}
	for _, pos := range containers {
		c.errf(pos, "[dispose] no puede esperar al soltar los valores de un array o del dueño de mem.create")
	}
}

func (c *checker) recordPlaceCleanup(t ir.Type, pos syntax.Pos, place fieldPlace, exiting bool) {
	if c.autoCleanups == nil || c.st == nil || c.st.dead {
		return
	}
	active := map[ir.Type]bool{}
	site := cleanupSite{pos: pos, block: c.cleanupBlock, owner: c.fn}
	if exiting {
		site.exitVar = place.v
	}
	remember := func(fn *ir.Func, erased ir.Type) {
		site.fn, site.erased = fn, erased
		c.autoCleanups[site] = true
	}
	var record func(ir.Type, fieldPlace)
	record = func(t ir.Type, p fieldPlace) {
		if t == nil || active[t] {
			return
		}
		if p.v != nil {
			m, moved := c.st.holes[p.v][p.path]
			if p.path == "" {
				m, moved = c.st.moved[p.v]
			}
			if moved && !m.partial && (m.copy == nil || !m.copy.Clone) {
				return
			}
			if exiting {
				for key, take := range c.st.scheduled {
					if key.place == p && take.takesValue() && !take.partial {
						return
					}
				}
			}
			if p.path == "" {
				if present, ok := c.st.known[localPresence{v: p.v}]; ok && !present {
					return
				}
			} else if present, ok := c.st.fields[p]; ok && !present {
				return
			}
		}
		active[t] = true
		defer delete(active, t)
		if !site.container && builtinDispose(t) {
			site.container = true
			defer func() { site.container = false }()
		}
		switch t := t.(type) {
		case *ir.TypeParam, *ir.Interface:
			remember(nil, t)
		case *ir.Struct:
			base := t
			if base.Base != nil {
				base = base.Base
			}
			if f := base.Protocols["[dispose]"]; f != nil {
				remember(f, nil)
			}
			for _, field := range t.Fields {
				child := fieldPlace{p.v, field.Name}
				if p.path != "" {
					child.path = p.path + "." + field.Name
				}
				record(field.Type, child)
			}
		case *ir.Enum:
			if f := c.methods[t]["[dispose]"]; f != nil {
				remember(f, nil)
			}
		case *ir.Optional:
			record(t.Elem, p)
		case *ir.Owner:
			record(t.Elem, fieldPlace{})
		case *ir.Array:
			record(t.Elem, fieldPlace{})
		case *ir.Tuple:
			for _, elem := range t.Elems {
				record(elem, fieldPlace{})
			}
		case *ir.Union:
			for _, member := range t.Members {
				record(member.Type, p)
			}
		case *ir.Result:
			record(t.Elem, p)
		case *ir.Ref:
			record(t.Elem, fieldPlace{})
		case *ir.Async:
			record(t.Elem, fieldPlace{})
		}
	}
	record(t, place)
}

func (c *checker) recordLocalCleanup(v *ir.Var, pos syntax.Pos, exiting bool) {
	if exiting && v.LockValue || v.IsView || v.Borrowed || v.Param && v.Mode != "*" || c.st.initialization[v] == unassigned {
		return
	}
	c.recordPlaceCleanup(v.Type, pos, fieldPlace{v, ""}, exiting)
}

// The same place may be captured for different exits. Reads and takes are
// recorded on the current control-flow path, in registration order.
type deferredPlace struct {
	place  fieldPlace
	target string
}

func (c *checker) pendingDisposeUse(p fieldPlace) bool {
	for key := range c.st.scheduled {
		if p.v == key.place.v && overlap(p.path, key.place.path) {
			return true
		}
	}
	return false
}

func (c *checker) deferTargetDepth(target string) int {
	for i, label := range c.blockScopes {
		if target == label {
			return i
		}
	}
	for ctx := c.blockReturn; ctx != nil; ctx = ctx.outer {
		if ctx.label == target {
			return ctx.depth
		}
	}
	return -1
}

func (c *checker) retainDeferUse(place fieldPlace, target string, move movedAt, pos syntax.Pos) {
	depth := c.deferTargetDepth(target)
	for key, old := range c.st.scheduled {
		if key.place.v != place.v || !overlap(key.place.path, place.path) {
			continue
		}
		// A deeper exit runs first. Equal exits drain newest first.
		oldDepth := c.deferTargetDepth(key.target)
		if move.takesValue() && depth >= oldDepth || old.takesValue() && oldDepth > depth {
			c.errf(pos, "%s tiene un defer pendiente; ordena las limpiezas para usar el valor antes de dispose()", place.v.Name)
			return
		}
	}
	if c.st.scheduled == nil {
		c.st.scheduled = map[deferredPlace]movedAt{}
	}
	key := deferredPlace{place, target}
	if prior := c.st.scheduled[key]; !prior.takesValue() || move.takesValue() {
		c.st.scheduled[key] = move
	}
	if move.takesValue() {
		place.v.DeferredTake = true
	}
}

// Staged call arguments are absent from Captures. Record only live places,
// preserving disjoint field paths within a captured struct.
func (c *checker) retainDeferredReads(d *ir.Defer, pos syntax.Pos) {
	live := map[*ir.Var]bool{}
	for _, v := range d.Captures {
		live[v] = true
	}
	for _, v := range d.Moves {
		delete(live, v)
	}
	add := func(v *ir.Var, path string) {
		if live[v] {
			c.retainDeferUse(fieldPlace{v, path}, d.Target, movedAt{}, pos)
		}
	}
	ir.Walk(d.Body, func(node any) bool {
		switch x := node.(type) {
		case *ir.FieldRef:
			if v, path := place(x); v != nil {
				add(v, path)
				return false
			}
		case *ir.VarRef:
			add(x.Var, "")
		case *ir.Assign:
			add(x.Var, "")
		case *ir.Destructure:
			if !x.Declare {
				for _, v := range x.Vars {
					add(v, "")
				}
			}
		}
		return true
	})
}

func (c *checker) scheduleDispose(x ir.Expr, target string, pos syntax.Pos) {
	v, path := place(x)
	// Check the ownership transfer at registration, then apply its effects only
	// to paths on which this scope actually drains the registered call.
	live, frames := c.st, c.failureFrames
	c.st, c.failureFrames = live.copy(), nil
	c.st.scheduled = nil // the transfer occurs at target, not now
	c.consume(x, transferPurpose{kind: moveDispose}, pos)
	m := c.st.moved[v]
	if path != "" {
		m = c.st.holes[v][path]
		if field := structField(x); field != nil {
			field.NeedsSlot = true
		}
	}
	c.st, c.failureFrames = live, frames
	c.retainDeferUse(fieldPlace{v, path}, target, m, pos)
}

func applyScheduled(st *flowState, target string) {
	for key, take := range st.scheduled {
		if key.target != target {
			continue
		}
		delete(st.scheduled, key)
		if !take.takesValue() {
			continue
		}
		p := key.place
		if p.path == "" {
			st.moved[p.v] = take
		} else {
			if st.holes[p.v] == nil {
				st.holes[p.v] = map[string]movedAt{}
			}
			st.holes[p.v][p.path] = take
		}
	}
}
