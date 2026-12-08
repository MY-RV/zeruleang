package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
	"reflect"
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
	ctx := &blockReturn{name: name, want: want, implicit: implicit, branch: branch, label: c.freshName("exit"), outer: c.blockReturn, loopDepth: len(c.loops), depth: len(c.blockScopes)}
	c.blockReturn = ctx
	return ctx
}

func (c *checker) checked(e *syntax.CheckedExpr, want ir.Type) ir.Expr {
	valueType := ir.Invalid
	if tuple, ok := want.(*ir.Tuple); ok && len(tuple.Elems) == 2 {
		if o, ok := tuple.Elems[0].(*ir.Optional); ok && tuple.Elems[1] == ir.OptionalOf(ir.Error) {
			valueType = o.Elem
		}
	}
	before := c.st.copy()
	ctx := c.returnContext(e.Label, valueType, true, false, e.Pos)
	failed := before.copy()
	failed.dead = false
	c.failureFrames = append(c.failureFrames, failed)
	body := c.block(e.Body)
	c.failureFrames = c.failureFrames[:len(c.failureFrames)-1]
	c.closeReturn(ctx)
	if !c.st.dead {
		c.errf(e.Pos, "checked necesita return valor en todos los caminos")
	}
	if ctx.want == ir.Invalid {
		ctx.want = ir.Never
	}
	if ctx.want.Kind() == ir.KOptional {
		c.errf(e.Pos, "checked necesita un valor presente; revisa si es nil antes del return")
	}
	// Una limitación también produce una pareja sin valor, y continúa afuera.
	c.st = merge(append(ctx.exits, failed)...)
	return &ir.Checked{Body: body, Label: ctx.label, T: ctx.want}
}

func (c *checker) ifExpr(e *syntax.IfExpr, want ir.Type) ir.Expr {
	if e.If.Else == nil {
		c.errf(e.Pos, "if con valor necesita else")
	}
	if want == ir.Invalid {
		want = c.ifHint(e.If)
	}
	ctx := c.returnContext(e.If.Label, want, true, true, e.Pos)
	ctx.depth--
	out := c.valueIf(e.If, ctx)
	c.closeReturn(ctx)
	if ctx.want == ir.Invalid {
		ctx.want = ir.Never
	}
	c.st = merge(ctx.exits...)
	return &ir.BlockExpr{T: ctx.want, Label: ctx.label, Body: &ir.Block{Label: ctx.label, Stmts: []ir.Stmt{out}}}
}
func (c *checker) valueIf(s *syntax.IfStmt, ctx *blockReturn) *ir.If {
	out := &ir.If{Cond: c.cond(s.Cond)}
	before := c.st.copy()
	c.facts(s.Cond, true)
	out.Then = c.block(s.Then)
	if !c.st.dead {
		c.errf(s.Then.End, "falta return: cada camino de la rama debe devolver un valor")
	}
	c.st = before
	c.facts(s.Cond, false)
	switch e := s.Else.(type) {
	case *syntax.Block:
		out.Else = c.block(e)
		if !c.st.dead {
			c.errf(e.End, "falta return: cada camino de la rama debe devolver un valor")
		}
	case *syntax.IfStmt:
		out.Else = c.valueIf(e, ctx)
		if e.Else == nil {
			c.errf(e.Pos, "if con valor necesita else")
		}
	}
	c.st.dead = true
	return out
}
func (c *checker) ifHint(s *syntax.IfStmt) ir.Type {
	sw := &syntax.SwitchExpr{Label: s.Label}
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
		c.memberVisible(f.Vis, st, e.Pos, "campo "+f.Name)
		if st.Module != c.module {
			c.typeVisible(f.Type, e.Pos)
		}
		return &ir.OptionalField{X: x, Field: f, T: f.Type}
	}
	if _, ok := t.(*ir.Array); ok && e.Name == "len" {
		return &ir.OptionalField{X: x, Len: true, T: ir.I32}
	}
	if t.Kind() == ir.KUnion {
		c.errf(e.Pos, "revisa la unión con switch nombre: Tipo antes de usar sus campos")
		return bad
	}
	if t != ir.Invalid {
		c.errf(e.Pos, "%s no tiene campos para ?. ; usa un struct opcional", t)
	}
	return bad
}

func (c *checker) deferStmt(s *syntax.DeferStmt) ir.Stmt {
	target := c.blockScopes[len(c.blockScopes)-1]
	targetDepth := len(c.blockScopes) - 1
	if s.Function {
		if c.deferDepth > 0 {
			c.errf(s.Pos, "defer# no cruza otro defer; usa defer sin #")
		}
		target = c.blockScopes[0]
		targetDepth = 0
	}
	if s.Label != "" {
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
		call := c.prepareCall(s.Call, ir.Invalid, "defer", false)
		if call == nil {
			return &ir.ExprStmt{X: bad}
		}
		copy := *s
		copy.Call, copy.Rescue = nil, nil
		copy.Body = &syntax.Block{Pos: s.Pos, End: s.Pos, Rescue: s.Rescue}
		out := c.deferStmt(&copy).(*ir.Defer)
		out.Inputs = call.Inputs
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
			c.invalidate(v)
			if c.deferredMut[target] == nil {
				c.deferredMut[target] = map[*ir.Var]bool{}
			}
			c.deferredMut[target][v] = true
		}
		var statement ir.Stmt
		switch {
		case call.Call != nil:
			statement = &ir.ExprStmt{X: call.Call}
		case call.Invoke != nil:
			statement = &ir.ExprStmt{X: call.Invoke}
		default:
			statement = call.Print
		}
		out.Body.Stmts = []ir.Stmt{statement}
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
		if mutable[v] {
			invalidateState(c.st, v)
		}
	}
	c.deferDepth++
	c.deferReturns = append(c.deferReturns, c.blockReturn)
	c.deferLoops = append(c.deferLoops, len(c.loops))
	body := c.block(s.Body)
	c.deferReturns = c.deferReturns[:len(c.deferReturns)-1]
	c.deferLoops = c.deferLoops[:len(c.deferLoops)-1]
	c.deferDepth--
	c.deferViews = oldViews
	c.st = before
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
			c.consume(&ir.VarRef{Var: v}, "defer", s.Pos)
			out.Moves = append(out.Moves, v)
		} else {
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

	return out
}

func (c *checker) closeReturn(ctx *blockReturn) {
	c.finishDeferred(ctx.label)
	for _, st := range ctx.exits {
		for v := range c.deferredMut[ctx.label] {
			invalidateState(st, v)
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
	for v := range c.deferredMut[target] {
		c.invalidate(v)
		for ctx := c.blockReturn; ctx != nil; ctx = ctx.outer {
			for _, st := range ctx.exits {
				invalidateState(st, v)
			}
		}
		for _, lc := range c.loops {
			for _, st := range lc.breaks {
				invalidateState(st, v)
			}
			for _, st := range lc.conts {
				invalidateState(st, v)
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
