package check

import (
	"maps"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

// Estado de flujo: copiar, fusionar y bifurcar caminos.

type initialization uint8
type localPresence struct {
	v     *ir.Var
	inner bool
}
type pairLink struct {
	absent, present *ir.Var
}
type flowState struct {
	manual      map[*ir.Var]activeState
	optionTexts map[*ir.Var]optionTexts
	flowLoans
	unionFields     map[fieldPlace]*ir.Var
	writtenPresence map[*ir.Var]bool // presencia establecida al asignar, para la prueba de valor/error
	scheduled       map[deferredPlace]movedAt
	taskReceipts    map[fieldPlace][]taskReceipt
	waitedReceipts  map[taskReceipt]bool
	timed           map[timedDelivery]bool
	initialization  map[*ir.Var]initialization
	fields          map[fieldPlace]bool
	moved           map[*ir.Var]movedAt
	known           map[localPresence]bool // presencia comprobada de una local opcional
	pairs           map[pairLink]bool      // una ausencia prueba la presencia en el otro canal
	holes           map[*ir.Var]map[string]movedAt
	dead            bool // después de return/break/continue: no se llega aquí
}

func newFlowState() *flowState {
	return (&flowState{}).copy()
}

func (s *flowState) copyForCapture() *flowState {
	n := s.copy()
	n.fields = nil
	return n
}

func (s *flowState) liveCopy() *flowState {
	n := s.copy()
	n.dead = false
	return n
}

// A diferencia de maps.Clone, los mapas de uso directo también deben
// admitir escrituras cuando el estado de partida está vacío.
func writableClone[K comparable, V any](src map[K]V) map[K]V {
	dst := make(map[K]V, len(src))
	maps.Copy(dst, src)
	return dst
}

func (s *flowState) copy() *flowState {
	n := &flowState{
		manual:          writableClone(s.manual),
		timed:           maps.Clone(s.timed),
		optionTexts:     writableClone(s.optionTexts),
		flowLoans:       s.flowLoans.copy(),
		unionFields:     maps.Clone(s.unionFields),
		writtenPresence: maps.Clone(s.writtenPresence),
		scheduled:       writableClone(s.scheduled),
		fields:          writableClone(s.fields),
		moved:           writableClone(s.moved),
		known:           writableClone(s.known),
		pairs:           writableClone(s.pairs),
		holes:           make(map[*ir.Var]map[string]movedAt, len(s.holes)),
		dead:            s.dead,
	}
	n.mergeTaskReceipts(s)
	if len(s.initialization) != 0 {
		n.initialization = maps.Clone(s.initialization)
	}
	for v, hs := range s.holes {
		n.holes[v] = writableClone(hs)
	}
	return n
}

// merge une caminos: una variable movida en cualquiera queda movida.
func merge(ss ...*flowState) *flowState {
	out := newFlowState()
	out.dead = true
	for _, s := range ss {
		if s.dead {
			continue
		}
		out.mergeActive(s)
		out.flowLoans.merge(s.flowLoans, out.dead)
		out.mergeTaskReceipts(s)
		if len(s.initialization) != 0 && out.initialization == nil {
			out.initialization = map[*ir.Var]initialization{}
		}
		for v, init := range out.initialization {
			if other := s.initialization[v]; other == 0 {
				out.initialization[v] = init | assigned
			}
		}
		for v, init := range s.initialization {
			if out.initialization[v] == 0 && !out.dead {
				init |= assigned
			}
			out.initialization[v] |= init
		}
		if out.dead {
			maps.Copy(out.optionTexts, s.optionTexts)
			out.timed = maps.Clone(s.timed)
			out.unionFields = maps.Clone(s.unionFields)
			out.writtenPresence = maps.Clone(s.writtenPresence)
			for k, v := range s.fields {
				out.fields[k] = v
			}
			for k, v := range s.known {
				out.known[k] = v
			}
			for k, v := range s.pairs {
				out.pairs[k] = v
			}
		} else {
			for proof := range out.timed {
				if !s.timed[proof] {
					delete(out.timed, proof)
				}
			}
			for k, v := range out.optionTexts {
				if w, ok := s.optionTexts[k]; ok {
					out.optionTexts[k] = v | w
				} else {
					delete(out.optionTexts, k)
				}
			}
			for k, v := range out.unionFields {
				if s.unionFields[k] != v {
					delete(out.unionFields, k)
				}
			}
			for k, v := range out.writtenPresence {
				if w, ok := s.writtenPresence[k]; !ok || w != v {
					delete(out.writtenPresence, k)
				}
			}
			for k, v := range out.fields {
				if other, ok := s.fields[k]; !ok || other != v {
					delete(out.fields, k)
				}
			}
			for k, v := range out.known {
				if x, ok := s.known[k]; !ok || x != v {
					delete(out.known, k)
				}
			}
			for k, v := range out.pairs {
				if s.pairs[k] != v {
					delete(out.pairs, k)
				}
			}
		}
		out.dead = false
		for v, hs := range s.holes {
			if out.holes[v] == nil {
				out.holes[v] = map[string]movedAt{}
			}
			for path, m := range hs {
				if prior, ok := out.holes[v][path]; ok {
					m = mergeMoves(m, prior)
				}
				out.holes[v][path] = m
			}
		}
		for k, v := range s.moved {
			if prior, ok := out.moved[k]; ok {
				v = mergeMoves(v, prior)
			}
			out.moved[k] = v
		}
	}
	// A conditional move still forbids reads, but the other path can drop
	// the value automatically. Keep both facts when checking cleanups.
	for p, move := range out.moved {
		for _, s := range ss {
			if _, moved := s.moved[p]; !s.dead && !moved {
				move.partial = true
			}
		}
		out.moved[p] = move
	}
	for v, holes := range out.holes {
		for path, move := range holes {
			for _, branch := range ss {
				if _, moved := branch.holes[v][path]; !branch.dead && !moved {
					move.partial = true
				}
			}
			holes[path] = move
		}
	}
	for _, s := range ss {
		if s.dead {
			continue
		}
		for key, use := range s.scheduled {
			prior, ok := out.scheduled[key]
			if !ok || use.takesValue() {
				use.partial = use.partial || prior.partial
				out.scheduled[key] = use
			}
		}
	}
	for key, use := range out.scheduled {
		if !use.takesValue() {
			continue
		}
		for _, branch := range ss {
			if !branch.dead && !branch.scheduled[key].takesValue() {
				use.partial = true
			}
		}
		out.scheduled[key] = use
	}

	return out
}

func (c *checker) invalidate(v *ir.Var) {
	for _, frame := range c.failureFrames {
		frame.invalidate(v)
	}
	c.st.invalidate(v)
}

func (c *checker) markInitialized(v *ir.Var) {
	if vi := c.lookup(v.Name); vi != nil && vi.v == v {
		vi.rename = ""
		for scope := c.scope; scope != nil; scope = scope.parent {
			for _, other := range scope.vars {
				if other.rename == v.Name && c.viewLive(other.v) {
					other.rename = ""
				}
			}
		}
	}
	if !v.Delayed || c.st.dead {
		return
	}
	c.st.initialization[v] = assigned
	for _, frame := range c.failureFrames {
		if frame.initialization[v] != 0 {
			frame.initialization[v] |= assigned
		}
	}
}

func (c *checker) invalidateFields(v *ir.Var, path string) {
	c.st.invalidateFields(v, path)
	for _, frame := range c.failureFrames {
		frame.invalidateFields(v, path)
	}
}

func (s *flowState) invalidateFields(v *ir.Var, path string) {
	delete(s.optionTexts, v)
	for k := range s.unionFields {
		if k.v == v && overlap(k.path, path) {
			delete(s.unionFields, k)
		}
	}
	for k := range s.fields {
		if k.v == v {
			delete(s.fields, k)
		}
	}
}

// Una escritura invalida las pruebas sobre el valor. Los préstamos de la
// nueva asignación ya pueden estar registrados y conservan su vigencia.
func (s *flowState) invalidate(v *ir.Var) {
	for owner, a := range s.manual {
		if a.err == v {
			a.err = nil
			s.manual[owner] = a
		}
	}
	s.invalidateFields(v, "")
	delete(s.writtenPresence, v)
	for proof := range s.timed {
		if proof.variable == v {
			// Reasignar el indicador no devuelve una entrega ya comprobada.
			if present, known := s.known[localPresence{v: v}]; known && present == proof.present {
				s.markDelivered(proof.receipt)
			}
			delete(s.timed, proof)
		}
	}
	delete(s.known, localPresence{v: v})
	delete(s.known, localPresence{v: v, inner: true})
	for link := range s.pairs {
		if link.absent == v || link.present == v {
			delete(s.pairs, link)
		}
	}
}

func (c *checker) logicalBinary(e *syntax.Binary, operand func(syntax.Expr) ir.Expr) ir.Expr {
	x := operand(e.X)
	before := c.st.copy()
	c.facts(e.X, e.Op == syntax.LAND)
	y := operand(e.Y)
	if c.logicalFacts == nil {
		c.logicalFacts = map[*syntax.Binary]optionalFacts{}
	}
	c.logicalFacts[e] = optionalFacts{vars: c.st.known, fields: c.st.fields}
	c.st = merge(before, c.st)
	if c.editor != nil {
		c.editor.expression(e, ir.Bool)
	}
	return &ir.Binary{Op: binOps[e.Op], X: x, Y: y, T: ir.Bool}
}
func (c *checker) innerPresence(v *ir.Var) bool {
	o, ok := v.Type.(*ir.Optional)
	return ok && o.Elem.Kind() == ir.KOptional && c.st.known[localPresence{v: v}]
}
func (c *checker) refineLocal(v *ir.Var) ir.Expr {
	if narrowed := c.narrowed(fieldPlace{v: v}); narrowed != nil {
		return &ir.VarRef{Var: narrowed}
	}
	var x ir.Expr = &ir.VarRef{Var: v}
	if o, ok := v.Type.(*ir.Optional); ok && c.st.known[localPresence{v: v}] {
		x = &ir.Unwrap{X: x}
		if o.Elem.Kind() == ir.KOptional && c.st.known[localPresence{v: v, inner: true}] {
			x = &ir.Unwrap{X: x}
		}
	}
	return x
}

// facts agrega las pruebas verdaderas en el camino elegido.
func (c *checker) facts(e syntax.Expr, truth bool) {
	switch e := unparen(e).(type) {
	case *syntax.Selector:
		if !truth {
			if t, ok := c.field(e, false).Type().(*ir.Optional); ok && conditionCanFail(t.Elem) {
				return
			}
		}
		c.fieldPresence(e, truth)
	case *syntax.Ident:
		vi := c.lookup(e.Name)
		if vi != nil {
			if vi.v.Type == ir.Bool {
				c.st.timedTestFacts(vi.v, truth)
				return
			}
			if o, ok := vi.v.Type.(*ir.Optional); ok && conditionCanFail(o.Elem) && !truth {
				return
			}
		}
		c.presence(e, truth)
	case *syntax.Unary:
		if e.Op == syntax.NOT {
			c.facts(e.X, !truth)
		}
	case *syntax.Binary:
		if e.Op == syntax.LAND && truth || e.Op == syntax.LOR && !truth {
			// El operando derecho pudo invalidar las pruebas del izquierdo.
			proven := c.logicalFacts[e]
			for v, present := range proven.vars {
				c.st.known[v] = present
			}
			if c.st.fields == nil && len(proven.fields) != 0 {
				c.st.fields = map[fieldPlace]bool{}
			}
			for field, present := range proven.fields {
				c.st.fields[field] = present
			}
			c.facts(e.Y, truth)
			return
		}
		if e.Op != syntax.EQL && e.Op != syntax.NEQ {
			return
		}
		x, y := unparen(e.X), unparen(e.Y)
		if _, ok := x.(*syntax.BoolLit); ok {
			x, y = y, x
		}
		if b, ok := y.(*syntax.BoolLit); ok && c.typeHint(x) == ir.Bool {
			c.facts(x, (truth == b.Value) == (e.Op == syntax.EQL))
			return
		}
		if _, ok := x.(*syntax.NilLit); ok {
			x, y = y, x
		}
		if _, ok := y.(*syntax.NilLit); !ok {
			return
		}
		if id, ok := x.(*syntax.Ident); ok {
			c.presence(id, truth == (e.Op == syntax.NEQ))
		} else if sel, ok := x.(*syntax.Selector); ok {
			c.fieldPresence(sel, truth == (e.Op == syntax.NEQ))
		} else if ix, ok := x.(*syntax.Index); ok {
			if k, stable := c.readIndexPlace(ix); stable {
				c.setFieldPresence(k, truth == (e.Op == syntax.NEQ))
			}
		}
	}
}
func (c *checker) fieldPresence(sel *syntax.Selector, present bool) {
	x := c.field(sel, false)
	if ref, ok := x.(*ir.VarRef); ok && ref.Var.LockValue {
		c.presence(&syntax.Ident{Name: ref.Var.Name, Pos: sel.Pos}, present)
		return
	}
	f, ok := x.(*ir.FieldRef)
	if !ok || f.Type().Kind() != ir.KOptional {
		return
	}
	v, path := place(f)
	if v == nil || strings.Contains(path, "[]") || !f.Field.Fixed && (v.Param && v.Mode != "" || v.Borrowed || v.IsView) {
		return
	}
	c.setFieldPresence(fieldPlace{v, path}, present)
}
func (c *checker) setFieldPresence(key fieldPlace, present bool) {
	if c.st.fields == nil {
		c.st.fields = map[fieldPlace]bool{}
	}
	c.st.fields[key] = present
}
func (c *checker) presence(id *syntax.Ident, present bool) {
	vi := c.lookup(id.Name)
	if vi == nil || vi.v.Type.Kind() != ir.KOptional {
		return
	}
	c.activePresence(vi.v, present)
	inner := c.innerPresence(vi.v)
	c.st.known[localPresence{v: vi.v, inner: inner}] = present
	if !present && !inner {
		for link := range c.st.pairs {
			if link.absent == vi.v {
				c.st.known[localPresence{v: link.present}] = true
			}
		}
	}
}

// An impossible branch cannot exit a surrounding loop. Nested loops are
// checked independently, even inside a branch known to be unreachable.
func (c *checker) unreachableBreaks(impossible bool) func() {
	var changed []*loopCtx
	if impossible {
		for _, lc := range c.loops {
			if !lc.unreachable {
				lc.unreachable = true
				changed = append(changed, lc)
			}
		}
	}
	return func() {
		for _, lc := range changed {
			lc.unreachable = false
		}
	}
}

// A tagged branch in a value chain returns its result to the waiting parent.
func (c *checker) flowValueStmt(x ir.Expr, parent *blockReturn, pos syntax.Pos) ir.Stmt {
	if parent == nil || !parent.implicit || parent.want == ir.Void || x.Type() == ir.Void {
		return &ir.ExprStmt{X: x}
	}
	if parent.want == ir.Invalid {
		parent.want = x.Type()
	} else if !parent.explicit {
		parent.want = joinValueType(parent.want, x.Type())
	}
	c.assignable(x, parent.want, pos)
	r := &ir.Return{Label: parent.label, Value: x}
	parent.returns = append(parent.returns, r)
	parent.exits = append(parent.exits, c.st.copy())
	parent.hasValue = true
	c.st.dead = true
	return r
}

// Los hechos de antes del loop no valen en vueltas posteriores si hay escrituras.
func (c *checker) invalidateLoop(b *syntax.Block) {
	if b == nil {
		return
	}
	for _, s := range b.Stmts {
		switch s := s.(type) {
		case *syntax.DeferStmt:
			c.invalidateLoop(s.Body)
		case *syntax.SwitchExpr:
			c.invalidateLoopExpr(s)
		case *syntax.DeclStmt:
			c.invalidateLoopExpr(s.Value)
		case *syntax.ExprStmt:
			c.invalidateLoopExpr(s.X)
		case *syntax.ReturnStmt:
			c.invalidateLoopExpr(s.Value)
		case *syntax.AssignStmt:
			c.invalidateLoopExpr(s.Target)
			c.invalidateLoopExpr(s.Value)
			if id, ok := s.Target.(*syntax.Ident); ok {
				if v := c.lookup(id.Name); v != nil {
					c.invalidate(v.v)
				}
			} else {
				c.invalidateFieldRoot(s.Target)
			}
		case *syntax.MultiStmt:
			c.invalidateLoopExpr(s.Value)
			if !s.Define {
				for _, n := range tuplePatternNames(s) {
					if v := c.lookup(n.Text); v != nil {
						c.invalidate(v.v)
					}
				}
			}
		case *syntax.IfStmt:
			c.invalidateLoopExpr(s.Cond)
			c.invalidateLoop(s.Then)
			switch e := s.Else.(type) {
			case *syntax.Block:
				c.invalidateLoop(e)
			case *syntax.IfStmt:
				c.invalidateLoop(&syntax.Block{Stmts: []syntax.Stmt{e}})
			}
		case *syntax.ForStmt:
			c.invalidateLoopExpr(s.Cond)
			c.invalidateLoopExpr(s.Iter)
			c.invalidateLoop(s.Body)
		case *syntax.Block:
			c.invalidateLoop(s)
		}
	}
	if b.Rescue != nil {
		c.invalidateLoop(b.Rescue.Body)
	}
}

// Prestar el opcional completo de forma exclusiva también puede cambiar su presencia.
func (c *checker) invalidateLoopExpr(e syntax.Expr) {
	if e == nil {
		return
	}
	switch e := unparen(e).(type) {
	case *syntax.CheckedExpr:
		c.invalidateLoop(e.Body)
	case *syntax.UnsafeExpr:
		c.invalidateLoop(e.Body)
	case *syntax.IfExpr:
		c.invalidateLoop(&syntax.Block{Stmts: []syntax.Stmt{e.If}})
	case *syntax.RaiseExpr:
		c.invalidateLoopExpr(e.X)
	case *syntax.GroupLit:
		for _, f := range e.Fields {
			c.invalidateLoopExpr(f.Value)
		}
	case *syntax.BlockExpr:
		c.invalidateLoop(e.Body)
	case *syntax.SwitchExpr:
		c.invalidateLoopExpr(e.Subject)
		for _, b := range e.Branches {
			c.invalidateLoopExpr(b.Value)
			if b.Body != nil {
				c.invalidateLoop(b.Body)
			}
		}
		if e.Rescue != nil {
			c.invalidateLoop(e.Rescue.Body)
		}
	case *syntax.Call:
		var fn *ir.Func
		switch f := e.Fun.(type) {
		case *syntax.Ident:
			fn = c.funcs[f.Name]
		case *syntax.Selector:
			if f.Associated {
				if id, ok := f.X.(*syntax.Ident); ok {
					fn = c.method(c.ownerType(id.Name), f.Name, true)
				}
			} else if st := c.typeHint(f.X); st.Kind() == ir.KStruct || st.Kind() == ir.KEnum {
				fn = c.method(st, f.Name, false)
			}
		}
		if fn != nil && fn.Receiver != nil && fn.Receiver.Mode == "&" {
			if sel, ok := e.Fun.(*syntax.Selector); ok {
				c.invalidateFieldRoot(sel.X)
			}
		}
		for i, a := range e.Args {
			if fn != nil && i < len(c.slots[fn]) {
				s := c.slots[fn][i]
				if s.group == nil {
					c.invalidatePassed(a, s.vars[0])
				} else if lit, ok := unparen(a).(*syntax.GroupLit); ok {
					for _, f := range lit.Fields {
						for j, n := range s.group.Names {
							if n == f.Name {
								c.invalidatePassed(f.Value, s.vars[j])
							}
						}
					}
				} else if g, ok := c.groupBinding(a); ok {
					for j, n := range s.group.Names {
						for k, got := range g.T.Names {
							if n == got {
								c.invalidatePassedRef(g.Elems[k], s.vars[j])
							}
						}
					}
				}
			}
			c.invalidateLoopExpr(a)
		}

		c.invalidateLoopExpr(e.Fun)
	case *syntax.Binary:
		c.invalidateLoopExpr(e.X)
		c.invalidateLoopExpr(e.Y)
	case *syntax.Unary:
		c.invalidateLoopExpr(e.X)
	case *syntax.AddressExpr:
		c.invalidateLoopExpr(e.X)
	case *syntax.DerefExpr:
		c.invalidateLoopExpr(e.X)
	case *syntax.CloneExpr:
		c.invalidateLoopExpr(e.X)
	case *syntax.Selector:
		c.invalidateLoopExpr(e.X)
	case *syntax.Index:
		c.invalidateLoopExpr(e.X)
		c.invalidateLoopExpr(e.At)
	case *syntax.Ternary:
		c.invalidateLoopExpr(e.Cond)
		c.invalidateLoopExpr(e.A)
		c.invalidateLoopExpr(e.B)
	case *syntax.StringLit:
		for _, p := range e.Parts {
			c.invalidateLoopExpr(p.Expr)
		}
	case *syntax.ArrayLit:
		for _, x := range e.Elems {
			c.invalidateLoopExpr(x)
		}
	case *syntax.TupleExpr:
		for _, x := range e.Elems {
			c.invalidateLoopExpr(x)
		}
	case *syntax.StructLit:
		for _, f := range e.Fields {
			c.invalidateLoopExpr(f.Value)
		}
	case *syntax.RangeExpr:
		c.invalidateLoopExpr(e.Lo)
		c.invalidateLoopExpr(e.Hi)
	}
}
func (c *checker) invalidateFieldRoot(x syntax.Expr) {
	switch x := unparen(x).(type) {
	case *syntax.Ident:
		if v := c.lookup(x.Name); v != nil {
			c.invalidateFields(v.v, "")
		}
	case *syntax.Selector:
		c.invalidateFieldRoot(x.X)
	case *syntax.Index:
		c.invalidateFieldRoot(x.X)
	}
}
func (c *checker) invalidatePassed(a syntax.Expr, p *ir.Var) {
	if p.Mode == "&" {
		c.invalidateFieldRoot(a)
	}
	if id, ok := unparen(a).(*syntax.Ident); ok {
		if vi := c.lookup(id.Name); vi != nil {
			c.invalidatePassedRef(&ir.VarRef{Var: vi.v}, p)
		}
	} else if sel, ok := unparen(a).(*syntax.Selector); ok {
		if g, ok := c.groupBinding(sel.X); ok {
			for i, n := range g.T.Names {
				if n == sel.Name {
					c.invalidatePassedRef(g.Elems[i], p)
				}
			}
		}
	}
}
func (c *checker) invalidatePassedRef(x ir.Expr, p *ir.Var) {
	if p.Mode == "&" {
		if ref, ok := x.(*ir.VarRef); ok && ref.Var.Type == p.Type {
			if p.Type.Kind() == ir.KOptional {
				c.invalidate(ref.Var)
			} else {
				c.invalidateFields(ref.Var, "")
			}
		}
	}
}
