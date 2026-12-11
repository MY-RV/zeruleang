package check

import (
	"reflect"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) yieldConstructor(call *syntax.Call, sel *syntax.Selector, want ir.Type) (ir.Expr, bool) {
	base := sel.X
	var args []*syntax.TypeExpr
	if app, ok := base.(*syntax.TypeApply); ok {
		base, args = app.X, app.Args
	}
	id, ok := base.(*syntax.Ident)
	if !ok || id.Name != "Yield" {
		return nil, false
	}
	if sel.Name != "new" {
		c.errf(sel.Pos, "Yield no tiene la función asociada %s; usa :new()", sel.Name)
		return bad, true
	}
	var t *ir.Yield
	if len(args) == 1 {
		t = ir.YieldOf(c.resolveType(args[0]))
	} else if len(args) == 0 {
		t, _ = want.(*ir.Yield)
	}
	if t == nil {
		c.errf(sel.Pos, "Yield pide un tipo: usa Yield<T>:new(…)")
		return bad, true
	}
	if t.Elem == ir.Void || t.Elem == ir.Never || t.Elem.Kind() == ir.KGroup {
		c.errf(sel.Pos, "Yield necesita un tipo de valor para sus elementos")
		return bad, true
	}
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

func (c *checker) yieldNext(call *syntax.Call, sel *syntax.Selector, recv ir.Expr, t *ir.Yield) ir.Expr {
	if v, path := place(recv); v != nil {
		c.checkLoans(v, path, "", sel.Pos)
	}
	if len(call.Args) != 0 {
		c.errf(call.Pos, "next() pide 0 argumento(s), recibió %d", len(call.Args))
	}
	return &ir.YieldNext{X: recv, T: ir.OptionalOf(t.Elem)}
}

func (c *checker) generator(body *syntax.Block, t *ir.Yield, pos syntax.Pos) ir.Expr {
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
		if v.Param && v.Mode != "*" && (v.Type.Kind() == ir.KStruct || !ir.IsCopy(v.Type) || v.Generic) || !ir.IsCopy(v.Type) && (v.Borrowed || v.IsView) {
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
			view, deps := c.viewOf(&ir.VarRef{Var: v})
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

func (c *checker) yieldCallHint(call *syntax.Call) ir.Type {
	sel, ok := call.Fun.(*syntax.Selector)
	if !ok {
		return nil
	}
	if sel.Associated {
		if app, ok := sel.X.(*syntax.TypeApply); ok && sel.Name == "new" && len(app.Args) == 1 {
			if id, ok := app.X.(*syntax.Ident); ok && id.Name == "Yield" {
				return ir.YieldOf(c.resolveType(app.Args[0]))
			}
		}
	} else if sel.Name == "next" {
		if t, ok := c.typeHint(sel.X).(*ir.Yield); ok {
			return ir.OptionalOf(t.Elem)
		}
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
	case *ir.Yield:
		return true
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
