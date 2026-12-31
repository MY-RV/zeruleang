package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

// El control de flujo y las limpiezas también se aíslan al evaluar un default.
type bodyContext struct {
	writeTarget   syntax.Expr
	scope         *scope
	cleanupBlock  *ir.Block
	st            *flowState
	loops         []*loopCtx
	loans         []loan
	blockReturn   *blockReturn
	blockScopes   []string
	failureFrames []*flowState
	unsafeFrame   *unsafeFrame
	deferred      map[*ir.Var]map[string]bool
	deferredMut   map[string]map[*ir.Var]bool
	deferViews    map[*ir.Var]bool
	deferWrites   map[*ir.Var]bool
	varScopes     map[*ir.Var]string
	varIterations map[*ir.Var]*loopCtx
	deferDepth    int
	deferReturns  []*blockReturn
	deferLoops    []int
}

func newBodyContext(scope *scope, st *flowState) bodyContext {
	return bodyContext{
		scope:         scope,
		st:            st,
		deferred:      map[*ir.Var]map[string]bool{},
		deferredMut:   map[string]map[*ir.Var]bool{},
		deferViews:    map[*ir.Var]bool{},
		varScopes:     map[*ir.Var]string{},
		varIterations: map[*ir.Var]*loopCtx{},
	}
}

type functionContext struct {
	containers *containerViews
	bodyContext
	fn               *ir.Func
	cloneOwner       *ir.Func
	depth            map[*ir.Var]int
	arrow            *captureContext
	ownArrow         bool
	escaping         map[string]bool
	taskReturn       *blockReturn
	blockingThread   bool // main y el cuerpo de thread tienen un hilo propio
	taskReceiptWaits map[taskReceipt]bool
	yieldElem        ir.Type
	locks            []*ir.Global
	ports            []*ir.LockTarget
	activeLock       *lockScope
	lockAddressField syntax.Expr
	closures         map[*ir.Var][]*ir.Arrow
	closureBindings  map[*ir.Var][]ir.Expr
	ownerExprLoans   map[ir.Expr][]loan
	logicalFacts     map[*syntax.Binary]optionalFacts
	viewScopeExits   map[string]liveViews
	liveViewAfter    liveViews
	liveViewReads    liveViews
	liveViewLoop     *viewLoop
	viewNames        map[*ir.Var]string
	returnViews      []returnedBorrow
	viewExprs        map[syntax.Expr]bool
}

func (c *checker) funcBody(fn *ir.Func, d *syntax.FuncDecl) {
	if c.editor != nil && c.editor.signatures[d] != fn {
		editor := c.editor
		c.editor = nil
		defer func() { c.editor = editor }()
	}
	c.exprPositions = make(map[ir.Expr]syntax.Pos)
	fn.Label = d.Label
	delete(c.taskReturns, fn)
	c.fn = fn
	c.typeParams = c.functionTypes(fn)
	// El análisis de escapes resuelve tipos antes de sustituir el ámbito.
	// Adelantar el cambio altera los diagnósticos de nombres reservados.
	escaping := c.arrowEscapes(d.Body)
	c.functionContext = functionContext{
		bodyContext:      newBodyContext(&scope{vars: map[string]*varInfo{}}, newFlowState()),
		fn:               fn,
		blockingThread:   fn == c.entry,
		escaping:         escaping,
		cloneOwner:       fn,
		containers:       &containerViews{},
		depth:            c.depth,
		taskReceiptWaits: map[taskReceipt]bool{},
		closures:         map[*ir.Var][]*ir.Arrow{},
		closureBindings:  map[*ir.Var][]ir.Expr{},
		ownerExprLoans:   map[ir.Expr][]loan{},
		viewScopeExits:   map[string]liveViews{},
		viewNames:        map[*ir.Var]string{},
	}
	if fn.Receiver != nil {
		c.scope.vars["this"] = &varInfo{v: fn.Receiver, pos: d.Pos, fixed: fn.Receiver.Mode == ""}
		c.depth[fn.Receiver] = 0
	}
	c.bindParams(fn, d)
	for _, v := range fn.Params {
		if v.Type == ir.ActiveLock {
			c.st.manual[v] = activeState{status: held}
			c.st.tokenLoans[v] = []loan{{v: v}}
		}
	}
	defer c.warnUnusedErrors()
	defer func() { c.finishContainers(fn.Body) }()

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
	if fn.Name == "[clone]" && fn.ReturnBorrow != nil {
		for _, ret := range c.returnViews {
			if ret.view != nil {
				c.errf(ret.pos, "[clone] must return an owned value; construct another value instead of returning a borrow")
			}
		}
	}
	if fn.Ret != ir.Void && fn.Ret != ir.Invalid && !c.st.dead {
		c.errf(d.Body.End, "missing return: %s() must return %s on every path", fn.Name, fn.Ret)
	}
}

// Las capturas heredan los nombres, las vistas y los bloques unsafe. Cada cuerpo
// tiene sus propias salidas, limpiezas y préstamos temporales.
func (c *checker) captureChecker() *checker {
	visible := map[*ir.Var]bool{}
	for s := c.scope; s != nil; s = s.parent {
		for _, info := range s.vars {
			visible[info.v] = true
		}
	}
	inner := *c
	inner.functionContext = functionContext{
		bodyContext:     newBodyContext(c.scope, c.st.copyForCapture()),
		arrow:           &captureContext{outer: visible},
		ports:           c.ports,
		cloneOwner:      c.cloneOwner,
		containers:      c.containers,
		closures:        c.closures,
		closureBindings: c.closureBindings,
		ownerExprLoans:  c.ownerExprLoans,
		logicalFacts:    c.logicalFacts,
		viewScopeExits:  c.viewScopeExits,
		liveViewAfter:   c.liveViewAfter,
		liveViewReads:   c.liveViewReads,
		liveViewLoop:    c.liveViewLoop,
		viewNames:       c.viewNames,
		returnViews:     c.returnViews,
		viewExprs:       c.viewExprs,
	}
	inner.unsafeFrame = c.unsafeFrame
	return &inner
}

func (c *checker) arrowChecker() *checker {
	inner := c.captureChecker()
	inner.depth = map[*ir.Var]int{}
	for v := range inner.arrow.outer {
		inner.depth[v] = 0
	}
	inner.push()
	inner.fn = &ir.Func{Name: "arrow", Module: c.module, Ret: ir.Invalid}
	if c.fn != nil {
		inner.fn.Owner = c.fn.Owner
		inner.fn.Receiver = c.fn.Receiver
	}
	return inner
}

func (c *checker) taskChecker() (*checker, map[*ir.Var]bool) {
	inner := c.captureChecker()
	inner.fn, inner.depth = c.fn, c.depth
	clear(inner.st.manual)
	inner.taskReceiptWaits = map[taskReceipt]bool{}
	return inner, inner.arrow.outer
}
