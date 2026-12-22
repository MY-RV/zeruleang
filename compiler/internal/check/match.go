package check

import (
	"fmt"
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
	"math/big"
	"strconv"
	"strings"
)

func switchKey(x ir.Expr) (string, bool) {
	switch x := x.(type) {
	case *ir.UnionValue:
		if x.X != nil {
			key, ok := switchKey(x.X)
			return fmt.Sprintf("union:%d:%s", x.Index, key), ok
		}
		return fmt.Sprintf("union:%d", x.Index), true
	case *ir.EnumCase:
		return x.Enum.Name + "." + x.Name, true
	case *ir.Str:
		return "string:" + x.Value, true
	case *ir.Const:
		if ir.IsInt(x.T) {
			n, ok := new(big.Int).SetString(strings.ReplaceAll(x.Text, "_", ""), 10)
			if ok {
				return n.String(), true
			}
			return "", false
		}
		if ir.IsFloat(x.T) {
			bits := 64
			if x.T == ir.F32 {
				bits = 32
			}
			n, err := strconv.ParseFloat(strings.ReplaceAll(x.Text, "_", ""), bits)
			if err != nil {
				return "", false
			}
			if n == 0 {
				return "0", true
			}
			return strconv.FormatFloat(n, 'g', -1, bits), true
		}
		if x.T == ir.Bool || x.T == ir.Rune {
			return x.Text, true
		}
	}
	return "", false
}

func (c *checker) switchExpr(s *syntax.SwitchExpr, want ir.Type, value bool) ir.Expr {
	required := value
	if s.Label != "" && !value {
		hint := c.switchHint(s)
		if hint != ir.Invalid && hint != ir.Void || taskSwitchHasValue(s) {
			value = true
			want = ir.Invalid
		}
	}
	if s.Type != nil {
		want = c.resolveType(s.Type)
	}
	explicit := want
	out := &ir.Switch{Subject: c.expr(s.Subject, ir.Invalid), T: ir.Void}
	t := out.Subject.Type()
	optional, _ := t.(*ir.Optional)
	id, _ := unparen(s.Subject).(*syntax.Ident)
	if optional != nil {
		if id == nil {
			c.errf(s.Subject.ExprPos(), "para estrechar un opcional con match, guarda el valor en una variable")
		}
		if u, ok := optional.Elem.(*ir.Union); ok {
			t = u
		}
	} else if t != ir.Invalid && t.Kind() != ir.KEnum && t.Kind() != ir.KUnion && !ir.IsNumeric(t) && t != ir.String && t != ir.Bool && t != ir.Rune {
		c.errf(s.Subject.ExprPos(), "match necesita un enum, unión, opcional, número, text, bool o rune; llegó %s", t)
	}
	before := c.st.copy()
	var failed *flowState
	if s.Rescue != nil {
		failed = before.liveCopy()
		c.failureFrames = append(c.failureFrames, failed)
	}
	seen := map[string]bool{}
	hasElse := false
	var ends []*flowState
	prior := c.blockReturn
	transport := !value && prior != nil && prior.implicit && prior.want != ir.Void
	defer func() { c.closeReturn(c.blockReturn); c.blockReturn = prior }()
	if value && want == ir.Invalid {
		want = c.switchHint(s)
	}
	if !value {
		want = ir.Void
	}
	ctx := c.returnContext(s.Label, want, value || s.Label != "", true, s.Pos)
	ctx.returnsView = c.viewExprs[s]
	ctx.valueRequired = required
	ctx.explicit = explicit != ir.Invalid
	ctx.switchScope = true
	ctx.depth--
	out.Label = ctx.label
	for _, b := range s.Branches {
		branch := &ir.SwitchBranch{Else: b.Else}
		c.push()
		c.blockScopes = append(c.blockScopes, c.freshName("branch"))
		loanCount := len(c.loans)
		c.st = before.copy()
		if optional != nil && id != nil {
			if present, known := optionalBranchPresence(s, b); known {
				c.presence(id, present)
			}
		}
		if b.Else {
			if hasElse {
				c.errf(b.Pos, "else repetido; escríbelo una vez")
			}
			hasElse = true
			if optional != nil {
				if i, member := c.optionalRemainder(s, optional); member != nil {
					branch.Members = []int{i}
					c.bindUnionBranch(s, b, branch, member)
				}
			}
		} else {
			for _, k := range b.Keys {
				if optional != nil && c.optionalMatchKey(k, optional, branch, seen) {
					continue
				}
				if u, ok := t.(*ir.Union); ok {
					if te := c.unionCaseType(k); te != nil {
						mt := c.resolveType(te)
						index := -1
						for i, m := range u.Members {
							if m.Type == mt && m.Literal == nil {
								index = i
								break
							}
						}
						if index < 0 {
							c.errf(k.ExprPos(), "%s no es un caso de esta unión", mt)
							continue
						}
						key := fmt.Sprintf("union:%d", index)
						if seen[key] {
							c.errf(k.ExprPos(), "clave repetida en match; quita el duplicado")
						}
						seen[key] = true
						branch.Members = append(branch.Members, index)
						if len(b.Keys) == 1 {
							c.bindUnionBranch(s, b, branch, mt)
						}
						continue
					}
				}
				if _, ok := k.(*syntax.TypeExpr); ok {
					c.errf(k.ExprPos(), "una rama de tipo necesita una unión")
					continue
				}
				var x ir.Expr
				// Como Java: en un switch de enum basta el nombre del caso (High =>).
				if en, ok := t.(*ir.Enum); ok {
					if id, ok := k.(*syntax.Ident); ok {
						if ec := en.Case(id.Name); ec != nil {
							x = ec
						} else {
							c.errf(id.Pos, "%s no es un caso de %s", id.Name, en.Name)
							x = bad
						}
					}
				}
				if x == nil {
					x = c.expr(k, t)
				}
				c.assignable(x, t, k.ExprPos())
				key, ok := switchKey(x)
				if !ok && x.Type() != ir.Invalid {
					c.errf(k.ExprPos(), "la clave del match debe ser un literal, un caso de enum o un tipo de la unión")
				}
				if ok && x.Type() == t {
					if seen[key] {
						c.errf(k.ExprPos(), "clave %s repetida en match; quita el duplicado", key)
					}
					seen[key] = true
				}
				branch.Keys = append(branch.Keys, x)
			}
		}
		if b.Body != nil {
			branch.Body = c.block(b.Body)

		} else if transport {
			branch.Body = &ir.Block{Stmts: []ir.Stmt{c.stmt(&syntax.ReturnStmt{Pos: b.Pos, Value: b.Value})}}
		} else if value {
			branch.Body = &ir.Block{Stmts: []ir.Stmt{c.blockExit(&syntax.ReturnStmt{Pos: b.Pos, Value: b.Value})}}
		} else {
			branch.Body = &ir.Block{}
			// Una rama de efecto admite expresiones; las llamadas de salida son instrucciones.
			if call, ok := b.Value.(*syntax.Call); ok {
				if print := c.printStmt(call); print != nil {
					branch.Body.Stmts = append(branch.Body.Stmts, print)
				} else {
					branch.Body.Stmts = append(branch.Body.Stmts, &ir.ExprStmt{X: c.expr(b.Value, ir.Invalid)})
				}
			} else {
				branch.Body.Stmts = append(branch.Body.Stmts, &ir.ExprStmt{X: c.expr(b.Value, ir.Invalid)})
			}
		}
		branch.Body.Diverges = c.st.dead
		c.loans = c.loans[:loanCount]
		c.blockScopes = c.blockScopes[:len(c.blockScopes)-1]
		c.pop()
		ends = append(ends, c.st)
		out.Branches = append(out.Branches, branch)
	}
	missing := []string{}
	if !hasElse {
		if optional != nil {
			if !seen["nil"] {
				missing = append(missing, "nil")
			}
			if optional.Elem.Kind() != ir.KUnion && !seen["present"] {
				missing = append(missing, optional.Elem.String())
			}
		}
		if en, ok := t.(*ir.Enum); ok {
			for _, ec := range en.Cases {
				key, _ := switchKey(ec)
				if !seen[key] {
					missing = append(missing, key)
				}
			}
		}

		if u, ok := t.(*ir.Union); ok {
			for i, m := range u.Members {
				if !seen[fmt.Sprintf("union:%d", i)] {
					name := m.Type.String()
					if m.Literal != nil {
						name, _ = switchKey(m.Literal)
					}
					missing = append(missing, name)
				}
			}
		}
		if t == ir.Bool {
			for _, key := range []string{"true", "false"} {
				if !seen[key] {
					missing = append(missing, key)
				}
			}
		}
		if len(missing) > 0 {
			c.errf(s.Pos, "match no cubre %s; agrega las ramas o else", strings.Join(missing, ", "))
		}

	}
	out.Exhaustive = hasElse || (optional != nil || t.Kind() == ir.KEnum || t.Kind() == ir.KUnion || t == ir.Bool) && len(missing) == 0
	if !out.Exhaustive {
		ends = append(ends, before)
	}
	c.st = merge(ends...)

	if s.Rescue != nil {
		normal := c.st
		c.failureFrames = c.failureFrames[:len(c.failureFrames)-1]
		c.st = failed
		c.push()
		e := c.declare(s.Rescue.Name, s.Rescue.Pos, c.errorType, true)
		out.Rescue = &ir.Rescue{Error: e, Body: c.block(s.Rescue.Body)}

		c.pop()
		c.st = merge(normal, c.st)

	}
	if value {
		body := &ir.Block{}
		c.finishValue(ctx, body, explicit, s.Pos, "el match tiene una rama, rescue o caso sin valor", !required)
		out.T = ctx.want
		out.ValueOrError = valueOrErrorReturns(ctx)
		if len(body.Stmts) > 0 {
			out.Fallback = body.Stmts[0].(*ir.Return).Value
		}
	} else {
		c.st = merge(append([]*flowState{c.st}, ctx.exits...)...)
	}

	if out.Rescue != nil {
		for _, branch := range out.Branches {
			branch.Body = &ir.Block{Stmts: []ir.Stmt{branch.Body}, Rescue: out.Rescue, Diverges: branch.Body.Diverges && out.Rescue.Body.Diverges}
		}
		out.Rescue = nil
	}
	return c.finishBlockExpr(ctx, out)
}

func (c *checker) unionCaseType(key syntax.Expr) *syntax.TypeExpr {
	if t, ok := key.(*syntax.TypeExpr); ok {
		return t
	}
	name, ok := switchPath(key)
	if !ok {
		return nil
	}
	short, _ := qualifiedType(name)
	_, primitive := ir.Lookup(short)
	if primitive || c.namedStruct(name) != nil || c.enums[name] != nil || c.interfaces[name] != nil || c.aliases[name] != nil {
		return &syntax.TypeExpr{Pos: key.ExprPos(), Name: name}
	}
	return nil
}

func switchPath(e syntax.Expr) (string, bool) {
	switch e := unparen(e).(type) {
	case *syntax.Ident:
		return e.Name, true
	case *syntax.Selector:
		if !e.Associated && !e.Optional {
			if prefix, ok := switchPath(e.X); ok {
				return prefix + "." + e.Name, true
			}
		}
	}
	return "", false
}

func (c *checker) narrowed(key fieldPlace) *ir.Var {
	for scope := c.scope; scope != nil; scope = scope.parent {
		if v := scope.narrowed[key]; v != nil {
			if key.path != "" && v.Borrowed && c.st.unionFields[key] != v {
				return nil
			}
			return v
		}
	}
	return nil
}

// Una rama tipada da contexto a los literales de las otras, sin evaluarlas antes.
func (c *checker) switchHint(s *syntax.SwitchExpr) ir.Type {
	var values []syntax.Expr
	headerHint := ir.Invalid
	hints := map[syntax.Expr]ir.Type{}
	add := func(x syntax.Expr) { values = append(values, x); hints[x] = c.typeHint(x) }
	bind := func(name string, t ir.Type) {
		if name != "" {
			c.scope.vars[name] = &varInfo{v: &ir.Var{Name: name, Type: t}, fixed: true}
		}
	}
	var block func(*syntax.Block)
	var stmt func(syntax.Stmt)
	stmt = func(st syntax.Stmt) {
		switch st := st.(type) {
		case *syntax.ReturnStmt:
			if st.Value != nil && !st.Function && (st.Label == "" || st.Label == s.Label) {
				add(st.Value)
			}
		case *syntax.Block:
			block(st)
		case *syntax.IfStmt:
			if st.Type != nil {
				headerHint = c.resolveType(st.Type)
			}
			block(st.Then)
			if st.Else != nil {
				stmt(st.Else)
			}
		case *syntax.ForStmt:
			if st.Type != nil {
				headerHint = c.resolveType(st.Type)
			}
			old := c.scope
			c.scope = &scope{parent: old, vars: map[string]*varInfo{}}
			if rng, ok := unparen(st.Iter).(*syntax.RangeExpr); ok {
				bind(st.Value, c.typeHint(rng.Lo))
			} else if t, ok := c.typeHint(st.Iter).(*ir.Array); ok {
				bind(st.Value, t.Elem)
			}
			bind(st.Key, ir.I32)
			block(st.Body)
			c.scope = old
		case *syntax.DeclStmt:
			t := c.typeHint(st.Value)
			if st.Type != nil {
				t = c.resolveType(st.Type)
			}
			bind(st.Name, t)
		case *syntax.SwitchExpr:
			if st.Type != nil {
				headerHint = c.resolveType(st.Type)
			}
			for _, b := range st.Branches {
				if b.Body != nil {
					block(b.Body)
				}
			}
		}
	}
	block = func(b *syntax.Block) {
		if b == nil {
			return
		}
		old := c.scope
		c.scope = &scope{parent: old, vars: map[string]*varInfo{}}
		for _, st := range b.Stmts {
			stmt(st)
		}
		c.scope = old
		if b.Rescue != nil {
			block(b.Rescue.Body)
		}
	}
	for _, b := range s.Branches {
		old := c.scope
		if t := c.branchTypeHint(s, b); t != nil {
			if key, ok := c.syntaxFieldPlace(s.Subject); ok {
				c.scope = &scope{parent: old, vars: map[string]*varInfo{}, narrowed: map[fieldPlace]*ir.Var{key: {Type: t}}}
			}
		}
		if b.Value != nil {
			add(b.Value)
		} else {
			block(b.Body)
		}
		c.scope = old
	}
	if headerHint != ir.Invalid {
		return headerHint
	}
	var tuples []*syntax.TupleExpr
	for _, x := range values {
		if t, ok := unparen(x).(*syntax.TupleExpr); ok {
			tuples = append(tuples, t)
		}
	}
	if len(tuples) > 0 {
		ts := make([]ir.Type, len(tuples[0].Elems))
		for i := range ts {
			ts[i] = ir.Invalid
			optional := false
			for _, t := range tuples {
				if len(t.Elems) != len(ts) {
					continue
				}
				if _, ok := unparen(t.Elems[i]).(*syntax.NilLit); ok {
					optional = true
					continue
				}
				hint := c.typeHint(t.Elems[i])
				if hint != ir.Invalid && hint != ir.Never {
					ts[i] = hint
				}
			}
			if optional && ts[i] != ir.Invalid {
				ts[i] = ir.OptionalOf(ts[i])
			}
		}
		return ir.TupleOf(ts...)
	}
	optional := false
	for _, x := range values {
		if _, ok := unparen(x).(*syntax.NilLit); ok {
			optional = true
		}
	}
	lift := func(t ir.Type) ir.Type {
		if optional && t != ir.Invalid {
			return ir.OptionalOf(t)
		}
		return t
	}
	fallback := ir.Invalid
	for _, x := range values {
		t := hints[x]
		if t == ir.Invalid || t == ir.Never {
			continue
		}
		if fallback == ir.Invalid {
			fallback = t
		}
		if !isUntyped(x) {
			return lift(t)
		}
	}
	return lift(fallback)
}

func (c *checker) switchValueHint(s *syntax.SwitchExpr) ir.Type {
	if s.Type != nil {
		return c.resolveType(s.Type)
	}
	t := c.switchHint(s)
	if t == ir.Invalid {
		return t
	}
	covered := map[string]bool{}
	exhaustive, partial := false, false
	for _, b := range s.Branches {
		exhaustive = exhaustive || b.Else
		partial = partial || b.Body != nil && syntaxFalls(b.Body)
		for _, k := range b.Keys {
			switch k := unparen(k).(type) {
			case *syntax.BoolLit:
				covered[fmt.Sprint(k.Value)] = true
			case *syntax.Ident:
				covered[k.Name] = true
			case *syntax.Selector:
				covered[k.Name] = true
			}
		}
	}
	if !exhaustive {
		switch subject := c.typeHint(s.Subject).(type) {
		case *ir.Optional:
			exhaustive = true // switchExpr exige cubrir nil y todos los tipos presentes.
		case *ir.Enum:
			exhaustive = true
			for _, k := range subject.Cases {
				exhaustive = exhaustive && covered[k.Name]
			}
		default:
			if subject == ir.Bool {
				exhaustive = covered["true"] && covered["false"]
			}
		}
	}
	if !exhaustive || partial || s.Rescue != nil && syntaxFalls(s.Rescue.Body) {
		t = optionalValue(t)
	}
	return t
}

func (c *checker) bindUnionBranch(s *syntax.SwitchExpr, b *syntax.SwitchBranch, branch *ir.SwitchBranch, mt ir.Type) {
	v := c.declare(c.freshName("case"), b.Pos, mt, true)
	v.Borrowed = true
	branch.Binding = v
	if key, ok := c.syntaxFieldPlace(s.Subject); ok {
		c.scope.narrowed = map[fieldPlace]*ir.Var{key: v}
		if key.path == "" {
			v.Name = key.v.Name
			c.loans = append(c.loans, loan{v: key.v})
		} else {
			if c.st.unionFields == nil {
				c.st.unionFields = map[fieldPlace]*ir.Var{}
			}
			c.st.unionFields[key] = v
		}
	}
}
