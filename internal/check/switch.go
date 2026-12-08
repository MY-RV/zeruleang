package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
	"math/big"
	"strings"
)

func switchKey(x ir.Expr) (string, bool) {
	switch x := x.(type) {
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
	if t != ir.Invalid && t.Kind() != ir.KEnum && !ir.IsInt(t) && t != ir.String && t != ir.Bool {
		c.errf(s.Subject.ExprPos(), "switch necesita un enum, entero, string o bool; llegó %s", t)
	}
	before := c.st.copy()
	seen := map[string]bool{}
	hasElse := false
	var ends []*state
	prior := c.blockReturn
	defer func() { c.blockReturn = prior }()
	if value && want == ir.Invalid {
		want = c.switchHint(s)
	}
	ctx := &blockReturn{want: want, label: c.freshName("switch"), outer: prior, loopDepth: len(c.loops), branch: true}
	out.Label = ctx.label
	if value {
		c.blockReturn = ctx
	}
	for _, b := range s.Branches {
		branch := &ir.SwitchBranch{Else: b.Else}
		c.st = before.copy()
		if b.Else {
			if hasElse {
				c.errf(b.Pos, "else repetido; escríbelo una vez")
			}
			hasElse = true
		} else {
			for _, k := range b.Keys {
				x := c.expr(k, t)
				c.assignable(x, t, k.ExprPos())
				key, ok := switchKey(x)
				if !ok && x.Type() != ir.Invalid {
					c.errf(k.ExprPos(), "la clave del switch debe ser un literal o caso de enum")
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
	out.Exhaustive = hasElse || t.Kind() == ir.KEnum && len(missing) == 0 || t == ir.Bool && len(missing) == 0
	if value {
		out.T = ctx.want
		if out.T == ir.Invalid {
			c.errf(s.Pos, "switch necesita al menos una rama con valor")
		}
		c.st = merge(ctx.exits...)
	} else {
		if !out.Exhaustive {
			ends = append(ends, before)
		}
		c.st = merge(ends...)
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
			if st.Value != nil {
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
	}
	for _, b := range s.Branches {
		if b.Value != nil {
			values = append(values, b.Value)
		} else {
			block(b.Body)
		}
	}
	fallback := ir.Invalid
	for _, x := range values {
		t := c.typeHint(x)
		if t == ir.Invalid {
			continue
		}
		if fallback == ir.Invalid {
			fallback = t
		}
		if !isUntyped(x) {
			return t
		}
	}
	return fallback
}
