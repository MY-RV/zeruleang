// Package check revisa el AST (tipos, nombres, movimientos) y lo baja a la IR.
package check

import (
	"fmt"
	"maps"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

type varInfo struct {
	fixedInteger *ir.Const
	group        *ir.GroupValue
	v            *ir.Var
	pos          syntax.Pos
	fixed        bool
	used         bool
	depth        int // cuántos for la rodean
}

type scope struct {
	narrowed map[fieldPlace]*ir.Var
	parent   *scope
	vars     map[string]*varInfo
	locals   []*ir.Var
	errors   []*varInfo
}

type initialization uint8

const (
	unassigned initialization = 1 << iota
	assigned
)

type movedAt struct {
	partial      bool // solo algunos caminos movieron este lugar
	alternatives []movedAt
	copy         *ir.Transfer
	pos          syntax.Pos
	to           string
	disposable   *ir.Struct
	disposePath  string
}

func mergeMoves(a, b movedAt) movedAt {
	// A strict assignment move must remain an error on every merged path.
	if a.copy != nil && b.copy == nil {
		a, b = b, a
	}
	a.partial = a.partial || b.partial
	a.alternatives = append(append([]movedAt(nil), a.alternatives...), b)
	return a
}

// state: qué variables ya no tienen valor en este punto del flujo.
type fieldPlace struct {
	v    *ir.Var
	path string
}

type localPresence struct {
	v     *ir.Var
	inner bool
}

type pairLink struct {
	absent, present *ir.Var
}

type state struct {
	unionFields     map[fieldPlace]*ir.Var
	writtenPresence map[*ir.Var]bool // presencia establecida al asignar, para la prueba de valor/error
	scheduled       map[deferredPlace]movedAt
	taskReceipts    map[fieldPlace][]taskReceipt
	waitedReceipts  map[taskReceipt]bool
	initialization  map[*ir.Var]initialization
	fields          map[fieldPlace]bool
	cursorLoans     map[*ir.Var][]loan
	staticViews     map[*ir.Var]bool
	viewLoans       map[*ir.Var][]loan
	arrowLoans      map[*ir.Arrow][]loan
	moved           map[*ir.Var]movedAt
	known           map[localPresence]bool // presencia comprobada de una local opcional
	pairs           map[pairLink]bool      // una ausencia prueba la presencia en el otro canal
	holes           map[*ir.Var]map[string]movedAt
	dead            bool // después de return/break/continue: no se llega aquí
}

func (s *state) copy() *state {
	n := &state{moved: make(map[*ir.Var]movedAt, len(s.moved)), dead: s.dead, holes: map[*ir.Var]map[string]movedAt{}}
	n.scheduled = make(map[deferredPlace]movedAt, len(s.scheduled))
	for k, v := range s.scheduled {
		n.scheduled[k] = v
	}
	n.mergeTaskReceipts(s)
	for k, v := range s.moved {
		n.moved[k] = v
	}
	if len(s.initialization) != 0 {
		n.initialization = make(map[*ir.Var]initialization, len(s.initialization))
		for v, init := range s.initialization {
			n.initialization[v] = init
		}
	}
	n.viewLoans = map[*ir.Var][]loan{}
	for v, loans := range s.viewLoans {
		n.viewLoans[v] = append([]loan(nil), loans...)
	}
	n.cursorLoans = map[*ir.Var][]loan{}
	for v, loans := range s.cursorLoans {
		n.cursorLoans[v] = loans
	}
	n.staticViews = map[*ir.Var]bool{}
	for v, proven := range s.staticViews {
		n.staticViews[v] = proven
	}
	n.arrowLoans = map[*ir.Arrow][]loan{}
	for a, loans := range s.arrowLoans {
		n.arrowLoans[a] = loans
	}
	n.unionFields = maps.Clone(s.unionFields)
	n.writtenPresence = maps.Clone(s.writtenPresence)
	n.fields = map[fieldPlace]bool{}
	for k, v := range s.fields {
		n.fields[k] = v
	}
	n.known = map[localPresence]bool{}
	n.pairs = map[pairLink]bool{}
	for k, v := range s.known {
		n.known[k] = v
	}
	for k, v := range s.pairs {
		n.pairs[k] = v
	}
	for v, hs := range s.holes {
		n.holes[v] = map[string]movedAt{}
		for path, m := range hs {
			n.holes[v][path] = m
		}
	}
	return n
}

// merge une caminos: una variable movida en cualquiera queda movida.
func merge(ss ...*state) *state {
	out := &state{fields: map[fieldPlace]bool{}, staticViews: map[*ir.Var]bool{}, cursorLoans: map[*ir.Var][]loan{}, viewLoans: map[*ir.Var][]loan{}, arrowLoans: map[*ir.Arrow][]loan{}, moved: map[*ir.Var]movedAt{}, holes: map[*ir.Var]map[string]movedAt{}, known: map[localPresence]bool{}, pairs: map[pairLink]bool{}, dead: true}
	for _, s := range ss {
		if s.dead {
			continue
		}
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
			out.unionFields = maps.Clone(s.unionFields)
			out.writtenPresence = maps.Clone(s.writtenPresence)
			for k, v := range s.fields {
				out.fields[k] = v
			}
			for v, proven := range s.staticViews {
				out.staticViews[v] = proven
			}
			for k, v := range s.known {
				out.known[k] = v
			}
			for k, v := range s.pairs {
				out.pairs[k] = v
			}
		} else {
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
			for v := range out.staticViews {
				if !s.staticViews[v] {
					delete(out.staticViews, v)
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
		for v, loans := range s.viewLoans {
			for _, l := range loans {
				found := false
				for _, old := range out.viewLoans[v] {
					found = found || old == l
				}
				if !found {
					out.viewLoans[v] = append(out.viewLoans[v], l)
				}
			}
		}
		for v, loans := range s.cursorLoans {
			for _, l := range loans {
				found := false
				for _, old := range out.cursorLoans[v] {
					found = found || old == l
				}
				if !found {
					out.cursorLoans[v] = append(out.cursorLoans[v], l)
				}
			}
		}
		for a, loans := range s.arrowLoans {
			out.arrowLoans[a] = loans
		}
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
	out.scheduled = map[deferredPlace]movedAt{}
	for _, s := range ss {
		if s.dead {
			continue
		}
		for key, use := range s.scheduled {
			prior, ok := out.scheduled[key]
			if !ok || use.to != "" {
				use.partial = use.partial || prior.partial
				out.scheduled[key] = use
			}
		}
	}
	for key, use := range out.scheduled {
		if use.to == "" {
			continue
		}
		for _, branch := range ss {
			if !branch.dead && branch.scheduled[key].to == "" {
				use.partial = true
			}
		}
		out.scheduled[key] = use
	}

	return out
}

func (c *checker) invalidate(v *ir.Var) {
	for _, frame := range c.failureFrames {
		invalidateState(frame, v)
	}
	invalidateState(c.st, v)
}

func (c *checker) markInitialized(v *ir.Var) {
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
func (s *state) invalidateUnionFields(v *ir.Var, path string) {
	for k := range s.unionFields {
		if k.v == v && overlap(k.path, path) {
			delete(s.unionFields, k)
		}
	}
}

func (c *checker) invalidateFields(v *ir.Var, path string) {
	c.st.invalidateUnionFields(v, path)
	for k := range c.st.fields {
		if k.v == v {
			delete(c.st.fields, k)
		}
	}
	for _, frame := range c.failureFrames {
		frame.invalidateUnionFields(v, path)
		for k := range frame.fields {
			if k.v == v {
				delete(frame.fields, k)
			}
		}
	}
}
func invalidateState(s *state, v *ir.Var) {
	s.invalidateUnionFields(v, "")
	delete(s.writtenPresence, v)
	delete(s.known, localPresence{v: v})
	delete(s.known, localPresence{v: v, inner: true})
	for k := range s.fields {
		if k.v == v {
			delete(s.fields, k)
		}
	}
	for link := range s.pairs {
		if link.absent == v || link.present == v {
			delete(s.pairs, link)
		}
	}
}

type loopCtx struct {
	unreachable  bool
	result       *blockReturn
	cursorLoans  []loan
	lexicalDepth int
	out          *ir.Loop
	label        string
	depth        int
	breaks       []*state
	conts        []*state
	borrowed     *ir.Var
	borrowedPath string
	scope        *scope
}

type loan struct {
	copyAt     viewCopySite
	v          *ir.Var
	path, mode string
}

type checker struct {
	deferringCall      *syntax.Call
	autoCleanups       map[cleanupSite]bool
	rustTypes          map[string]*ir.Struct
	clonedParams       map[clonedParameter]bool
	cloneOwner         *ir.Func
	variadicRefs       *variadicReferences
	concreteTypes      map[string]ir.Type
	ruleB              bool
	cursorExprLoans    map[ir.Expr][]loan
	logicalFacts       map[*syntax.Binary]optionalFacts
	refDeclaration     *syntax.Call
	refPrelude         []ir.Stmt
	locks              []*ir.SharedAccess
	unsafeLevel        syntax.UnsafeLevel
	yieldElem          ir.Type
	constants          map[string]*ir.Constant
	constantDecls      map[*ir.Constant]*constantInfo
	taskPositions      map[ir.Expr]syntax.Pos
	taskReturns        map[*ir.Func][]ir.Expr
	blockTasks         map[ir.Expr][]ir.Expr
	stringableUses     map[stringableUse]bool
	taskReturn         *blockReturn
	taskReceiptWaits   map[taskReceipt]bool
	waitedTaskParams   map[*ir.Func]map[int]bool
	taskEffectsChanged bool
	arrow              *captureContext
	ownArrow           bool
	closures           map[*ir.Var][]*ir.Arrow
	closureBindings    map[*ir.Var][]ir.Expr
	escaping           map[string]bool
	deferViews         map[*ir.Var]bool
	deferredMut        map[string]map[*ir.Var]bool
	deferReturns       []*blockReturn
	deferLoops         []int
	varIterations      map[*ir.Var]*loopCtx
	failureFrames      []*state
	blockScopes        []string
	deferred           map[*ir.Var]map[string]bool
	varScopes          map[*ir.Var]string
	deferDepth         int
	defaultHelpers     map[defaultHelperKey]*ir.Func
	aliasActive        map[string]bool
	reserved           map[string]bool
	aliases            map[string]*groupAlias
	slots              map[*ir.Func][]paramSlot
	blockReturn        *blockReturn
	serial             int
	defaultActive      map[syntax.Expr]bool
	entry              *ir.Func
	module             *ir.Module
	imports            map[string]bool
	methods            map[ir.Type]map[string]*ir.Func
	loans              []loan
	viewCopies         map[viewCopySite]bool
	viewScopeExits     map[string]liveViews
	liveViewAfter      liveViews
	liveViewReads      liveViews
	liveViewLoop       *viewLoop
	viewNames          map[*ir.Var]string
	structs            map[string]*ir.Struct
	enums              map[string]*ir.Enum
	errs               []syntax.Error
	funcs              map[string]*ir.Func
	fpos               map[string]syntax.Pos
	scope              *scope
	fn                 *ir.Func
	st                 *state
	loops              []*loopCtx
	depth              map[*ir.Var]int
	conformanceActive  map[conformanceKey]bool
	methodAmbiguities  map[methodKey]bool
	pendingBounds      []typeBounds
	interfaces         map[string]*ir.Interface
	errorType          *ir.Interface
	unionTypes         map[string]*ir.Union
	concreteChanged    bool
	returnViews        []returnedBorrow
	viewExprs          map[syntax.Expr]bool
	visibleActive      map[ir.Type]bool
	headers            bool
	pending            []constraintCheck
	typeParams         map[string]*ir.TypeParam
	extensions         map[ir.Type]map[string]*ir.Func
}

// Check revisa un programa de un archivo.
func Check(f *syntax.File) (*ir.Program, []syntax.Error) { return CheckProgram([]*syntax.File{f}) }

func (c *checker) warnf(p syntax.Pos, f string, a ...any) {
	c.errs = append(c.errs, syntax.Error{Severity: syntax.Warning, File: c.module.Path, Pos: p, Msg: fmt.Sprintf(f, a...)})
}
func (c *checker) errf(p syntax.Pos, f string, a ...any) {
	c.errs = append(c.errs, syntax.Error{File: c.module.Path, Pos: p, Msg: fmt.Sprintf(f, a...)})
}

func (c *checker) funcBody(fn *ir.Func, d *syntax.FuncDecl) {
	c.fn, c.cloneOwner = fn, fn
	fn.Label = d.Label
	delete(c.taskReturns, fn)
	c.taskReceiptWaits = map[taskReceipt]bool{}
	c.returnViews, c.viewExprs = nil, nil
	c.unsafeLevel = ""
	c.yieldElem = nil
	c.arrow = nil
	c.ownArrow = false
	c.closures = map[*ir.Var][]*ir.Arrow{}
	c.closureBindings = map[*ir.Var][]ir.Expr{}
	c.typeParams = c.functionTypes(fn)
	c.escaping = c.arrowEscapes(d.Body)
	c.scope = &scope{vars: map[string]*varInfo{}}
	c.st = &state{moved: map[*ir.Var]movedAt{}, known: map[localPresence]bool{}, pairs: map[pairLink]bool{}, holes: map[*ir.Var]map[string]movedAt{}}
	c.cursorExprLoans = map[ir.Expr][]loan{}
	c.logicalFacts = nil
	c.st.cursorLoans = map[*ir.Var][]loan{}
	c.st.viewLoans = map[*ir.Var][]loan{}
	c.st.arrowLoans = map[*ir.Arrow][]loan{}
	c.loops = nil
	c.loans = nil
	c.viewScopeExits = map[string]liveViews{}
	c.liveViewAfter, c.liveViewReads = nil, nil
	c.liveViewLoop = nil
	c.viewNames = map[*ir.Var]string{}
	if fn.Receiver != nil {
		c.scope.vars["this"] = &varInfo{v: fn.Receiver, pos: d.Pos, fixed: fn.Receiver.Mode == ""}
		c.depth[fn.Receiver] = 0
	}
	c.blockReturn = nil
	c.blockScopes = nil
	c.deferred = map[*ir.Var]map[string]bool{}
	c.varScopes = map[*ir.Var]string{}
	c.deferDepth = 0
	c.failureFrames = nil
	c.deferViews = map[*ir.Var]bool{}
	c.deferredMut = map[string]map[*ir.Var]bool{}
	c.deferReturns = nil
	c.deferLoops = nil
	c.varIterations = map[*ir.Var]*loopCtx{}
	c.bindParams(fn, d)
	defer c.warnUnusedErrors()

	if t, ok := fn.Ret.(*ir.Yield); ok && generatorSyntax(d.Body) {
		g := c.generator(d.Body, t, d.Pos)
		g = c.cursorReturn(g, d.Pos)
		fn.Body = &ir.Block{Stmts: []ir.Stmt{&ir.Return{Value: g}}}
		return
	}
	fn.Body = c.block(d.Body)
	c.finishTaskParams(fn)
	c.checkCleanup(nil)
	c.finishReturnedViews(fn)
	if fn.Ret != ir.Void && fn.Ret != ir.Invalid && !c.st.dead {
		c.errf(d.Body.End, "falta return: %s() debe devolver %s en todos los caminos", fn.Name, fn.Ret)
	}
}

func (c *checker) lookup(name string) *varInfo {
	for s := c.scope; s != nil; s = s.parent {
		if v, ok := s.vars[name]; ok {
			return v
		}
	}
	return nil
}

// declare registra una variable. Sin shadowing: el nombre no puede existir en ningún
// scope de arriba ni en el módulo. Excepción: _nombre es re-inicializable.
func (c *checker) declare(name string, pos syntax.Pos, t ir.Type, fixed bool) *ir.Var {
	v := &ir.Var{Name: name, Type: t}
	if name == "_" {
		c.recordCleanup(t, pos)
		return v
	}
	_, primitive := ir.Lookup(name)
	switch old := c.lookup(name); {
	case c.imports[name]:
		c.errf(pos, "%s ya existe: es un import; renómbralo con as", name)
	case old != nil && c.scope.vars[name] == old && old.fixed && strings.HasPrefix(name, "_"):
		c.errf(pos, "%s es fija (!); usa otro nombre", name)
	case old != nil && strings.HasPrefix(name, "_") && c.scope.vars[name] != old:
		c.errf(pos, "%s ya existe en un bloque exterior (línea %d); usa otro nombre", name, old.pos.Line)
	case old != nil && !strings.HasPrefix(name, "_"):
		c.errf(pos, "%s ya existe (línea %d); zerulean no permite redeclarar ni tapar nombres: usa otro, o _%s si es re-inicializable", name, old.pos.Line, name)
	case c.constants[name] != nil:
		c.errf(pos, "%s ya existe: es una constante; usa otro nombre", name)
	case c.funcs[name] != nil:
		c.errf(pos, "%s ya existe: es una función (línea %d)", name, c.fpos[name].Line)
	case c.interfaces[name] != nil:
		c.errf(pos, "%s ya existe: es una interface", name)
	case c.aliases[name] != nil:
		c.errf(pos, "%s ya existe: es una forma de space", name)
	case c.enums[name] != nil:
		c.errf(pos, "%s ya existe: es un enum", name)
	case c.structs[name] != nil:
		c.errf(pos, "%s ya existe: es un struct", name)
	case name == "this":
		c.errf(pos, "this está reservado para el receptor de un método")
	case prelude[name] || primitive:
		c.errf(pos, "%s es del preludio; usa otro nombre", name)
	}
	info := &varInfo{v: v, pos: pos, fixed: fixed, depth: len(c.loops)}
	c.scope.vars[name] = info
	if name == "_err" {
		c.scope.errors = append(c.scope.errors, info)
	}
	c.scope.locals = append(c.scope.locals, v)
	c.depth[v] = len(c.loops)
	if len(c.blockScopes) > 0 {
		c.varScopes[v] = c.blockScopes[len(c.blockScopes)-1]
	}
	return v
}

func (c *checker) push() { c.scope = &scope{parent: c.scope, vars: map[string]*varInfo{}} }
func (c *checker) warnUnusedErrors() {
	for _, vi := range c.scope.errors {
		if !vi.used {
			c.warnf(vi.pos, "%s no se usa; usa _ para descartar el valor", vi.v.Name)
		}
	}
}
func (c *checker) pop() {
	c.warnUnusedErrors()
	c.checkCleanup(c.scope.parent)
	for _, v := range c.scope.locals {
		delete(c.st.writtenPresence, v)
		delete(c.st.initialization, v)
		delete(c.st.staticViews, v)
		delete(c.st.cursorLoans, v)
		delete(c.st.viewLoans, v)
	}
	for _, v := range c.scope.vars {
		delete(c.st.staticViews, v.v)
		delete(c.st.cursorLoans, v.v)
		delete(c.st.viewLoans, v.v)
	}
	c.scope = c.scope.parent
}

func (c *checker) checkCleanup(until *scope) {
	if c.st.dead {
		return
	}
	for s := c.scope; s != nil && s != until; s = s.parent {
		for _, info := range s.vars {
			if c.arrow != nil && c.arrow.outer[info.v] {
				continue
			}
			c.recordLocalCleanup(info.v, info.pos, true)
			for _, move := range c.st.holes[info.v] {
				c.checkCleanupMove(move)
			}
		}
	}
}

func (c *checker) checkCleanupMove(move movedAt) {
	if st := move.disposable; st != nil {
		// A whole-value use includes the cleanup that runs when an owner leaves.
		msg := fmt.Sprintf("no se mueve un campo de %s con [dispose] sin reponerlo; repón el campo o usa clone", st.Name)
		for _, err := range c.errs {
			if err.Pos == move.pos && err.Msg == msg {
				return
			}
		}
		c.errf(move.pos, "%s", msg)
	}
	for _, alt := range move.alternatives {
		c.checkCleanupMove(alt)
	}
}

// use: leer una variable que ya se movió es error.
func (c *checker) use(vi *varInfo, p syntax.Pos) {
	c.capture(vi.v, "")
	c.useRoot(vi, p)
	c.usePath(vi.v, "", p)
}

func (c *checker) useRoot(vi *varInfo, p syntax.Pos) {
	vi.used = true
	if actual := c.lookup(vi.v.Name); actual != nil && actual.v == vi.v {
		actual.used = true
	}
	if c.st.initialization[vi.v]&unassigned != 0 && !c.st.dead {
		c.errf(p, "%s puede no tener valor; asígnale uno antes de leerla", vi.v.Name)
	}
	if m, ok := c.st.moved[vi.v]; ok && !c.st.dead {
		if m.copy != nil {
			c.cloneTransfer(m, vi.v.Name, p)
			delete(c.st.moved, vi.v)
			return
		}
		dest := "a " + m.to
		if m.to == "return" {
			dest = "con return"
		}
		c.errf(p, "%s ya no tiene valor: se movió %s (línea %d). Usa clone %s si necesitas una copia", vi.v.Name, dest, m.pos.Line, vi.v.Name)
		delete(c.st.moved, vi.v)
	}
}

// consumeCall permits a later use to turn this ownership transfer into a copy.
func (c *checker) consumeCall(x ir.Expr, to string, p syntax.Pos) ir.Expr {
	old := c.ruleB
	_, key := x.Type().(*ir.Ref)
	c.ruleB = !key
	defer func() { c.ruleB = old }()
	return c.consume(x, to, p)
}
func (c *checker) cloneTransfer(m movedAt, name string, p syntax.Pos) {
	for _, other := range m.alternatives {
		if other.copy != nil {
			c.cloneTransfer(other, name, p)
		}
	}
	if m.copy.Clone {
		return
	}
	m.copy.Clone = true
	c.warnf(m.pos, "%s se clona en la línea %d porque se usa después (línea %d). Usa clone %s para pedir la copia explícitamente", name, m.pos.Line, p.Line, name)
}
func copyAdvice(t ir.Type) string {
	if t.Kind() == ir.KAsync || t.Kind() == ir.KRef {
		return "Usa ref para pedir otra referencia explícitamente"
	}
	return "Usa clone para pedir la copia explícitamente"
}

func (c *checker) implicitCopy(x ir.Expr, p syntax.Pos, reason string) ir.Expr {
	name := "el valor"
	if v, path := place(x); v != nil {
		name = v.Name
		if path != "" {
			name += "." + path
		}
	}
	c.warnf(p, "%s se clona porque %s. %s", name, reason, copyAdvice(x.Type()))
	return &ir.Clone{X: x}
}

// consume: guardar o devolver una variable dueña la mueve (x := y mueve).
func (c *checker) consume(x ir.Expr, to string, p syntax.Pos) ir.Expr {
	if len(c.cursorDeps(x)) > 0 {
		c.errf(p, "el iterador conserva un préstamo y no puede entregarlo a %s; consúmelo dentro de su scope", to)
		return x
	}
	return c.consumeValue(x, to, p)
}

func (c *checker) consumeValue(x ir.Expr, to string, p syntax.Pos) ir.Expr {
	fixed := ir.IsFixedArray(x.Type())
	if fixed {
		old := c.ruleB
		c.ruleB = false
		defer func() { c.ruleB = old }()
	}
	if _, ok := x.(*ir.SharedAccess); ok {
		if fixed {
			c.errf(p, "el array fijo pertenece a un préstamo; usa clone para copiarlo")
			return x
		}
		if _, key := x.Type().(*ir.Ref); key && to != "la tarea" {
			c.errf(p, "para otra llave escribe ref(%s)", sharedName(x))
		}
		return &ir.Clone{X: x}
	}
	if _, ok := x.Type().(*ir.Ref); ok {
		switch x.(type) {
		case *ir.RefNew, *ir.Call, *ir.Invoke, *ir.Clone:
			// A returned or materialized key is already a value of its own.
		default:
			if to != "la tarea" {
				c.errf(p, "para otra llave escribe ref(%s)", sharedName(x))
			}
		}
	}
	if to != "local arrow" && to != "el ternario" && to != "el bloque" {
		c.escapeClosure(x, p)
	}
	switch x := x.(type) {
	case *ir.UnionConvert:
		x.X = c.consume(x.X, to, p)
		return x
	case *ir.UnionValue:
		if x.X != nil {
			x.X = c.consume(x.X, to, p)
		}
		return x
	case *ir.InterfaceValue:
		x.X = c.consume(x.X, to, p)
		return x
	case *ir.Some:
		x.X = c.consume(x.X, to, p)
		return x
	case *ir.GroupValue:
		if x.Prepared {
			return x
		}
		x.Prepared = true
		for i, elem := range x.Elems {
			x.Elems[i] = c.consume(elem, to, p)
		}
		return x
	case *ir.TupleValue:
		if x.Prepared {
			return x
		}
		x.Prepared = true
		for i, elem := range x.Elems {
			x.Elems[i] = c.consume(elem, to, p)
		}
		return x
	}
	v, path := place(x)
	// A case still copies when its Rust enum implements Drop and therefore
	// cannot derive Copy. An explicit dispose is always a strict take.
	if en, ok := x.Type().(*ir.Enum); ok && en.Disposable && v != nil && to != "dispose()" {
		return &ir.Clone{X: x}
	}
	field := structField(x)
	optional := field != nil && field.Field.Optional
	if x.Type() == ir.Invalid || ir.IsCopy(x.Type()) && !optional {
		return x
	}
	if unwrapped, ok := x.(*ir.Unwrap); ok && field == nil && ir.IsCopy(unwrapped.X.Type()) {
		return x
	}
	borrowed := v != nil && (v.Borrowed || v.Param && v.Mode != "*") || exclusiveResult(x) != nil
	if fixed {
		view, _ := c.viewOf(x)
		if borrowed || indexed(x) || view != nil || v != nil && (v.IsView || c.deferViews[v]) {
			c.errf(p, "no se puede mover el array fijo desde un préstamo o elemento de array; usa clone para copiarlo")
			return x
		}
	}
	if strings.HasPrefix(to, "el campo ") {
		if view, _ := c.viewOf(x); view != nil || v != nil && (v.Borrowed || v.Param && v.Mode != "*") {
			return c.implicitCopy(x, p, "las vistas guardadas en campos necesitan un dueño")
		}
	}
	if extendedViewType(x.Type()) {
		borrowed := false
		switch value := x.(type) {
		case *ir.Call:
			borrowed = value.Func.ReturnBorrow != nil
		case *ir.Invoke:
			borrowed = value.T.ReturnBorrow != nil
		case *ir.VarRef:
			borrowed = value.Var.IsView
		}
		if borrowed {
			if !ir.IsCloneable(x.Type()) {
				c.errf(p, "el resultado prestado no puede clonarse; conserva su origen hasta el último uso")
				return x
			}
			return c.implicitCopy(x, p, to+" necesita un valor propio")
		}
	}
	if c.ruleB && indexed(x) && ir.IsOwned(x.Type()) {
		c.errf(p, "el elemento sigue en el arreglo; usa clone o quítalo del arreglo")
		return x
	}
	if v == nil {
		return x
	}
	if c.ruleB && field != nil && (borrowed || optionalField(x)) {
		c.errf(p, "no se puede entregar el campo %s; usa clone para conservar el struct", field.Field.Name)
		return x
	}
	if c.ruleB && path == "" && v.Mode == "" && (borrowed || v.IsView && !v.MutableView) && ir.IsCloneable(x.Type()) {
		// Ownership at the callee requires a copy of this read-only input.
		// Record the transfer so a subsequent use produces the usual warning.
		transfer := &ir.Transfer{X: x}
		m := movedAt{pos: p, to: to, copy: transfer}
		c.st.moved[v] = m
		for _, frame := range c.failureFrames {
			frame.moved[v] = m
		}
		return transfer
	}
	if v.IsView {
		return &ir.Clone{X: x}
	}
	if c.deferViews[v] && to != "dispose()" {
		return &ir.Clone{X: x}
	}

	if borrowed || indexed(x) || optionalField(x) && !fixed {
		if !ir.IsCloneable(x.Type()) {
			c.errf(p, "todavía no: copiar una función desde un préstamo; entrega el valor con * en la firma o usa su dueño directamente")
			return x
		}
		_, directIndex := x.(*ir.Index)
		if _, unwrapped := x.(*ir.Unwrap); !unwrapped && ((ir.IsText(x.Type()) || x.Type().Kind() == ir.KArray) && path == "" || x.Type().Kind() == ir.KArray && directIndex) {
			return x
		}
		c.checkLoans(v, path, "", p)
		if path != "" && borrowed {
			return c.implicitCopy(x, p, "el campo pertenece a un struct prestado")
		}
		return &ir.Clone{X: x}
	}
	if to == "dispose()" && c.pendingDisposeUse(fieldPlace{v, path}) {
		c.errf(p, "%s tiene un defer pendiente; usa dispose() después de esa limpieza", v.Name)
		return x
	}
	if to != "dispose()" && len(c.deferred[v]) > 0 && c.deferDepth == 0 {
		c.errf(p, "%s tiene un defer pendiente; usa clone %s", v.Name, v.Name)
		return x
	}
	if c.borrowedPath(v, path) {
		if c.ruleB && field == nil && ir.IsCloneable(x.Type()) {
			transfer := &ir.Transfer{X: x}
			c.cloneTransfer(movedAt{pos: p, copy: transfer}, v.Name, p)
			return transfer
		}
		c.errf(p, "%s tiene un préstamo activo; usa clone %s", v.Name, v.Name)
		return x
	}
	if c.ruleB && field == nil && ir.IsCloneable(x.Type()) && c.hasReadLoan(v, path) {
		c.checkLoans(v, path, "", p)
		transfer := &ir.Transfer{X: x}
		c.cloneTransfer(movedAt{pos: p, copy: transfer}, v.Name, p)
		return transfer
	}
	c.useRoot(&varInfo{v: v}, p)
	c.usePath(v, path, p)
	c.releaseReturnedViews(v, path)
	c.checkLoans(v, path, "*", p)
	c.capturePlace(x, "*")
	var transfer *ir.Transfer
	if c.ruleB && field == nil && ir.IsCloneable(x.Type()) {
		transfer = &ir.Transfer{X: x}
	}
	if path == "" {
		c.st.moved[v] = movedAt{pos: p, to: to, copy: transfer}
		if transfer == nil {
			c.invalidate(v)
		}
		for _, frame := range c.failureFrames {
			frame.moved[v] = c.st.moved[v]
		}
	} else {
		disposable, disposePath := disposableParent(x)
		if field != nil {
			field.Take = true
			field.NeedsSlot = disposable != nil || to == "dispose()" && c.deferDepth != 0
		}
		if c.st.holes == nil {
			c.st.holes = map[*ir.Var]map[string]movedAt{}
		}
		if c.st.holes[v] == nil {
			c.st.holes[v] = map[string]movedAt{}
		}
		c.st.holes[v][path] = movedAt{pos: p, to: to, copy: transfer, disposable: disposable, disposePath: disposePath}
		for _, frame := range c.failureFrames {
			if frame.holes[v] == nil {
				frame.holes[v] = map[string]movedAt{}
			}
			frame.holes[v][path] = c.st.holes[v][path]
		}
	}
	if transfer != nil {
		return transfer
	}
	return x
}

func (c *checker) borrowed(v *ir.Var) bool { return c.borrowedPath(v, "") }

func (c *checker) borrowedPath(v *ir.Var, path string) bool {
	for _, loop := range c.loops {
		if loop.borrowed == v && overlap(loop.borrowedPath, path) {
			return true
		}
	}
	return false
}

func root(x ir.Expr) *ir.Var { v, _ := place(x); return v }

func structField(x ir.Expr) *ir.FieldRef {
	if u, ok := x.(*ir.Unwrap); ok {
		x = u.X
	}
	if f, ok := x.(*ir.FieldRef); ok && f.X.Type().Kind() == ir.KStruct {
		return f
	}
	return nil
}

func indexed(x ir.Expr) bool {
	switch x := x.(type) {
	case *ir.Index:
		return true
	case *ir.FieldRef:
		return indexed(x.X)
	case *ir.Unwrap:
		return indexed(x.X)
	}
	return false
}

func (c *checker) usePlace(x ir.Expr, p syntax.Pos) {
	if v := root(x); v != nil {
		c.useRoot(&varInfo{v: v}, p)
	}
}

func (c *checker) hold(x ir.Expr) func() {
	n := len(c.loans)
	c.borrowExpr(x)
	return func() { c.loans = c.loans[:n] }
}

func valueOrError(f *ir.Func) bool {
	if !pairType(f.Ret) {
		return false
	}
	count, valid := 0, true
	ir.Walk(f.Body, func(node any) bool {
		switch v := node.(type) {
		case *ir.Arrow, *ir.Task, *ir.Generator:
			return false
		case *ir.Return:
			if v.Label == "" {
				count++
				valid = valid && verifiedPair(v.Value)
			}
		}
		return true
	})
	return valid && count > 0
}

func pairType(t ir.Type) bool {
	tuple, ok := t.(*ir.Tuple)
	if !ok || len(tuple.Elems) != 2 || tuple.Elems[0].Kind() != ir.KOptional {
		return false
	}
	err, ok := tuple.Elems[1].(*ir.Optional)
	return ok && ir.IsError(err.Elem)
}

func verifiedPair(x ir.Expr) bool {
	switch x := x.(type) {
	case *ir.ResultOpen:
		return pairType(x.Type())
	case *ir.BlockExpr:
		return x.ValueOrError
	case *ir.Switch:
		return x.ValueOrError
	case *ir.EnumLookup:
		return true
	case *ir.Call:
		return x.Func.ValueOrError
	case *ir.TupleValue:
		if x.ValueOrError {
			return true
		}
		if len(x.Elems) != 2 {
			return false
		}
		_, n0 := x.Elems[0].(*ir.Nil)
		_, n1 := x.Elems[1].(*ir.Nil)
		_, v0 := x.Elems[0].(*ir.Some)
		_, v1 := x.Elems[1].(*ir.Some)
		return n0 && v1 || v0 && n1
	}
	return false
}

// Los campos de un payload opcional se leen como vistas; mover exige extraer el payload completo.
func optionalField(x ir.Expr) bool {
	switch x := x.(type) {
	case *ir.FieldRef:
		if _, ok := x.X.(*ir.Unwrap); ok {
			return true
		}
		return optionalField(x.X)
	case *ir.Index:
		return optionalField(x.X)
	}
	return false
}

func disposableParent(x ir.Expr) (*ir.Struct, string) {
	switch x := x.(type) {
	case *ir.FieldRef:
		if st, ok := x.X.Type().(*ir.Struct); ok {
			base := st
			if base.Base != nil {
				base = base.Base
			}
			if base.Protocols["[dispose]"] != nil {
				_, path := place(x.X)
				return base, path
			}
		}
		return disposableParent(x.X)
	case *ir.Index:
		return disposableParent(x.X)
	case *ir.Unwrap:
		return disposableParent(x.X)
	}
	return nil, ""
}

func (c *checker) checkCleanupReplacement(move movedAt, path string) {
	if move.disposable != nil && (path == "" || path == move.disposePath || strings.HasPrefix(move.disposePath, path+".")) {
		c.checkCleanupMove(move)
		return
	}
	for _, alt := range move.alternatives {
		c.checkCleanupReplacement(alt, path)
	}
}

func (c *checker) hasReadLoan(v *ir.Var, path string) bool {
	read := func(ls []loan) bool {
		for _, l := range ls {
			if l.v == v && overlap(l.path, path) && l.mode == "" {
				return true
			}
		}
		return false
	}
	if read(c.loans) {
		return true
	}
	for view, ls := range c.st.viewLoans {
		if c.viewLive(view) && read(ls) {
			return true
		}
	}
	for _, ls := range c.st.cursorLoans {
		if read(ls) {
			return true
		}
	}
	for _, ls := range c.st.arrowLoans {
		if read(ls) {
			return true
		}
	}
	return false
}
