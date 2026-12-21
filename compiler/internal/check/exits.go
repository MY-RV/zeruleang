package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
	"reflect"
	"slices"
)

func (c *checker) returnContext(name string, want ir.Type, implicit, branch bool, pos syntax.Pos) *blockReturn {
	if name != "" {
		for p := c.blockReturn; p != nil; p = p.outer {
			if p.name == name {
				c.errf(pos, "ya hay un scope con #%s alrededor", name)
				break
			}
		}
		if c.findLabel(name) {
			c.errf(pos, "ya hay un scope con #%s alrededor", name)
		}
	}
	ctx := &blockReturn{scope: c.scope, name: name, want: want, implicit: implicit, branch: branch, label: c.freshName("exit"), outer: c.blockReturn, loopDepth: len(c.loops), depth: len(c.blockScopes)}
	c.blockReturn = ctx
	return ctx
}

func (c *checker) checkedStatement(e *syntax.CheckedExpr) ir.Stmt {
	depth := c.checkedDepth(e.Options)
	if e.Type != nil {
		c.resolveType(e.Type)
	}
	ctx := c.returnContext(e.Label, ir.Void, false, false, e.Pos)
	failed := c.st.copy()
	c.failureFrames = append(c.failureFrames, failed)
	body := c.block(e.Body)
	c.failureFrames = c.failureFrames[:len(c.failureFrames)-1]
	c.closeReturn(ctx)
	ends := append(ctx.exits, c.st)
	if checkedOperations(body, depth) {
		c.st = merge(append(ends, failed)...)
		return &ir.ExprStmt{X: &ir.Checked{Body: body, Label: ctx.label, T: ir.Void}}
	}
	c.st = merge(ends...)
	return &ir.ExprStmt{X: &ir.BlockExpr{T: ir.Void, Body: body, Label: ctx.label, CheckedScope: true}}
}

func (c *checker) checkedDepth(options syntax.Expr) int {
	depth := 0
	for _, field := range c.optionFields(options) {
		if field.Name != "depth" {
			c.errf(field.Pos, "opción desconocida %s; quita la opción", field.Name)
			continue
		}
		value, ok := unparen(field.Value).(*syntax.IntLit)
		if !ok || value.Text != "1" {
			c.errf(field.Pos, "usa depth: 1 para entrar en las llamadas, u omite la opción")
			continue
		}
		if depth != 0 {
			c.errf(field.Pos, "opción depth repetida; déjala una vez")
		}
		depth = 1
	}
	return depth
}

func (c *checker) checked(e *syntax.CheckedExpr, want ir.Type) ir.Expr {
	return c.checkedValue(e, want, true)
}

func (c *checker) checkedValue(e *syntax.CheckedExpr, want ir.Type, required bool) ir.Expr {
	valueType := ir.Invalid
	if result, ok := want.(*ir.Result); ok {
		valueType = result.Elem
	} else if tuple, ok := want.(*ir.Tuple); ok && len(tuple.Elems) == 2 {
		if o, ok := tuple.Elems[0].(*ir.Optional); ok && tuple.Elems[1] == ir.OptionalOf(c.errorType) {
			valueType = o.Elem
		}
	}
	if e.Type != nil {
		valueType = c.resolveType(e.Type)
	}
	depth := c.checkedDepth(e.Options)
	bodySyntax := e.Body
	if e.Call != nil {
		b := *bodySyntax
		b.Stmts = []syntax.Stmt{&syntax.ReturnStmt{Pos: e.Call.Pos, Value: e.Call}}
		bodySyntax = &b
	}
	failed := c.st.liveCopy()
	ctx := c.returnContext(e.Label, valueType, true, false, e.Pos)
	ctx.checked = true
	ctx.explicit = valueType != ir.Invalid
	c.failureFrames = append(c.failureFrames, failed)
	errs := len(c.errs)
	body := c.block(bodySyntax)
	c.failureFrames = c.failureFrames[:len(c.failureFrames)-1]
	calls := false
	if len(bodySyntax.Stmts) == 1 {
		if r, ok := bodySyntax.Stmts[0].(*syntax.ReturnStmt); ok && !r.Function && r.Label == "" {
			_, calls = unparen(r.Value).(*syntax.Call)
		}
	}
	if depth == 1 || calls {
		arithmetic := checkedOperations(body, depth)
		invalid := slices.ContainsFunc(c.errs[errs:], func(d syntax.Error) bool { return d.Severity != syntax.Warning })
		if depth == 0 && !arithmetic && !invalid {
			c.warnf(e.Pos, "checked sin cuentas locales; quita checked o usa depth: 1 para revisar la llamada")
		}
	}
	if required && (!c.st.dead || ctx.empty) {
		c.errf(e.Pos, "falta return: checked puede terminar sin valor; devuelve un valor en cada camino")
	}
	c.finishValue(ctx, body, ir.Invalid, e.Pos, "checked puede terminar sin valor", !required)
	c.closeReturn(ctx)

	c.st = merge(append(ctx.exits, failed)...)
	return &ir.Checked{Body: body, Label: ctx.label, T: ctx.want}
}

// Solo el código ejecutado en este scope puede usar el origen del checked.
func checkedOperations(body *ir.Block, depth int) (arithmetic bool) {
	var visit func(any) bool
	visit = func(node any) bool {
		switch x := node.(type) {
		case *ir.Arrow, *ir.Task, *ir.Checked:
			return false
		case *ir.BlockExpr:
			return !x.CheckedScope
		case *ir.Binary:
			arithmetic = arithmetic || x.Protocol == nil && checkedOperator(x.Op, x.Type())
		case *ir.TimeCall:
			arithmetic = arithmetic || x.T == ir.Time && (x.Unit > 1 || x.X != nil && x.X.Type() == ir.U128)
		case *ir.Unary:
			arithmetic = arithmetic || x.Op == "-" && ir.IsInt(x.Type())
		case *ir.Assign:
			arithmetic = arithmetic || x.Protocol == nil && checkedOperator(x.Op, x.Var.Type)
		case *ir.PointerAssign:
			arithmetic = arithmetic || x.Protocol == nil && checkedOperator(x.Op, x.Target.Type())
		case *ir.IndexAssign:
			arithmetic = arithmetic || x.Protocol == nil && checkedOperator(x.Op, x.Target.Type())
		case *ir.FieldAssign:
			arithmetic = arithmetic || x.Protocol == nil && checkedOperator(x.Op, x.Target.Type())
		case *ir.Call:
			if x.Func.IsNumberMethod() {
				_, method := lookupBuiltinMethod(x.Func.Owner, x.Func.Name)
				arithmetic = arithmetic || method.checkedArithmetic != nil && method.checkedArithmetic(x.Func.Owner)
			} else if depth == 1 {
				x.Checked = true
				arithmetic = true
			}
		case *ir.Invoke:
			if depth == 1 {
				x.Checked = true
				arithmetic = true
			}
		}
		return true
	}
	ir.Walk(body, visit)
	return arithmetic
}

func checkedOperator(op string, t ir.Type) bool {
	switch op {
	case "+", "-", "*", "/", "%", "+=", "-=", "*=", "/=", "%=":
		return ir.IsInt(t) || ir.IsTime(t)
	}
	return false
}

func (c *checker) ifExpr(e *syntax.IfExpr, want ir.Type) ir.Expr { return c.ifValue(e, want, true) }
func (c *checker) ifValue(e *syntax.IfExpr, want ir.Type, required bool) ir.Expr {
	if e.If.Type != nil {
		want = c.resolveType(e.If.Type)
	}
	explicit := want
	if want == ir.Invalid {
		want = c.ifHint(e.If)
	}
	ctx := c.returnContext(e.If.Label, want, true, true, e.Pos)
	ctx.returnsView = c.viewExprs[e]
	ctx.valueRequired = required
	ctx.explicit = explicit != ir.Invalid
	ctx.depth--
	copy := *e.If
	copy.Label, copy.Type = "", nil
	body := c.block(&syntax.Block{Pos: e.Pos, End: e.Pos, Stmts: []syntax.Stmt{&copy}})
	if required {
		if _, tuple := ctx.want.(*ir.Tuple); tuple {
			var branch syntax.Stmt = e.If
			for {
				last, ok := branch.(*syntax.IfStmt)
				if !ok {
					break
				}
				if last.Else == nil {
					c.errf(last.Pos, "un if con varios resultados necesita else; devuelve los valores en esa rama")
				}
				branch = last.Else
			}
		}
	}
	c.finishValue(ctx, body, explicit, e.Pos, "el if tiene un camino sin return (rama o else ausente)", !required)
	c.closeReturn(ctx)
	return c.finishBlockExpr(ctx, &ir.BlockExpr{T: ctx.want, Label: ctx.label, Body: body, ValueOrError: valueOrErrorReturns(ctx)})
}
func (c *checker) forExpr(e *syntax.ForExpr, want ir.Type) ir.Expr { return c.forValue(e, want, true) }
func (c *checker) forValue(e *syntax.ForExpr, want ir.Type, required bool) ir.Expr {
	if e.For.Type != nil {
		want = c.resolveType(e.For.Type)
	}
	explicit := want
	ctx := c.returnContext(e.For.Label, want, true, false, e.Pos)
	ctx.valueRequired = required
	ctx.explicit = explicit != ir.Invalid
	ctx.depth--
	copy := *e.For
	copy.Type = nil
	loop := c.forLoop(&copy, ctx)
	body := &ir.Block{Label: ctx.label, Stmts: []ir.Stmt{loop}}
	c.finishValue(ctx, body, explicit, e.Pos, "el for puede terminar o salir por break sin return", !required)
	c.closeReturn(ctx)
	return &ir.BlockExpr{T: ctx.want, Label: ctx.label, Body: body, ValueOrError: valueOrErrorReturns(ctx)}
}

// Complete the listener after its control-flow paths and returns have been checked.
func (c *checker) finishValue(ctx *blockReturn, body *ir.Block, explicit ir.Type, pos syntax.Pos, path string, allowVoid bool) {
	canFall := !c.st.dead || ctx.empty
	ctx.canFall = canFall
	missingValue := ctx.valueRequired && canFall && !ctx.hasValue
	if missingValue {
		c.errf(pos, "este bloque no devuelve nada; ¿querías un space? usa ({ … })")
	}
	if ctx.valueRequired && !canFall && !ctx.hasValue {
		ctx.want = ir.Never
	}
	if ctx.want == ir.Invalid {
		if allowVoid && len(ctx.returns) == 0 {
			ctx.want = ir.Void
		} else if canFall {
			ctx.want = ir.OptionalOf(ir.Never)
		} else {
			ctx.want = ir.Never
		}
	}
	if canFall && ctx.want != ir.Void {
		if explicit != ir.Invalid && !nullableValue(explicit) && !missingValue {
			c.errf(pos, "falta return: %s; usa %s? o devuelve un valor", path, explicit)
		} else {
			ctx.want = optionalValue(ctx.want)
		}
	}
	for _, r := range ctx.returns {
		if r.Value != nil {
			r.Value = liftValue(r.Value, ctx.want)
		} else if ctx.want != ir.Void {
			r.Value = nilValue(ctx.want)
		}
	}
	ends := append([]*flowState{}, ctx.exits...)
	if canFall {
		ends = append(ends, c.st)
		if ctx.want != ir.Void {
			body.Stmts = append(body.Stmts, &ir.Return{Label: ctx.label, Value: nilValue(ctx.want)})
			if body.Rescue != nil && !body.Rescue.Body.Diverges {
				body.Rescue.Body.Stmts = append(body.Rescue.Body.Stmts, &ir.Return{Label: ctx.label, Value: nilValue(ctx.want)})
			}
		}
	}
	c.st = merge(ends...)
}
func nullableValue(t ir.Type) bool {
	if _, ok := t.(*ir.Optional); ok {
		return true
	}
	if t, ok := t.(*ir.Tuple); ok {
		for _, e := range t.Elems {
			if !nullableValue(e) {
				return false
			}
		}
		return true
	}
	return false
}
func optionalValue(t ir.Type) ir.Type {
	if t, ok := t.(*ir.Tuple); ok {
		es := make([]ir.Type, len(t.Elems))
		for i, e := range t.Elems {
			es[i] = ir.OptionalOf(e)
		}
		return ir.TupleOf(es...)
	}
	return ir.OptionalOf(t)
}
func nilValue(t ir.Type) ir.Expr {
	if t, ok := t.(*ir.Tuple); ok {
		x := &ir.TupleValue{}
		for _, e := range t.Elems {
			x.Elems = append(x.Elems, nilValue(e))
		}
		return x
	}
	return &ir.Nil{T: t}
}
func liftValue(x ir.Expr, t ir.Type) ir.Expr {
	if o, ok := t.(*ir.Optional); ok && x.Type() == o.Elem {
		return &ir.Some{X: x}
	}
	if t, ok := t.(*ir.Tuple); ok {
		if x, ok := x.(*ir.TupleValue); ok {
			for i := range x.Elems {
				x.Elems[i] = liftValue(x.Elems[i], t.Elems[i])
			}
		}
	}
	return x
}
func valueOrErrorReturns(ctx *blockReturn) bool {
	if !pairType(ctx.want) || len(ctx.returns) == 0 || ctx.canFall {
		return false
	}
	for _, r := range ctx.returns {
		if !verifiedPair(r.Value) {
			return false
		}
	}
	return true
}
func (c *checker) ifHint(s *syntax.IfStmt) ir.Type {
	sw := &syntax.SwitchExpr{Label: s.Label}
	if s.Rescue != nil {
		sw.Branches = append(sw.Branches, &syntax.SwitchBranch{Body: s.Rescue.Body})
	}
	for s != nil {
		sw.Branches = append(sw.Branches, &syntax.SwitchBranch{Body: s.Then})
		switch e := s.Else.(type) {
		case *syntax.IfStmt:
			s = e
		case *syntax.Block:
			sw.Branches = append(sw.Branches, &syntax.SwitchBranch{Body: e})
			s = nil
		default:
			s = nil
		}
	}
	return c.switchHint(sw)
}

func (c *checker) optionalField(e *syntax.Selector) ir.Expr {
	x := c.expr(e.X, ir.Invalid)
	t := x.Type()
	if o, ok := t.(*ir.Optional); ok {
		t = o.Elem
	} else if t != ir.Invalid {
		if u, ok := x.(*ir.Unwrap); ok {
			x = u.X
		} else {
			c.errf(e.Pos, "?. necesita un opcional; usa . para %s", t)
			return bad
		}
	}

	if st, ok := t.(*ir.Struct); ok {
		f := st.FieldByName(e.Name)
		if f == nil {
			c.errf(e.Pos, "%s no tiene el campo %s", st, e.Name)
			return bad
		}
		if mustLockArg(st) != nil {
			c.errf(e.Pos, "el campo de %s requiere lock porque cumple MustLock", st)
			return bad
		}
		if c.needsLock(st, e.Pos) {
			return bad
		}
		if ir.IsHandleType(st) && !ir.IsCopy(f.Type) {
			c.errf(e.Pos, "la proyección de %s es prestada; revisa el opcional antes de acceder al campo", st.Name)
			return bad
		}
		c.memberVisible(f.Vis, st, e.Pos, "campo "+f.Name)
		if st.Module != c.module {
			c.typeVisible(f.Type, e.Pos)
		}
		return &ir.OptionalField{X: x, Field: f, T: ir.ProjectedType(f.Type)}
	}
	if e.Name == "len" && (t.Kind() == ir.KArray || t == ir.String) {
		c.errf(e.Pos, "usa .len()")
		return bad
	}
	if t.Kind() == ir.KUnion {
		c.errf(e.Pos, "revisa la unión con match nombre: Tipo antes de usar sus campos")
		return bad
	}
	if t != ir.Invalid {
		c.errf(e.Pos, "%s no tiene campos para ?. ; usa un struct opcional", t)
	}
	return bad
}

func (c *checker) deferStmt(s *syntax.DeferStmt) ir.Stmt {
	if s.Body != nil && s.Body.Arrow && len(s.Body.Stmts) == 1 {
		if r, ok := s.Body.Stmts[0].(*syntax.ReturnStmt); ok {
			copy := *s
			body := *s.Body
			body.Arrow = false
			body.Stmts = []syntax.Stmt{&syntax.ExprStmt{Pos: r.Pos, X: r.Value}}
			copy.Body = &body
			return c.deferStmt(&copy)
		}
	}
	if c.inLock() && (s.Function || s.Label != "") {
		c.errf(s.Pos, "el préstamo de defer no puede sobrevivir al lock; registra defer dentro del candado sin #")
	}
	target := c.blockScopes[len(c.blockScopes)-1]
	targetDepth := len(c.blockScopes) - 1
	function := s.Function || s.Label != "" && c.fn.Label == s.Label && c.taskReturn == nil
	if function {
		if c.deferDepth > 0 {
			c.errf(s.Pos, "defer# no cruza otro defer; usa defer sin #")
		}
		target = c.blockScopes[0]
		targetDepth = 0
	}
	if s.Label != "" && !function {
		found := false
		for p := c.blockReturn; p != nil; p = p.outer {
			if p.name == s.Label {
				if !c.deferAllows(p) {
					c.errf(s.Pos, "defer#%s no cruza otro defer; usa defer sin #", s.Label)
				}
				target = p.label
				targetDepth = p.depth
				found = true
				break
			}
		}
		if !found {
			c.errf(s.Pos, "no hay un scope con #%s alrededor", s.Label)
		}
	}
	if s.Call != nil {
		call := c.prepareDeferCall(s.Call)
		if call == nil {
			return &ir.ExprStmt{X: bad}
		}
		copy := *s
		copy.Call, copy.Rescue = nil, nil
		copy.Body = &syntax.Block{Pos: s.Pos, End: s.Pos, Rescue: s.Rescue}
		out := c.deferStmt(&copy).(*ir.Defer)
		out.Inputs = call.Inputs
		if call.Take != nil {
			c.scheduleDispose(call.Take, target, s.Pos)
		}
		for _, v := range call.Captures {
			for i, scope := range c.blockScopes {
				if scope == c.varScopes[v] && i > targetDepth {
					c.errf(s.Pos, "el préstamo mutable de %s no llega al scope de defer; registra la limpieza en su propio bloque", v.Name)
				}
			}
			if iteration := c.varIterations[v]; iteration != nil && targetDepth < iteration.lexicalDepth {
				c.errf(s.Pos, "el préstamo mutable de %s no llega al scope de defer; registra la limpieza en la iteración", v.Name)
			}
			found := false
			for _, captured := range out.Captures {
				found = found || captured == v
			}
			if !found {
				out.Captures = append(out.Captures, v)
			}
			if c.deferred[v] == nil {
				c.deferred[v] = map[string]bool{}
			}
			c.deferred[v][target] = true
			// release cambia el permiso al salir, nunca sustituye el
			// opcional cuya presencia ya se comprobó.
			if !containsActive(v.Type) {
				c.invalidate(v)
			}
			if c.deferredMut[target] == nil {
				c.deferredMut[target] = map[*ir.Var]bool{}
			}
			c.deferredMut[target][v] = true
		}
		out.Body.Stmts = []ir.Stmt{call.Stmt}
		c.retainDeferredReads(out, s.Pos)
		return out
	}
	if s.Label == "" && !s.Function && s.Body.Rescue == nil && len(s.Body.Stmts) == 1 {
		if expr, ok := s.Body.Stmts[0].(*syntax.ExprStmt); ok {
			if call, ok := expr.X.(*syntax.Call); ok && c.directDeferCallable(call) {
				c.warnf(s.Pos, "bloque innecesario: escribe defer f(…)")
			}
		}
	}

	visible := map[*ir.Var]bool{}
	mutable := map[*ir.Var]bool{}
	for p := c.scope; p != nil; p = p.parent {
		for _, v := range p.vars {
			visible[v.v] = true
			mutable[v.v] = !v.fixed && !v.v.Param
		}
	}
	before := c.st.copy()
	// This body's nested registrations run independently. Compare its net
	// effect with older pending actions when registering it below.
	c.st.scheduled = nil
	oldViews := c.deferViews
	c.deferViews = map[*ir.Var]bool{}
	for v, on := range oldViews {
		c.deferViews[v] = on
	}
	moveCapture := func(v *ir.Var) bool {
		depth := -1
		for i, id := range c.blockScopes {
			if id == c.varScopes[v] {
				depth = i
				break
			}
		}
		if depth > targetDepth {
			return true
		}
		if iteration := c.varIterations[v]; iteration != nil && targetDepth < iteration.lexicalDepth {
			return true
		}
		return false
	}
	for v := range visible {
		if !moveCapture(v) {
			c.deferViews[v] = true
		}
		if mutable[v] && !containsActive(v.Type) {
			c.st.invalidate(v)
		}
	}
	c.deferDepth++
	c.deferReturns = append(c.deferReturns, c.blockReturn)
	c.deferLoops = append(c.deferLoops, len(c.loops))
	// Un return sin valor termina el defer, como en Go.
	ctx := c.returnContext("", ir.Void, true, false, s.Pos)
	ctx.deferBody = true
	ctx.explicit = true
	body := c.block(s.Body)
	c.finishValue(ctx, body, ir.Void, s.Pos, "", true)
	c.closeReturn(ctx)
	if len(ctx.returns) > 0 {
		body = &ir.Block{Stmts: []ir.Stmt{&ir.ExprStmt{X: &ir.BlockExpr{T: ir.Void, Body: body, Label: ctx.label}}}}
	}
	c.deferReturns = c.deferReturns[:len(c.deferReturns)-1]
	c.deferLoops = c.deferLoops[:len(c.deferLoops)-1]
	c.deferDepth--
	c.deferViews = oldViews
	finished := c.st
	c.st = before
	for v, a := range before.manual {
		if after, ok := finished.manual[v]; ok && after.status == released && a.status == held {
			a.deferred = target
			before.manual[v] = a
		}
	}
	out := &ir.Defer{Target: target, Body: body}
	seen := map[*ir.Var]bool{}
	var walk func(reflect.Value)
	walk = func(v reflect.Value) {
		if !v.IsValid() {
			return
		}
		if v.Kind() == reflect.Interface {
			if !v.IsNil() {
				walk(v.Elem())
			}
			return
		}
		if v.Kind() == reflect.Pointer {
			if v.IsNil() {
				return
			}
			switch x := v.Interface().(type) {
			case *ir.Destructure:
				if !x.Declare {
					for _, v := range x.Vars {
						if visible[v] && !seen[v] {
							seen[v] = true
							out.Captures = append(out.Captures, v)
						}
					}
				}
				walk(reflect.ValueOf(x.Value))
				return
			case *ir.Assign:
				if visible[x.Var] && !seen[x.Var] {
					seen[x.Var] = true
					out.Captures = append(out.Captures, x.Var)
				}
				walk(reflect.ValueOf(x.Value))
				return
			case *ir.VarRef:
				if visible[x.Var] && !seen[x.Var] {
					seen[x.Var] = true
					out.Captures = append(out.Captures, x.Var)
				}
				return
			case *ir.Var, *ir.Func, ir.Type:
				return
			}
			walk(v.Elem())
			return
		}
		if v.Kind() == reflect.Struct {
			for i := 0; i < v.NumField(); i++ {
				walk(v.Field(i))
			}
		}
		if v.Kind() == reflect.Slice {
			for i := 0; i < v.Len(); i++ {
				walk(v.Index(i))
			}
		}
	}
	walk(reflect.ValueOf(body))
	for _, v := range out.Captures {
		if moveCapture(v) {
			c.consume(&ir.VarRef{Var: v}, transferPurpose{kind: moveDefer}, s.Pos)
			out.Moves = append(out.Moves, v)
		} else {
			// Explicit dispose inside a deferred block takes a live capture,
			// just as its direct-call spelling does.
			if m := finished.moved[v]; m.to.isDispose() {
				c.retainDeferUse(fieldPlace{v, ""}, target, m, m.pos)
			}
			for path, m := range finished.holes[v] {
				if m.to.isDispose() {
					c.retainDeferUse(fieldPlace{v, path}, target, m, m.pos)
				}
			}
			if ir.IsOwned(v.Type) {
				if c.deferred[v] == nil {
					c.deferred[v] = map[string]bool{}
				}
				c.deferred[v][target] = true
			}
			if mutable[v] {
				c.invalidate(v)
				if c.deferredMut[target] == nil {
					c.deferredMut[target] = map[*ir.Var]bool{}
				}
				c.deferredMut[target][v] = true
			}
		}
	}
	c.retainDeferredReads(out, s.Pos)

	return out
}

func (c *checker) closeReturn(ctx *blockReturn) {
	c.finishDeferred(ctx.label)
	for _, st := range ctx.exits {
		for v := range c.deferredMut[ctx.label] {
			st.invalidate(v)
		}
	}
	delete(c.deferredMut, ctx.label)
	c.blockReturn = ctx.outer
	for v, targets := range c.deferred {
		delete(targets, ctx.label)
		if len(targets) == 0 {
			delete(c.deferred, v)
		}
	}
}

func (c *checker) deferAllows(ctx *blockReturn) bool {
	if c.deferDepth == 0 {
		return true
	}
	boundary := c.deferReturns[len(c.deferReturns)-1]
	for p := c.blockReturn; p != nil && p != boundary; p = p.outer {
		if p == ctx {
			return true
		}
	}
	return false
}
func (c *checker) finishDeferred(target string) {
	applyScheduled(c.st, target)
	for ctx := c.blockReturn; ctx != nil; ctx = ctx.outer {
		for _, st := range ctx.exits {
			applyScheduled(st, target)
		}
	}
	for _, loop := range c.loops {
		for _, st := range loop.breaks {
			applyScheduled(st, target)
		}
		for _, st := range loop.conts {
			applyScheduled(st, target)
		}
	}
	for v := range c.deferredMut[target] {
		c.invalidate(v)
		for ctx := c.blockReturn; ctx != nil; ctx = ctx.outer {
			for _, st := range ctx.exits {
				st.invalidate(v)
			}
		}
		for _, lc := range c.loops {
			for _, st := range lc.breaks {
				st.invalidate(v)
			}
			for _, st := range lc.conts {
				st.invalidate(v)
			}
		}
	}
}

// walkIR recorre los nodos propios, sin seguir referencias a símbolos o tipos.
func walkIR(root any, visit func(any)) {
	var walk func(reflect.Value)
	walk = func(v reflect.Value) {
		if !v.IsValid() {
			return
		}
		if v.Kind() == reflect.Interface {
			if !v.IsNil() {
				walk(v.Elem())
			}
			return
		}
		if v.Kind() == reflect.Pointer {
			if v.IsNil() {
				return
			}
			switch v.Interface().(type) {
			case ir.Type, *ir.Var, *ir.Func, *ir.Module, *ir.EnumCase:
				return
			}
			visit(v.Interface())
			walk(v.Elem())
			return
		}
		if v.Kind() == reflect.Struct {
			for i := 0; i < v.NumField(); i++ {
				walk(v.Field(i))
			}
		}
		if v.Kind() == reflect.Slice {
			for i := 0; i < v.Len(); i++ {
				walk(v.Index(i))
			}
		}
	}
	walk(reflect.ValueOf(root))
}

// Only suggest a direct defer when its mutable places can be retained safely.
func (c *checker) directDeferCallable(call *syntax.Call) bool {
	if !c.directTaskCallable(call) {
		return false
	}
	var fn *ir.Func
	switch fun := unparen(call.Fun).(type) {
	case *syntax.Ident:
		fn = c.funcs[fun.Name]
	case *syntax.Selector:
		if !fun.Associated {
			t := c.typeHint(fun.X)
			fn = c.method(t, fun.Name, false)
			if fn != nil && fn.Receiver != nil && fn.Receiver.Mode == "&" {
				if _, ok := unparen(fun.X).(*syntax.Ident); !ok {
					return false
				}
			}
		}
	}
	if fn != nil {
		for i, arg := range call.Args {
			if i < len(fn.Params) && fn.Params[i].Mode == "&" {
				if _, ok := unparen(arg).(*syntax.Ident); !ok {
					return false
				}
			}
		}
	}
	return true
}

func joinValueType(a, b ir.Type) ir.Type {
	if a == ir.Invalid || a == ir.Never {
		return b
	}
	if b == ir.Invalid || b == ir.Never {
		return a
	}
	if o, ok := b.(*ir.Optional); ok && o.Elem == a {
		return b
	}
	if a, ok := a.(*ir.Tuple); ok {
		if b, ok := b.(*ir.Tuple); ok && len(a.Elems) == len(b.Elems) {
			es := make([]ir.Type, len(a.Elems))
			for i := range es {
				es[i] = joinValueType(a.Elems[i], b.Elems[i])
			}
			return ir.TupleOf(es...)
		}
	}
	return a
}

// Used only for contextual hints; the checked control-flow state decides the final type.
func syntaxFalls(s syntax.Stmt) bool {
	switch s := s.(type) {
	case *syntax.ReturnStmt:
		return false
	case *syntax.ExprStmt:
		_, raise := s.X.(*syntax.RaiseExpr)
		return !raise
	case *syntax.Block:
		falls := true
		for _, st := range s.Stmts {
			if !syntaxFalls(st) {
				falls = false
				break
			}
		}
		return falls || s.Rescue != nil && syntaxFalls(s.Rescue.Body)
	case *syntax.IfStmt:
		return syntaxFalls(s.Then) || s.Else == nil || syntaxFalls(s.Else) || s.Rescue != nil && syntaxFalls(s.Rescue.Body)
	case *syntax.ForStmt:
		if s.Kind != syntax.ForInfinite {
			return true
		}
		var breaks func(syntax.Stmt) bool
		breaks = func(st syntax.Stmt) bool {
			switch x := st.(type) {
			case *syntax.BranchStmt:
				return x.Tok == syntax.BREAK && (x.Label == "" || x.Label == s.Label)
			case *syntax.Block:
				for _, st := range x.Stmts {
					if breaks(st) {
						return true
					}
				}
			case *syntax.IfStmt:
				return breaks(x.Then) || x.Else != nil && breaks(x.Else)
			}
			return false
		}
		return breaks(s.Body)
	}
	return true
}
