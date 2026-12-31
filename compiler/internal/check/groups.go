package check

import (
	"fmt"
	"reflect"

	"github.com/my-rv/zeruleang/compiler/internal/adapter"
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

type groupAlias struct {
	decl   *ir.GroupDecl
	syntax *syntax.TypeExpr
	owner  *checker
}

type paramSlot struct {
	owner        *checker
	context      *ir.Func
	group        *ir.Group
	fields       []*syntax.Param
	vars         []*ir.Var
	name         string
	pos          syntax.Pos
	defaultValue syntax.Expr
}

type defaultHelperKey struct {
	value  syntax.Expr
	params *ir.Tuple
	result ir.Type
}
type blockReturn struct {
	directTask      bool
	returnsView     bool
	taskOrigins     []ir.Expr
	views           []returnedBorrow
	scope           *scope
	valueRequired   bool
	hasValue        bool
	explicit        bool
	returns         []*ir.Return
	canFall         bool
	empty           bool
	raised, escaped bool
	switchScope     bool
	checked         bool
	depth           int
	name            string
	implicit        bool
	deferBody       bool
	branch          bool
	loopDepth       int
	want            ir.Type
	label           string
	exits           []*flowState
	outer           *blockReturn
}

func (c *checker) groupSource(te *syntax.TypeExpr) (*syntax.TypeExpr, *checker) {
	seen := map[*groupAlias]bool{}
	owner := c
	for te != nil && !te.Group {
		a := owner.aliases[te.Name]
		if a == nil || seen[a] {
			return nil, owner
		}
		seen[a] = true
		te, owner = a.syntax, a.owner
	}
	if te != nil && te.Group {
		return te, owner
	}
	return nil, owner
}
func (c *checker) groupSyntax(te *syntax.TypeExpr) *syntax.TypeExpr {
	t, _ := c.groupSource(te)
	return t
}
func (c *checker) groupType(te *syntax.TypeExpr) ir.Type {
	names := []string{}
	ts := []ir.Type{}
	seen := map[string]bool{}
	for _, f := range te.Fields {
		if seen[f.Name] {
			c.errf(f.Pos, "duplicate field %s", f.Name)
		}
		seen[f.Name] = true
		t := c.paramType(f.Type)
		if f.Optional {
			t = ir.OptionalOf(t)
		}
		names = append(names, f.Name)
		ts = append(ts, t)
	}
	return ir.GroupOf(names, ts)
}
func (c *checker) signature(fn *ir.Func, d *syntax.FuncDecl) {
	if _, ok := fn.Bridge.(*adapter.CFunction); ok {
		fn.UnsafeLevel = ir.UnsafeUnstructured
	} else if d.Unsafe {
		fn.UnsafeLevel = c.unsafeOptions(d.UnsafeConfig)
		if fn.UnsafeLevel == ir.UnsafeNone {
			fn.UnsafeLevel = ir.UnsafeStructured
		}
	}
	c.validateVariadics(d.Params)
	for _, p := range d.Params {
		s := paramSlot{name: p.Name, pos: p.Pos, owner: c, defaultValue: p.Default}
		if te, owner := c.groupSource(p.Type); te != nil {
			s.owner = owner
			if p.Type.Group {
				s.context = fn
			}
			if p.Type.Mark != "" || p.Type.Optional {
				c.errf(p.Pos, "an argument group takes no marks or ?; mark its fields")
			}
			s.group = owner.groupType(te).(*ir.Group)
			s.fields = te.Fields
			for i, f := range te.Fields {
				name := f.Name
				if p.Name != "" {
					name = c.freshName("group")
				}
				t := s.group.Types[i]
				s.vars = append(s.vars, &ir.Var{Name: name, Type: t, Param: true, Mode: parameterMode(t, f.Type.Mark)})
			}
		} else {
			t := c.paramType(p.Type)
			s.vars = []*ir.Var{{Name: p.Name, Type: t, Param: true, Mode: parameterMode(t, p.Type.Mark)}}
		}
		if p.Variadic && len(s.vars) == 1 {
			s.vars[0].Variadic = true
			s.vars[0].VariadicMode = p.Type.Mark
			s.vars[0].Mode = ""
			if p.Type.Mark == "&" {
				s.vars[0].Mode = "&"
			}
			if a, ok := s.vars[0].Type.(*ir.Array); ok {
				_, s.vars[0].VariadicGeneric = a.Elem.(*ir.TypeParam)
			}
		}
		for _, v := range s.vars {
			normalizeVariadic(v)
			_, v.Generic = v.Type.(*ir.TypeParam)
		}
		fn.Params = append(fn.Params, s.vars...)
		c.slots[fn] = append(c.slots[fn], s)
	}
	if c.editor != nil {
		c.editor.signatures[d] = fn
	}
}
func (c *checker) bindParams(fn *ir.Func, d *syntax.FuncDecl) {
	k := 0
	for _, s := range c.slots[fn] {
		g := &ir.GroupValue{T: s.group}
		if s.group != nil && s.name != "" && s.name != "_" {
			v := c.declare(s.name, s.pos, s.group, true)
			c.lookup(s.name).group = g
			_ = v
		}
		for j, old := range s.vars {
			pos := s.pos
			if s.group != nil {
				pos = s.fields[j].Pos
			}
			v := c.declare(old.Name, pos, old.Type, true)
			v.Param = true
			v.Mode = old.Mode
			v.Generic = old.Generic
			v.Variadic, v.VariadicMode, v.VariadicGeneric = old.Variadic, old.VariadicMode, old.VariadicGeneric
			fn.Params[k] = v
			s.vars[j] = v
			k++
			if s.group != nil {
				g.Elems = append(g.Elems, &ir.VarRef{Var: v})
			}
		}
	}
	// Los defaults se revisan aunque todas las llamadas los reemplacen.
	for i, s := range c.slots[fn] {
		if s.defaultValue != nil && s.group != nil {
			c.errf(s.pos, "write the default value on each field of the argument group")
		}
		for j, p := range s.vars {
			if x := s.defaultAt(j); x != nil {
				c.parameterDefault(fn, i, j, x, p.Type, nil)
			}
		}
	}
}
func (s paramSlot) defaultAt(i int) syntax.Expr {
	if s.group != nil {
		return s.fields[i].Default
	}
	return s.defaultValue
}

func (c *checker) defaultExpr(e syntax.Expr, t ir.Type, params *scope, ownedArray bool) ir.Expr {
	if c.defaultActive[e] {
		c.errf(e.ExprPos(), "recursive default; pass the field explicitly")
		return bad
	}
	c.defaultActive[e] = true
	defer delete(c.defaultActive, e)
	prior := c.bodyContext
	c.bodyContext = newBodyContext(&scope{parent: params, vars: map[string]*varInfo{}}, newFlowState())
	defer func() { c.bodyContext = prior }()
	x := c.expr(e, t)
	value := x
	for {
		some, ok := value.(*ir.Some)
		if !ok {
			break
		}
		value = some.X
	}
	if x.Type() == t && ir.ContainsOwned(t, requiresExplicitClone) {
		// El helper lee los argumentos anteriores aunque la llamada los reciba por valor.
		v := root(value)
		if view, _ := c.viewOf(value); v != nil && v.Param || view != nil {
			if id, ok := unparen(e).(*syntax.Ident); ok {
				c.errf(e.ExprPos(), "default value needs its own %s; use clone %s", t, id.Name)
			} else {
				c.errf(e.ExprPos(), "default value needs its own %s; use clone to copy it", t)
			}
			return bad
		}
	}
	if a, ok := layoutType(t).(*ir.Array); ok && x.Type() == t && (a.Len != nil || ownedArray) {
		// Default helpers read earlier arguments, even when the call owns them.
		v := root(value)
		view, _ := c.viewOf(value)
		if v != nil && v.Param || view != nil {
			if id, ok := unparen(e).(*syntax.Ident); ok {
				c.errf(e.ExprPos(), "default value needs its own array; use clone %s", id.Name)
			} else {
				c.errf(e.ExprPos(), "default value needs its own array; use clone to copy it")
			}
			return bad
		}
	}
	return x
}
func (c *checker) groupBinding(e syntax.Expr) (*ir.GroupValue, bool) {
	if id, ok := unparen(e).(*syntax.Ident); ok {
		if v := c.lookup(id.Name); v != nil && v.group != nil {
			return v.group, true
		}
	}
	return nil, false
}
func (c *checker) readGroup(g *ir.GroupValue, p syntax.Pos) *ir.GroupValue {
	out := &ir.GroupValue{T: g.T}
	for _, x := range g.Elems {
		if r, ok := x.(*ir.VarRef); ok {
			c.use(&varInfo{v: r.Var}, p)
			c.checkLoans(r.Var, "", "", p)
		}
		out.Elems = append(out.Elems, x)
	}
	return out
}
func (c *checker) groupField(g *ir.GroupValue, name string, p syntax.Pos, read bool) ir.Expr {
	for i, n := range g.T.Names {
		if n == name {
			x := g.Elems[i]
			if v := root(x); v != nil {
				c.useRoot(&varInfo{v: v}, p)
			}
			if read {
				if v := root(x); v != nil {
					c.use(&varInfo{v: v}, p)
					c.checkLoans(v, "", "", p)
				}
			}
			return x
		}
	}
	c.errf(p, "argument group has no field %s", name)
	return bad
}
func (c *checker) groupLit(e *syntax.GroupLit, want ir.Type) ir.Expr {
	expected, _ := want.(*ir.Group)
	names := []string{}
	ts := []ir.Type{}
	xs := []ir.Expr{}
	seen := map[string]bool{}
	fields := e.Fields
	if expected != nil {
		fields = nil
		used := make([]bool, len(e.Fields))
		for _, name := range expected.Names {
			for i, f := range e.Fields {
				if f.Name == name {
					fields = append(fields, f)
					used[i] = true
				}
			}
		}
		for i, f := range e.Fields {
			if !used[i] {
				fields = append(fields, f)
			}
		}
	}
	for _, f := range fields {
		if seen[f.Name] {
			c.errf(f.Pos, "duplicate field %s", f.Name)
		}
		seen[f.Name] = true
		t := ir.Invalid
		if expected != nil {
			for i, n := range expected.Names {
				if n == f.Name {
					t = expected.Types[i]
				}
			}
		}
		if _, empty := unparen(f.Value).(*syntax.NilLit); empty && f.Name == "token" && t == ir.Invalid {
			t = ir.OptionalOf(ir.LockToken)
		}
		x := c.expr(f.Value, t)
		if x.Type() == ir.Void {
			c.errf(f.Pos, "field %s needs a value", f.Name)
		}
		names = append(names, f.Name)
		ts = append(ts, x.Type())
		if b, _ := c.viewOf(x); b == nil {
			x = c.consume(x, transferPurpose{kind: moveGroup}, f.Pos)
		} else {
			x = &ir.ViewValue{X: x, Mixed: b.Mixed}
		}
		xs = append(xs, x)
	}
	g := &ir.GroupValue{T: ir.GroupOf(names, ts), Elems: xs, Prepared: true}
	if expected != nil {
		return c.matchGroup(g, expected, nil, e.Pos)
	}
	return g
}
func (c *checker) matchGroup(g *ir.GroupValue, want *ir.Group, fields []*syntax.Param, p syntax.Pos) *ir.GroupValue {
	out := &ir.GroupValue{T: want, Prepared: g.Prepared}
	seen := map[string]bool{}
	for i, n := range want.Names {
		var x ir.Expr
		for j, got := range g.T.Names {
			if n == got {
				x = g.Elems[j]
				seen[n] = true
				break
			}
		}
		if x == nil {
			if fields != nil && fields[i].Default != nil {
				x = c.defaultExpr(fields[i].Default, want.Types[i], nil, false)
			} else if fields != nil && fields[i].Optional {
				x = &ir.Nil{T: want.Types[i]}
			} else {
				c.errf(p, "missing field %s", n)
				x = bad
			}
		}
		c.assignable(x, want.Types[i], p)
		if o, ok := want.Types[i].(*ir.Optional); ok && x.Type() == o.Elem {
			x = &ir.Some{X: x}
		}
		out.Elems = append(out.Elems, x)
	}
	for _, n := range g.T.Names {
		if !seen[n] {
			c.errf(p, "extra field: %s", n)
		}
	}
	return out
}
func makeBad(n int) []ir.Expr {
	xs := make([]ir.Expr, n)
	for i := range xs {
		xs[i] = bad
	}
	return xs
}
func (c *checker) groupLocal(s *syntax.DeclStmt, x ir.Expr, g *ir.Group) ir.Stmt {
	x = c.keepGroupFields(c.consume(x, assignmentTo(s.Name), s.Pos), nil, s.Value.ExprPos())
	v := c.declare(s.Name, s.Pos, g, s.Fixed)
	binding := &ir.GroupValue{T: g}
	if s.Name != "_" {
		c.lookup(s.Name).group = binding
	}
	_ = v
	out := &ir.Sequence{}
	vars := []*ir.Var{}
	gv, literal := x.(*ir.GroupValue)
	for i := range g.Names {
		name := c.freshName("group")
		field := c.declare(name, s.Pos, g.Types[i], s.Fixed)
		vars = append(vars, field)
		binding.Elems = append(binding.Elems, &ir.VarRef{Var: field})
		b, loans := c.groupFieldView(x, i)
		c.bindViewResult(field, b, c.callLoans(x, s.Value.ExprPos(), i, loans), s.Value.ExprPos())
		if field.IsView {
			if c.viewNames == nil {
				c.viewNames = map[*ir.Var]string{}
			}
			c.viewNames[field] = s.Name + "." + g.Names[i]
		}
		if literal {
			c.bindOptionField(field, gv.Elems[i], s.Pos)
			out.Stmts = append(out.Stmts, &ir.Let{Var: field, Value: gv.Elems[i]})
		}
	}
	if !literal {
		out.Stmts = append(out.Stmts, &ir.Destructure{Vars: vars, Value: x, Declare: true})
	}
	return out
}
func (c *checker) groupDestructure(s *syntax.MultiStmt, x ir.Expr) ir.Stmt {
	g, ok := x.Type().(*ir.Group)
	if !ok {
		if x.Type() != ir.Invalid {
			c.errf(s.Pos, "destructuring with { names } needs an argument group")
		}
		return nil
	}
	vars := make([]*ir.Var, len(g.Names))
	for i, t := range g.Types {
		vars[i] = &ir.Var{Name: "_", Type: t}
	}
	seen := map[string]bool{}
	for _, n := range s.Names {
		idx := -1
		for i, name := range g.Names {
			if name == n.Text {
				idx = i
			}
		}
		if seen[n.Text] {
			c.errf(n.Pos, "%s appears twice", n.Text)
		}
		seen[n.Text] = true
		if idx < 0 {
			c.errf(n.Pos, "argument group has no field %s", n.Text)
			continue
		}
		if s.Define {
			vars[idx] = c.declare(n.Text, n.Pos, g.Types[idx], false)
		} else {
			vi := c.lookup(n.Text)
			if vi == nil {
				c.errf(n.Pos, "%s does not exist; use :=", n.Text)
				continue
			}
			if (vi.fixed && c.st.initialization[vi.v] != unassigned || vi.v.Param) && !c.replaceParam(vi.v) {
				c.errf(n.Pos, "%s cannot be reassigned", n.Text)
			}
			c.globalAccess(vi, n.Pos)
			c.assignable(&ir.Const{T: g.Types[idx]}, vi.v.Type, n.Pos)
			vi.v.Reassigned = true
			delete(c.st.moved, vi.v)
			c.markInitialized(vi.v)
			c.invalidate(vi.v)
			vars[idx] = vi.v
		}
	}
	x = c.bindGroupFields(x, vars, s.Pos, s.Define)
	return &ir.Destructure{Vars: vars, Value: c.consume(x, transferPurpose{kind: moveDestructure}, s.Pos), Declare: s.Define}
}
func (c *checker) bindGroupFields(x ir.Expr, vars []*ir.Var, pos syntax.Pos, declare bool) ir.Expr {
	x = c.keepGroupFields(x, vars, pos)
	for i, v := range vars {
		if g, ok := x.(*ir.GroupValue); ok && i < len(g.Elems) && v.Name != "_" {
			c.bindOptionField(v, g.Elems[i], pos)
		}
		if v.Name == "_" || !declare && !v.IsView {
			continue
		}
		b, loans := c.groupFieldView(x, i)
		if b == nil && v.IsView {
			v.MixedView = true
			c.st.releaseView(v)
		}
		c.bindViewResult(v, b, c.callLoans(x, pos, i, loans), pos)
	}
	return x
}

func (c *checker) blockExpr(e *syntax.BlockExpr, want ir.Type) ir.Expr {
	return c.blockValue(e, want, true)
}
func (c *checker) blockValue(e *syntax.BlockExpr, want ir.Type, required bool) ir.Expr {
	if required && e.Body.Label == "" && e.Body.Rescue == nil && len(e.Body.Stmts) == 1 {
		if r, ok := e.Body.Stmts[0].(*syntax.ReturnStmt); ok && r.Label == "" && !r.Function {
			if _, ok := unparen(r.Value).(*syntax.Call); ok {
				c.warnf(e.Pos, "unnecessary braces; use the call directly")
			}
		}
	}
	explicit := want
	if want == ir.Invalid && !e.Body.Effect {
		want = c.switchHint(&syntax.SwitchExpr{Branches: []*syntax.SwitchBranch{{Body: e.Body}}})
	}
	ctx := c.returnContext(e.Body.Label, want, !e.Body.Effect, false, e.Pos)
	ctx.valueRequired = required
	ctx.returnsView = c.viewExprs[e]
	ctx.explicit = explicit != ir.Invalid
	body := c.block(e.Body)
	c.finishValue(ctx, body, explicit, e.Pos, "block can finish without a value", !required)
	c.closeReturn(ctx)
	return c.finishBlockExpr(ctx, &ir.BlockExpr{T: ctx.want, Body: body, Label: ctx.label, ValueOrError: valueOrErrorReturns(ctx)})
}
func (c *checker) blockExit(s *syntax.ReturnStmt) ir.Stmt {
	ctx := c.blockReturn
	r := &ir.Return{Label: ctx.label}
	if ctx.checked {
		if call, ok := unparen(s.Value).(*syntax.Call); ok && c.isOutputCall(call) {
			print := c.printStmt(call)
			end := c.blockExit(&syntax.ReturnStmt{Pos: s.Pos})
			return &ir.Sequence{Stmts: []ir.Stmt{print, end}}
		}
	}
	if s.Value == nil {
		if !ctx.valueRequired && ctx.want == ir.Invalid {
			ctx.want = ir.Void
		}
		if ctx == c.taskReturn && ctx.want == ir.Invalid {
			ctx.want = ir.Void
		}
		if ctx.want != ir.Void {
			if ctx.branch {
				c.errf(s.Pos, "this branch needs a value: return value")
			} else {
				c.errf(s.Pos, "this block needs return with a value")
			}
		}
	} else {
		want := ctx.want
		if !ctx.explicit {
			switch unparen(s.Value).(type) {
			case *syntax.IfExpr, *syntax.ForExpr, *syntax.BlockExpr, *syntax.UnsafeExpr, *syntax.SwitchExpr:
				want = ir.Invalid
			}
		}
		if tuple, ok := s.Value.(*syntax.TupleExpr); ok && want == ir.Invalid {
			elems := make([]ir.Type, len(tuple.Elems))
			for i := range elems {
				elems[i] = ir.Invalid
			}
			want = ir.TupleOf(elems...)
		}
		closeViewExpr := c.openViewExpr(s.Value, want, ctx.returnsView)
		r.Value = c.expr(s.Value, want)
		closeViewExpr()
		if ctx.want == ir.Void && !((ctx.checked || ctx.directTask) && r.Value.Type() == ir.Void) {
			c.errf(s.Pos, "this scope returns nothing; remove the value")
		}
		if ctx.want == ir.Invalid && r.Value.Type() != ir.Never {
			ctx.want = r.Value.Type()
		}
		if !ctx.explicit {
			ctx.want = joinValueType(ctx.want, r.Value.Type())
		}
		c.assignable(r.Value, ctx.want, s.Pos)
		if deps := c.memoryDeps(r.Value); len(deps) != 0 {
			for _, dep := range deps {
				if !dep.staticMemory {
					c.memoryVisible(dep, ctx.scope, s.Pos)
				}
			}
			if ctx == c.taskReturn {
				c.errf(s.Pos, "task cannot return an owner backed by borrowed memory")
			}
			r.Value = c.consume(r.Value, transferPurpose{kind: moveBlock}, s.Pos)
		} else if ctx.returnsView && canReturnView(ctx.want) && r.Value.Type() == ctx.want {
			var view *ir.BorrowResult
			r.Value, view = c.returnedView(r.Value, s.Value.ExprPos(), false)
			if r.Value.Type() != ir.Never {
				ctx.views = append(ctx.views, returnedBorrow{pos: s.Value.ExprPos(), view: view, stmt: r})
			}
		} else if _, tuple := r.Value.(*ir.TupleValue); !tuple {
			owner := transferPurpose{kind: moveBlock}
			if ctx == c.taskReturn {
				owner = transferPurpose{kind: moveReturn}
			}
			if ctx != c.taskReturn && ir.LazyCursorElem(r.Value.Type()) != nil {
				for _, dep := range c.cursorDeps(r.Value) {
					c.cursorSourceVisible(dep, ctx.scope, s.Pos)
				}
				r.Value = c.consumeCursor(r.Value, owner, s.Pos)
			} else {
				r.Value = c.consume(r.Value, owner, s.Pos)
			}
		}
	}
	ctx.returns = append(ctx.returns, r)
	if !c.st.dead && r.Value != nil && r.Value.Type().Kind() == ir.KAsync {
		ctx.taskOrigins = append(ctx.taskOrigins, c.unwaitedTaskOrigins(r.Value)...)
	}
	if !c.st.dead {
		c.checkCleanup(ctx.scope)
		if r.Value != nil && r.Value.Type() != ir.Never && r.Value.Type() != ir.Void && r.Value.Type() != ir.Invalid {
			ctx.hasValue = true
		}
		ctx.exits = append(ctx.exits, c.st.liveCopy())
	}
	c.st.dead = true
	return r
}

func (c *checker) groupCallArgs(a syntax.Expr, slot int, call *ir.Call, argument func(ir.Expr, string, syntax.Pos) ir.Expr) {
	s := c.slots[call.Func][slot]
	values := map[string]syntax.Expr{}
	refs := map[string]ir.Expr{}
	pos := a.ExprPos()
	if lit, ok := unparen(a).(*syntax.GroupLit); ok {
		for _, f := range lit.Fields {
			if values[f.Name] != nil {
				c.errf(f.Pos, "duplicate field %s", f.Name)
			}
			values[f.Name] = f.Value
		}
	} else if spread, ok := unparen(a).(*syntax.Spread); ok {
		source := c.placeExpr(spread.X)
		st, ok := source.Type().(*ir.Struct)
		if !ok {
			c.errf(pos, "use ... with a struct to spread it into an argument group")
			call.Args = append(call.Args, makeBad(len(s.vars))...)
			return
		}
		c.push()
		defer c.pop()
		source = c.spreadSource(source, call, pos)
		for _, f := range st.Fields {
			c.memberVisible(f.Vis, st, pos, "field "+f.Name)
			if st.Module != c.module {
				c.typeVisible(f.Type, pos)
			}
			refs[f.Name] = &ir.FieldRef{X: source, Field: f}
		}
	} else if g, ok := c.groupBinding(a); ok {
		for i, n := range g.T.Names {
			refs[n] = g.Elems[i]
		}
	} else {
		x := c.expr(a, ir.Invalid)
		g, ok := x.Type().(*ir.Group)
		if !ok {
			c.errf(pos, "expected an argument group; use { fields }")
			call.Args = append(call.Args, makeBad(len(s.vars))...)
			return
		}
		v := &ir.Var{Name: c.freshName("forward"), Type: g}
		call.Prepare = append(call.Prepare, ir.CallPreparation{At: len(call.Args), Binding: &ir.Let{Var: v, Value: c.consume(x, transferPurpose{kind: movePreparedArgument}, pos)}})
		for i, n := range g.Names {
			refs[n] = &ir.FieldRef{X: &ir.VarRef{Var: v}, Field: &ir.Field{Name: fmt.Sprint(i), Type: g.Types[i]}}
		}
	}
	for i, n := range s.group.Names {
		p := s.vars[i]
		var x ir.Expr
		synthesized := false
		if e := values[n]; e != nil {
			x = c.paramExpr(e, p)
			delete(values, n)
		} else if refs[n] != nil {
			x = refs[n]
			delete(refs, n)
			if v, path := place(x); v != nil {
				c.usePath(v, path, pos)
				c.checkLoans(v, path, "", pos)
			}
		} else if s.fields[i].Default != nil {
			x = c.parameterDefault(call.Func, slot, i, s.fields[i].Default, p.Type, call)
			synthesized = true
		} else if s.fields[i].Optional {
			x = &ir.Nil{T: p.Type}
			synthesized = true
		} else {
			c.errf(pos, "missing field %s", n)
			x = bad
		}
		x = c.arrayArgumentView(x, p, pos)
		c.assignable(x, p.Type, pos)
		if o, ok := p.Type.(*ir.Optional); ok && x.Type() == o.Elem {
			x = &ir.Some{X: x}
		}
		if synthesized && p.Mode == "&" {
			x = &ir.MutableTemp{X: x}
		}
		call.Args = append(call.Args, argument(x, p.Mode, pos))
	}
	for n, e := range values {
		c.errf(pos, "extra field: %s", n)
		c.expr(e, ir.Invalid)
	}
	for n := range refs {
		c.errf(pos, "extra field: %s", n)
	}
}

// Keep the original place for field loans and moves, evaluating calls and indices once.
func (c *checker) spreadSource(x ir.Expr, call *ir.Call, pos syntax.Pos) ir.Expr {
	prepare := func(value ir.Expr) ir.Expr {
		v := c.declare(c.freshName("spread"), pos, value.Type(), false)
		call.Prepare = append(call.Prepare, ir.CallPreparation{At: len(call.Args), Binding: &ir.Let{Var: v, Value: value}})
		return &ir.VarRef{Var: v}
	}
	switch x := x.(type) {
	case *ir.VarRef, *ir.ConstantRef:
		return x
	case *ir.FieldRef:
		x.X = c.spreadSource(x.X, call, pos)
		return x
	case *ir.Unwrap:
		x.X = c.spreadSource(x.X, call, pos)
		return x
	case *ir.Index:
		x.X = c.spreadSource(x.X, call, pos)
		x.At = prepare(x.At)
		return x
	default:
		return prepare(c.consume(x, transferPurpose{kind: movePreparedArgument}, pos))
	}
}

func borrowsCallTemporary(call *ir.Call, borrow *ir.BorrowResult) bool {
	if borrow == nil {
		return false
	}
	for _, field := range borrow.Fields {
		if borrowsCallTemporary(call, field) {
			return true
		}
	}
	for _, index := range borrow.Sources {
		if index < 0 || index >= len(call.Args) {
			continue
		}
		owner := root(call.Args[index])
		for _, prep := range call.Prepare {
			if prep.Binding.Var == owner {
				return true
			}
		}
	}
	return false
}

func (c *checker) freshName(kind string) string {
	for {
		c.serial++
		n := fmt.Sprintf("__zr_%s_%d", kind, c.serial)
		if !c.reserved[n] {
			c.reserved[n] = true
			return n
		}
	}
}

// Reservar nombres de origen antes de generar variables aplanadas y etiquetas.
func (c *checker) reserveSyntax(x any) {
	seen := map[uintptr]bool{}
	var walk func(reflect.Value)
	walk = func(v reflect.Value) {
		if !v.IsValid() {
			return
		}
		switch v.Kind() {
		case reflect.Pointer, reflect.Interface:
			if v.Kind() == reflect.Pointer && !v.IsNil() {
				p := v.Pointer()
				if seen[p] {
					return
				}
				seen[p] = true
			}
			if !v.IsNil() {
				walk(v.Elem())
			}
		case reflect.Struct:
			for i := 0; i < v.NumField(); i++ {
				walk(v.Field(i))
			}
		case reflect.Slice:
			for i := 0; i < v.Len(); i++ {
				walk(v.Index(i))
			}
		case reflect.String:
			c.reserved[v.String()] = true
		}
	}
	walk(reflect.ValueOf(x))
}
func (c *checker) groupAssign(s *syntax.AssignStmt, vi *varInfo) ir.Stmt {
	if s.Op != syntax.ASSIGN {
		c.errf(s.Pos, "an argument group can only be assigned with =")
		return nil
	}
	if vi.fixed || vi.v.Param {
		c.errf(s.Pos, "%s cannot be reassigned", vi.v.Name)
	}
	x := c.expr(s.Value, vi.v.Type)
	c.assignable(x, vi.v.Type, s.Pos)
	x = c.consume(x, assignmentTo(vi.v.Name), s.Pos)
	out := &ir.Destructure{Value: x, Declare: false}
	for _, field := range vi.group.Elems {
		ref := field.(*ir.VarRef)
		ref.Var.Reassigned = true
		delete(c.st.moved, ref.Var)
		delete(c.st.holes, ref.Var)
		c.invalidate(ref.Var)
		out.Vars = append(out.Vars, ref.Var)
	}
	out.Value = c.bindGroupFields(x, out.Vars, s.Value.ExprPos(), false)
	return out
}

func (c *checker) paramExpr(a syntax.Expr, p *ir.Var) ir.Expr {
	x := c.expr(a, p.Type)
	if p.Mode != "&" || p.Type.Kind() != ir.KOptional {
		return x
	}
	if id, ok := unparen(a).(*syntax.Ident); ok {
		if vi := c.lookup(id.Name); vi != nil && vi.v.Type == p.Type {
			return &ir.VarRef{Var: vi.v}
		}
	}
	if sel, ok := unparen(a).(*syntax.Selector); ok {
		if g, ok := c.groupBinding(sel.X); ok {
			for i, n := range g.T.Names {
				if n == sel.Name && g.Elems[i].Type() == p.Type {
					return g.Elems[i]
				}
			}
		}
	}
	return x
}

func (c *checker) parameterDefault(fn *ir.Func, slot, field int, e syntax.Expr, t ir.Type, call *ir.Call) ir.Expr {
	slots := c.slots[fn]
	s := slots[slot]
	if s.group != nil && s.context == nil {
		return c.defaultFrom(s.owner, nil, e, t)
	}
	params := &scope{vars: map[string]*varInfo{}}
	var prefix []*ir.Var
	for i, s := range slots[:slot+1] {
		limit := len(s.vars)
		if i == slot {
			limit = field
		}
		g := &ir.GroupValue{}
		for _, p := range s.vars[:limit] {
			v := &ir.Var{Name: p.Name, Type: p.Type, Param: true}
			_, v.Generic = v.Type.(*ir.TypeParam)
			prefix = append(prefix, v)
			if p.Name != "_" {
				params.vars[p.Name] = &varInfo{v: v, pos: s.pos, fixed: true}
			}
			g.Elems = append(g.Elems, &ir.VarRef{Var: v})
		}
		if s.group != nil && s.name != "" && s.name != "_" && limit > 0 {
			g.T = ir.GroupOf(s.group.Names[:limit], s.group.Types[:limit])
			v := &ir.Var{Name: s.name, Type: g.T, Param: true}
			params.vars[s.name] = &varInfo{v: v, group: g, pos: s.pos, fixed: true}
		}
	}
	owner := s.owner
	x := c.checkDefault(owner, fn, e, t, params, s.vars[field].Mode == "*")
	if call == nil || x.Type() == ir.Invalid {
		return x
	}
	used := map[*ir.Var]bool{}
	ir.Walk(x, func(n any) bool {
		if r, ok := n.(*ir.VarRef); ok {
			used[r.Var] = true
		}
		return true
	})
	var inputs []*ir.Var
	var args []ir.Expr
	for i, p := range prefix {
		if !used[p] {
			continue
		}
		if call.ArgTemps == nil {
			call.ArgTemps = map[int]*ir.Var{}
		}
		v := call.ArgTemps[i]
		if v == nil {
			param := fn.Params[i]
			v = &ir.Var{Name: c.freshName("arg"), Type: param.Type, Param: param.Mode != "*", Mode: param.Mode, Generic: param.Generic}
			v.Borrowed = param.Generic && ir.IsCopy(param.Type) && param.Mode != "*"
			call.ArgTemps[i] = v
		}
		inputs = append(inputs, p)
		args = append(args, &ir.VarRef{Var: v})
	}
	if len(inputs) == 0 {
		return c.emitDefault(owner, e, t, x)
	}
	if source, ok := x.(*ir.VarRef); ok && len(inputs) == 1 && source.Var == inputs[0] && extendedViewType(t) {
		return args[0]
	}
	return &ir.Call{Func: owner.defaultHelper(e, t, inputs, x), Args: args}
}

func (c *checker) defaultFrom(owner *checker, context *ir.Func, e syntax.Expr, t ir.Type) ir.Expr {
	if owner == nil {
		owner = c
	}
	return c.emitDefault(owner, e, t, c.checkDefault(owner, context, e, t, nil, false))
}

func (c *checker) checkDefault(owner *checker, context *ir.Func, e syntax.Expr, t ir.Type, params *scope, ownedArray bool) ir.Expr {
	prior, priorTypes, priorConcrete := owner.fn, owner.typeParams, owner.concreteTypes
	owner.fn = context
	owner.typeParams, owner.concreteTypes = nil, nil
	if context != nil {
		owner.typeParams = owner.functionTypes(context)
		owner.concreteTypes = map[string]ir.Type{}
		if st, ok := context.Owner.(*ir.Struct); ok && st.Base != nil {
			for i, p := range st.Base.TypeParams {
				owner.concreteTypes[p.Name] = st.Args[i]
			}
		}
		for i, a := range context.TypeArgs {
			owner.concreteTypes[context.TypeParams[i].Name] = a
		}
	}
	defer func() {
		owner.fn, owner.typeParams, owner.concreteTypes = prior, priorTypes, priorConcrete
	}()
	n := len(owner.errs)
	x := owner.defaultExpr(e, t, params, ownedArray)
	owner.assignable(x, t, e.ExprPos())
	if len(owner.errs) > n {
		x = bad
	}
	if owner != c {
		c.errs = append(c.errs, owner.errs[n:]...)
		owner.errs = owner.errs[:n]
	}
	return x
}

func (c *checker) emitDefault(owner *checker, e syntax.Expr, t ir.Type, x ir.Expr) ir.Expr {
	if owner == c || x.Type() == ir.Invalid {
		return x
	}
	switch x.(type) {
	case *ir.Const, *ir.Str, *ir.EnumCase, *ir.Nil:
		return x
	}
	return &ir.Call{Func: owner.defaultHelper(e, t, nil, x)}
}

func (c *checker) defaultHelper(e syntax.Expr, t ir.Type, params []*ir.Var, x ir.Expr) *ir.Func {
	types := make([]ir.Type, len(params))
	for i, p := range params {
		types[i] = p.Type
	}
	key := defaultHelperKey{e, ir.TupleOf(types...), t}
	if fn := c.defaultHelpers[key]; fn != nil {
		return fn
	}
	fn := &ir.Func{
		Name: c.freshName("default"), Module: c.module, Vis: "itn",
		Params: params, Ret: t, TypeParams: freeTypeParams(append(types, t)),
		Body: &ir.Block{Stmts: []ir.Stmt{&ir.Return{Value: x}}},
	}
	c.defaultHelpers[key] = fn
	c.module.Defaults = append(c.module.Defaults, fn)
	return fn
}
