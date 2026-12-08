package check

import (
	"reflect"
	"strconv"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

// Compiler-provided declarations are scoped like ordinary imports. New standard
// modules can register declarations here without consulting the filesystem.
var standardModules = map[string]map[string]string{
	"zr:sync": {"Queue": "Queue", "Topic": "Topic", "CancelToken": "CancelToken"},
	"zr:time": {"Duration": "Duration", "Instant": "Instant"},
}

func (c *checker) standardImport(imp *syntax.ImportDecl, declarations map[string]ir.Declaration) {
	module, ok := standardModules[imp.Path]
	if !ok {
		c.errf(imp.Pos, "módulo estándar desconocido %s; revisa el import", imp.Path)
		return
	}
	if imp.Extend {
		c.errf(imp.Pos, "el módulo %s exporta tipos; usa import en vez de extend", imp.Path)
		return
	}
	if c.standardTypes == nil {
		c.standardTypes = map[string]string{}
	}
	for _, n := range imp.Names {
		flavor := module[n.Name]
		if flavor == "" {
			c.errf(n.Pos, "%s no existe en %s; revisa el nombre importado", n.Name, imp.Path)
			continue
		}
		if n.Alias == "_" {
			continue
		}
		_, primitive := ir.Lookup(n.Alias)
		if declarations[n.Alias] != nil || c.imports[n.Alias] || primitive || prelude[n.Alias] || n.Alias == "this" || n.Alias == "Self" {
			c.errf(n.Pos, "%s ya existe en el módulo; renombra el import con as", n.Alias)
			continue
		}
		c.standardTypes[n.Alias] = flavor
		c.imports[n.Alias] = true
	}
}

func (c *checker) standardType(name string) string {
	if name == "Yield" {
		return "Yield"
	}
	return c.standardTypes[name]
}

func (c *checker) syncConstructor(call *syntax.Call, sel *syntax.Selector, want ir.Type) (ir.Expr, bool) {
	base := sel.X
	var args []*syntax.TypeExpr
	if app, ok := base.(*syntax.TypeApply); ok {
		base, args = app.X, app.Args
	}
	id, ok := base.(*syntax.Ident)
	if !ok {
		return nil, false
	}
	flavor := c.standardType(id.Name)
	if flavor == "" {
		return nil, false
	}
	if flavor == "Duration" || flavor == "Instant" {
		return c.timeConstructor(call, sel, flavor, args), true
	}
	if flavor == "CancelToken" {
		return c.cancelConstructor(call, sel, args), true
	}
	if sel.Name != "new" {
		c.errf(sel.Pos, "%s no tiene la función asociada %s; usa :new()", id.Name, sel.Name)
		return bad, true
	}
	var t *ir.Sync
	if len(args) == 1 {
		t = ir.SyncOf(flavor, c.resolveType(args[0]))
	} else if len(args) == 0 {
		if hint, ok := want.(*ir.Sync); ok && hint.Flavor == flavor {
			t = hint
		}
	}
	if t == nil {
		c.errf(sel.Pos, "%s pide un tipo: usa %s<T>:new(…)", id.Name, id.Name)
		return bad, true
	}
	if t.Elem == ir.Void || t.Elem == ir.Never || t.Elem.Kind() == ir.KGroup {
		c.errf(sel.Pos, "%s necesita un tipo de valor para sus elementos", id.Name)
		return bad, true
	}
	if flavor == "Yield" {
		if len(call.Args) != 1 {
			c.errf(call.Pos, "Yield<T>:new pide una arrow sin parámetros: () => { yield valor }")
			return bad, true
		}
		a, ok := unparen(call.Args[0]).(*syntax.Arrow)
		if !ok || len(a.Params) != 0 || a.Body == nil {
			c.errf(call.Pos, "Yield<T>:new pide una arrow con bloque: () => { yield valor }")
			return bad, true
		}
		if a.Ret != nil && c.resolveType(a.Ret) != ir.Void {
			c.errf(a.Ret.Pos, "la arrow productora no devuelve un valor; quita el tipo de retorno y usa yield")
		}
		return c.generator(a.Body, t, a.Pos), true
	}
	if flavor == "Topic" && !ir.IsCloneable(t.Elem) {
		c.errf(sel.Pos, "Topic necesita elementos que se puedan clonar para todos los suscritos; usa un tipo sin funciones ni Yield")
	}
	out := &ir.SyncNew{T: t, Consume: "first"}
	if len(call.Args) > 1 {
		c.errf(call.Pos, "%s<T>:new recibe un solo space de opciones", id.Name)
		return out, true
	}
	if len(call.Args) == 0 {
		return out, true
	}
	g, ok := unparen(call.Args[0]).(*syntax.GroupLit)
	if !ok {
		if binding, bound := c.groupBinding(call.Args[0]); bound {
			g = &syntax.GroupLit{Pos: call.Args[0].ExprPos()}
			for _, name := range binding.T.Names {
				g.Fields = append(g.Fields, syntax.FieldValue{Pos: g.Pos, Name: name, Value: &syntax.Selector{Pos: g.Pos, X: call.Args[0], Name: name}})
			}
		} else {
			c.errf(call.Args[0].ExprPos(), "%s<T>:new necesita un space de opciones { size, preserve, consume }", id.Name)
			return out, true
		}
	}
	seen := map[string]bool{}
	for _, f := range g.Fields {
		if seen[f.Name] {
			c.errf(f.Pos, "opción %s repetida; déjala una vez", f.Name)
			continue
		}
		seen[f.Name] = true
		out.OptionOrder = append(out.OptionOrder, f.Name)
		switch f.Name {
		case "size":
			if word, ok := staticString(f.Value); ok {
				if word != "unbounded" {
					c.errf(f.Pos, "size necesita u32 o \"unbounded\"")
				} else {
					out.Unbounded = true
				}
				continue
			}
			x := c.expr(f.Value, ir.U32)
			if x.Type() != ir.U32 && x.Type() != ir.Invalid && !syncSizeUnion(x.Type()) {
				c.errf(f.Pos, "size necesita u32 o \"unbounded\", llegó %s", x.Type())
			}
			out.Size = x
		case "preserve":
			word, ok := staticString(f.Value)
			if !ok {
				out.PreserveValue = c.expr(f.Value, ir.Invalid)
				if !syncWordsUnion(out.PreserveValue.Type(), "oldest", "newest") {
					c.errf(f.Pos, "preserve necesita \"oldest\" o \"newest\"; anota la unión de esos literales")
				}
			} else if word != "oldest" && word != "newest" {
				c.errf(f.Pos, "preserve necesita \"oldest\" o \"newest\"")
			} else {
				out.Preserve = word
			}
		case "consume":
			word, ok := staticString(f.Value)
			if !ok {
				out.ConsumeValue = c.expr(f.Value, ir.Invalid)
				if !syncWordsUnion(out.ConsumeValue.Type(), "first", "last") {
					c.errf(f.Pos, "consume necesita \"first\" o \"last\"; anota la unión de esos literales")
				}
			} else if word != "first" && word != "last" {
				c.errf(f.Pos, "consume necesita \"first\" o \"last\"")
			} else {
				out.Consume = word
			}
		default:
			c.errf(f.Pos, "opción desconocida %s; usa size, preserve o consume", f.Name)
		}
	}
	if seen["preserve"] {
		if !seen["size"] {
			c.errf(g.Pos, "preserve necesita size; agrega un tamaño positivo")
		} else if out.Unbounded {
			c.errf(g.Pos, "preserve necesita size acotado y positivo; quita preserve para unbounded")
		} else if n, ok := out.Size.(*ir.Const); ok && n.Type() == ir.U32 {
			if value, err := strconv.ParseInt(strings.ReplaceAll(n.Text, "_", ""), 10, 64); err == nil && value == 0 {
				c.errf(g.Pos, "preserve necesita size positivo; size: 0 es mano a mano")
			}
		} else if out.Size != nil && syncSizeUnion(out.Size.Type()) {
			c.errf(g.Pos, "preserve necesita size u32 acotado; estrecha el tamaño antes de construir")
		}
	}
	return out, true
}

func staticString(e syntax.Expr) (string, bool) {
	s, ok := unparen(e).(*syntax.StringLit)
	if !ok {
		return "", false
	}
	var out strings.Builder
	for _, p := range s.Parts {
		if p.Expr != nil {
			return "", false
		}
		out.WriteString(p.Lit)
	}
	return out.String(), true
}

func syncWordsUnion(t ir.Type, words ...string) bool {
	u, ok := t.(*ir.Union)
	if !ok {
		return t == ir.Invalid
	}
	for _, member := range u.Members {
		literal, ok := member.Literal.(*ir.Str)
		if !ok {
			return false
		}
		valid := false
		for _, word := range words {
			valid = valid || literal.Value == word
		}
		if !valid {
			return false
		}
	}
	return true
}
func syncSizeUnion(t ir.Type) bool {
	u, ok := t.(*ir.Union)
	if !ok {
		return false
	}
	for _, m := range u.Members {
		if m.Type == ir.U32 && m.Literal == nil {
			continue
		}
		if s, ok := m.Literal.(*ir.Str); ok && s.Value == "unbounded" {
			continue
		}
		return false
	}
	return true
}

func (c *checker) syncCall(call *syntax.Call, sel *syntax.Selector, recv ir.Expr, t *ir.Sync) ir.Expr {
	if v, path := place(recv); v != nil {
		c.checkLoans(v, path, "", sel.Pos)
	}
	defer c.hold(recv)()
	out := &ir.SyncCall{X: recv, Name: sel.Name, T: ir.Void}
	arity := 0
	if t.Flavor == "CancelToken" {
		if sel.Name == "cancelled" {
			out.T = ir.Bool
		} else if sel.Name != "cancel" {
			c.errf(sel.Pos, "CancelToken no tiene el método %s; usa cancel() o cancelled()", sel.Name)
			return bad
		}
		if len(call.Args) != 0 {
			c.errf(call.Pos, "%s() no recibe argumentos", sel.Name)
		}
		return out
	}
	switch sel.Name {
	case "post":
		if t.Flavor != "Queue" && t.Flavor != "Topic" {
			c.errf(sel.Pos, "%s no tiene post; usa next()", t)
			return bad
		}
		arity = 1
	case "next":
		if t.Flavor == "Topic" {
			c.errf(sel.Pos, "Topic no toma mensajes; usa view().next() o subscribe(cb)")
			return bad
		}
		out.T = ir.OptionalOf(t.Elem)
	case "close":
		if t.Flavor == "Yield" {
			c.errf(sel.Pos, "Yield no tiene close; termina el recorrido o suelta el iterador")
			return bad
		}
	case "view":
		if t.Flavor != "Topic" {
			c.errf(sel.Pos, "view() solo se usa en Topic")
			return bad
		}
		out.T = ir.SyncOf("View", t.Elem)
	case "subscribe":
		if t.Flavor != "Topic" {
			c.errf(sel.Pos, "subscribe(cb) solo se usa en Topic")
			return bad
		}
		arity = 1
	default:
		c.errf(sel.Pos, "%s no tiene el método %s", t, sel.Name)
		return bad
	}
	if len(call.Args) != arity {
		c.errf(call.Pos, "%s() pide %d argumento(s), recibió %d", sel.Name, arity, len(call.Args))
		return out
	}
	if sel.Name == "post" {
		x := c.ownedExpr(call.Args[0], t.Elem)
		c.assignable(x, t.Elem, call.Pos)
		out.Args = []ir.Expr{c.consume(x, "post", call.Pos)}
	}
	if sel.Name == "subscribe" {
		want := ir.FunctionOf([]*ir.Var{{Type: t.Elem}}, ir.Void, "&")
		x := c.ownedExpr(call.Args[0], want)
		c.assignable(x, want, call.Pos)
		out.Args = []ir.Expr{c.consume(x, "subscribe", call.Pos)}
	}
	return out
}

func (c *checker) generator(body *syntax.Block, t *ir.Sync, pos syntax.Pos) ir.Expr {
	inner, visible := c.taskChecker()
	inner.yieldElem = t.Elem
	inner.escaping = inner.arrowEscapes(body)
	ctx := inner.returnContext("", ir.Void, true, false, pos)
	inner.taskReturn = ctx
	out := &ir.Generator{T: t, Body: inner.block(body), Label: ctx.label, Borrowed: map[*ir.Var]string{}}
	inner.closeReturn(ctx)
	c.errs, c.serial = inner.errs, inner.serial
	seen := map[*ir.Var]bool{}
	if c.cursorExprLoans == nil {
		c.cursorExprLoans = map[ir.Expr][]loan{}
	}
	for _, cap := range inner.arrow.captures {
		v := cap.Var
		if seen[v] || !visible[v] {
			continue
		}
		seen[v] = true
		out.Captures = append(out.Captures, v)
		if v.Param && v.Mode != "*" && (v.Type.Kind() == ir.KStruct || !ir.IsCopy(v.Type) || v.Generic) || !ir.IsCopy(v.Type) && (v.Borrowed || v.ExternalView) {
			mode := ""
			if v.Mode == "&" {
				mode = "&"
			}
			for _, access := range inner.arrow.captures {
				if access.Var == v && access.Mode == "&" {
					mode = "&"
				}
			}
			out.Borrowed[v] = mode
			c.capture(v, mode)
			c.checkLoans(v, "", mode, pos)
			view, deps := c.externalView(&ir.VarRef{Var: v})
			if view != nil && view.Static {
				continue
			}
			if len(deps) == 0 {
				deps = []loan{{v, "", mode}}
			}
			c.cursorExprLoans[out] = append(c.cursorExprLoans[out], deps...)
		} else {
			c.capture(v, "")
			x := &ir.VarRef{Var: v}
			deps := c.cursorDeps(x)
			c.consumeCursor(x, "el Yield", pos)
			c.cursorExprLoans[out] = append(c.cursorExprLoans[out], deps...)
		}
	}
	return out
}

func (c *checker) syncCallHint(call *syntax.Call) ir.Type {
	sel, ok := call.Fun.(*syntax.Selector)
	if !ok {
		return nil
	}
	if sel.Associated {
		base := sel.X
		var args []*syntax.TypeExpr
		if app, ok := base.(*syntax.TypeApply); ok {
			base, args = app.X, app.Args
		}
		if id, ok := base.(*syntax.Ident); ok {
			flavor := c.standardType(id.Name)
			if flavor == "CancelToken" && sel.Name == "new" {
				return ir.SyncOf(flavor, ir.Void)
			}
			if flavor == "Duration" {
				return ir.Duration
			}
			if flavor == "Instant" {
				return ir.Instant
			}
		}
		if id, ok := base.(*syntax.Ident); ok && c.standardType(id.Name) != "" && sel.Name == "new" && len(args) == 1 {
			return ir.SyncOf(c.standardType(id.Name), c.resolveType(args[0]))
		}
		return nil
	}
	if t, ok := c.typeHint(sel.X).(*ir.Time); ok {
		if t == ir.Duration && sel.Name == "millis" {
			return ir.U64
		}
		if t == ir.Instant && sel.Name == "elapsed" {
			return ir.Duration
		}
	}
	t, ok := c.typeHint(sel.X).(*ir.Sync)
	if !ok {
		return nil
	}
	switch sel.Name {
	case "cancelled":
		return ir.Bool
	case "cancel":
		return ir.Void
	case "next":
		return ir.OptionalOf(t.Elem)
	case "view":
		return ir.SyncOf("View", t.Elem)
	case "post", "close", "subscribe":
		return ir.Void
	}
	return nil
}

// A value-returning factory stays a normal function. Flow expressions and scope
// blocks listen to their own returns; yield still belongs to this callable.
func generatorSyntax(body *syntax.Block) bool {
	hasYield, hasValueReturn := false, false
	var walk func(reflect.Value, bool)
	walk = func(v reflect.Value, caught bool) {
		if !v.IsValid() {
			return
		}
		switch v.Kind() {
		case reflect.Interface:
			if !v.IsNil() {
				if v.Type() == reflect.TypeFor[syntax.Expr]() {
					caught = true
				} else if _, scope := v.Interface().(*syntax.Block); scope {
					caught = true
				}
				walk(v.Elem(), caught)
			}
		case reflect.Pointer:
			if v.IsNil() {
				return
			}
			switch n := v.Interface().(type) {
			case *syntax.Arrow, *syntax.TaskExpr:
				return
			case *syntax.IfStmt:
				caught = caught || n.Label != "" || n.Type != nil
			case *syntax.ForStmt:
				caught = caught || n.Label != "" || n.Type != nil
			case *syntax.SwitchExpr:
				caught = caught || n.Label != "" || n.Type != nil
			case *syntax.YieldStmt:
				hasYield = true
			case *syntax.ReturnStmt:
				if n.Value != nil && (n.Function || !caught && n.Label == "") {
					hasValueReturn = true
				}
			}
			walk(v.Elem(), caught)
		case reflect.Struct:
			for i := 0; i < v.NumField(); i++ {
				walk(v.Field(i), caught)
			}
		case reflect.Slice:
			for i := 0; i < v.Len(); i++ {
				walk(v.Index(i), caught)
			}
		}
	}
	walk(reflect.ValueOf(body), false)
	return hasYield || !hasValueReturn
}

func containsOwnedYield(t ir.Type, seen map[ir.Type]bool) bool {
	if t == nil || seen[t] {
		return false
	}
	seen[t] = true
	switch t := t.(type) {
	case *ir.Sync:
		return t.Flavor == "Yield"
	case *ir.Iterator:
		return t.Waiting
	case *ir.Array:
		return containsOwnedYield(t.Elem, seen)
	case *ir.Optional:
		return containsOwnedYield(t.Elem, seen)
	case *ir.Struct:
		for _, f := range t.Fields {
			if containsOwnedYield(f.Type, seen) {
				return true
			}
		}
	case *ir.Tuple:
		for _, e := range t.Elems {
			if containsOwnedYield(e, seen) {
				return true
			}
		}
	case *ir.Group:
		for _, e := range t.Types {
			if containsOwnedYield(e, seen) {
				return true
			}
		}
	case *ir.Union:
		for _, m := range t.Members {
			if containsOwnedYield(m.Type, seen) {
				return true
			}
		}
	}
	return false
}
