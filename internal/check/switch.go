package check

import (
	"fmt"
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
	"math/big"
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
		if x.T == ir.Bool {
			return x.Text, true
		}
	}
	return "", false
}

func (c *checker) switchExpr(s *syntax.SwitchExpr, want ir.Type, value bool) ir.Expr {
	out := &ir.Switch{Subject: c.expr(s.Subject, ir.Invalid), T: ir.Void}
	t := out.Subject.Type()
	if t != ir.Invalid && t.Kind() != ir.KEnum && t.Kind() != ir.KUnion && !ir.IsInt(t) && t != ir.String && t != ir.Bool {
		c.errf(s.Subject.ExprPos(), "switch necesita un enum, entero, string o bool; llegó %s", t)
	}
	before := c.st.copy()
	failed := before.copy()
	failed.dead = false
	if s.Rescue != nil {
		c.failureFrames = append(c.failureFrames, failed)
	}
	seen := map[string]bool{}
	hasElse := false
	var ends []*state
	prior := c.blockReturn
	defer func() { c.closeReturn(c.blockReturn); c.blockReturn = prior }()
	if value && want == ir.Invalid {
		want = c.switchHint(s)
	}
	if !value {
		want = ir.Void
	}
	ctx := c.returnContext(s.Label, want, value, true, s.Pos)
	ctx.switchScope = true
	ctx.depth--
	out.Label = ctx.label
	for _, b := range s.Branches {
		branch := &ir.SwitchBranch{Else: b.Else, Member: -1}
		c.push()
		c.blockScopes = append(c.blockScopes, c.freshName("branch"))
		loanCount := len(c.loans)
		c.st = before.copy()
		if b.Else {
			if hasElse {
				c.errf(b.Pos, "else repetido; escríbelo una vez")
			}
			hasElse = true

		} else if b.MatchType != nil {
			mt := c.resolveType(b.MatchType)
			if u, ok := t.(*ir.Union); ok {
				for i, m := range u.Members {
					if m.Type == mt && m.Literal == nil {
						branch.Member = i
					}
				}
				if branch.Member < 0 {
					c.errf(b.Pos, "%s no es un caso de esta unión", mt)
				} else {
					key := fmt.Sprintf("union:%d", branch.Member)
					if seen[key] {
						c.errf(b.Pos, "clave repetida en switch; quita el duplicado")
					}
					seen[key] = true
					v := c.declare(b.Binding, b.Pos, mt, true)
					v.Borrowed = true
					branch.Binding = v
					if v, path := place(out.Subject); v != nil {
						c.loans = append(c.loans, loan{v, path, ""})
					}
				}
			} else {
				c.errf(b.Pos, "una rama tipada necesita una unión")
			}
		} else {
			for _, k := range b.Keys {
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
					c.errf(k.ExprPos(), "la clave del switch debe ser un literal o caso de enum; para un tipo usa nombre: Tipo =>")
				}
				if ok && x.Type() == t {
					if seen[key] {
						c.errf(k.ExprPos(), "clave %s repetida en switch; quita el duplicado", key)
					}
					seen[key] = true
				}
				branch.Keys = append(branch.Keys, x)
			}
		}
		if b.Body != nil {
			branch.Body = c.block(b.Body)
			if value && !c.st.dead {
				c.errf(b.Body.End, "falta return: cada camino de la rama debe devolver un valor")
			}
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
		c.loans = c.loans[:loanCount]
		c.blockScopes = c.blockScopes[:len(c.blockScopes)-1]
		c.pop()
		ends = append(ends, c.st)
		out.Branches = append(out.Branches, branch)
	}
	missing := []string{}
	if !hasElse {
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
			c.errf(s.Pos, "switch no cubre %s; agrega las ramas o else", strings.Join(missing, ", "))
		}
		if value && (ir.IsInt(t) || t == ir.String) {
			c.errf(s.Pos, "switch con valor de %s necesita else", t)
		}
	}
	out.Exhaustive = hasElse || (t.Kind() == ir.KEnum || t.Kind() == ir.KUnion) && len(missing) == 0 || t == ir.Bool && len(missing) == 0
	if value {
		out.T = ctx.want
		if out.T == ir.Invalid {
			out.T = ir.Never
		}
		c.st = merge(ctx.exits...)
	} else {
		if !out.Exhaustive {
			ends = append(ends, before)
		}
		c.st = merge(append(ends, ctx.exits...)...)
	}
	if s.Rescue != nil {
		normal := c.st
		c.failureFrames = c.failureFrames[:len(c.failureFrames)-1]
		c.st = failed
		c.push()
		e := c.declare(s.Rescue.Name, s.Rescue.Pos, ir.Error, true)
		out.Rescue = &ir.Rescue{Error: e, Body: c.block(s.Rescue.Body)}
		if value && !c.st.dead {
			c.errf(s.Rescue.Body.End, "falta return: rescue debe devolver un valor en todos los caminos")
		}
		c.pop()
		c.st = merge(normal, c.st)
		if value {
			c.st = merge(ctx.exits...)
			out.T = ctx.want
		}
	}
	return out
}

// Una rama tipada da contexto a los literales de las otras, sin evaluarlas antes.
func (c *checker) switchHint(s *syntax.SwitchExpr) ir.Type {
	var values []syntax.Expr
	var block func(*syntax.Block)
	var stmt func(syntax.Stmt)
	stmt = func(st syntax.Stmt) {
		switch st := st.(type) {
		case *syntax.ReturnStmt:
			if st.Value != nil && !st.Function && (st.Label == "" || st.Label == s.Label) {
				values = append(values, st.Value)
			}
		case *syntax.Block:
			block(st)
		case *syntax.IfStmt:
			block(st.Then)
			if st.Else != nil {
				stmt(st.Else)
			}
		case *syntax.ForStmt:
			block(st.Body)
		case *syntax.SwitchExpr:
			for _, b := range st.Branches {
				if b.Body != nil {
					block(b.Body)
				}
			}
		}
	}
	block = func(b *syntax.Block) {
		for _, st := range b.Stmts {
			stmt(st)
		}
		if b.Rescue != nil {
			block(b.Rescue.Body)
		}
	}
	for _, b := range s.Branches {
		if b.Value != nil {
			values = append(values, b.Value)
		} else {
			block(b.Body)
		}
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
		t := c.typeHint(x)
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
