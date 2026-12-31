package check

import (
	"fmt"
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
	"math/big"
	"sort"
	"strings"
)

func literalKey(x ir.Expr) string {
	k, ok := switchKey(x)
	if !ok {
		return ""
	}
	return fmt.Sprintf("%p:%s", x.Type(), k)
}
func (c *checker) unionType(te *syntax.TypeExpr) ir.Type {
	parts := te.Union
	if te.Literal != nil {
		parts = []*syntax.TypeExpr{te}
	}
	members := map[string]ir.UnionMember{}
	var add func(ir.UnionMember)
	add = func(m ir.UnionMember) {
		key := fmt.Sprintf("%p", m.Type)
		if m.Literal != nil {
			key += ":" + literalKey(m.Literal)
		}
		members[key] = m
	}
	for _, p := range parts {
		if p.Literal != nil {
			if !c.constantSyntax(p.Literal) {
				continue
			}
			x := c.expr(p.Literal, ir.Invalid)
			if !ir.IsNumeric(x.Type()) && x.Type() != ir.String && x.Type() != ir.Bool && x.Type() != ir.Rune {
				c.errf(p.Pos, "use a numeric, text, rune, or bool literal in the union")
				continue
			}
			add(ir.UnionMember{Type: x.Type(), Literal: x})
		} else {
			t := c.resolveType(p)
			if containsTypeParam(t) {
				c.errf(p.Pos, "union members need known types; use an enum or a generic struct")
				return ir.Invalid
			}
			if u, ok := t.(*ir.Union); ok {
				for _, m := range u.Members {
					add(m)
				}
			} else if t != ir.Invalid {
				if t.Kind() == ir.KGroup {
					c.errf(p.Pos, "an argument group cannot be stored in a union; use a struct")
					continue
				}
				add(ir.UnionMember{Type: t})
			}
		}
	}
	// A full type already includes its literals.
	for key, m := range members {
		if m.Literal != nil {
			if _, ok := members[fmt.Sprintf("%p", m.Type)]; ok {
				delete(members, key)
			}
		}
	}
	keys := []string{}
	for k := range members {
		keys = append(keys, k)
	}
	sort.Slice(keys, func(a, b int) bool { return memberOrder(members[keys[a]]) < memberOrder(members[keys[b]]) })
	key := strings.Join(keys, "|")
	if u := c.unionTypes[key]; u != nil {
		return u
	}
	if len(keys) == 0 {
		return ir.Invalid
	}
	u := &ir.Union{Name: c.freshName("union"), Module: c.module}
	for _, k := range keys {
		u.Members = append(u.Members, members[k])
	}
	c.unionTypes[key] = u
	c.module.Unions = append(c.module.Unions, u)
	return u
}

func containsTypeParam(t ir.Type) bool {
	switch t := t.(type) {
	case *ir.Yield:
		return containsTypeParam(t.Elem)
	case *ir.TypeParam:
		return true
	case *ir.Array:
		return containsTypeParam(t.Elem)
	case *ir.Optional:
		return containsTypeParam(t.Elem)
	case *ir.Result:
		return containsTypeParam(t.Elem)
	case *ir.Iterator:
		return containsTypeParam(t.Elem)
	case *ir.Tuple:
		for _, e := range t.Elems {
			if containsTypeParam(e) {
				return true
			}
		}
	case *ir.Struct:
		if t.Base == nil {
			return len(t.TypeParams) > 0
		}
		for _, a := range t.Args {
			if containsTypeParam(a) {
				return true
			}
		}
	case *ir.Union:
		for _, m := range t.Members {
			if containsTypeParam(m.Type) {
				return true
			}
		}
	}
	return false
}
func unionMember(u *ir.Union, x ir.Expr) int {
	for i, m := range u.Members {
		if m.Type == x.Type() && (m.Literal == nil || literalKey(x) != "" && literalKey(m.Literal) == literalKey(x)) {
			return i
		}
	}
	return -1
}
func (c *checker) promote(x ir.Expr, want ir.Type, p syntax.Pos) ir.Expr {
	if x.Type() == want || x.Type() == ir.Invalid || x.Type() == ir.Never {
		return x
	}
	if u, ok := want.(*ir.Union); ok {
		if from, ok := x.Type().(*ir.Union); ok {
			cases := make([]int, len(from.Members))
			for n, source := range from.Members {
				cases[n] = -1
				for j, target := range u.Members {
					if source.Type == target.Type && (target.Literal == nil || source.Literal != nil && literalKey(source.Literal) == literalKey(target.Literal)) {
						cases[n] = j
						break
					}
				}
				if cases[n] < 0 {
					return x
				}
			}
			return &ir.UnionConvert{X: x, Union: u, Cases: cases}
		}
		if i := unionMember(u, x); i >= 0 {
			m := u.Members[i]
			if m.Literal != nil {
				return &ir.UnionValue{Union: u, Index: i}
			}
			return &ir.UnionValue{Union: u, Index: i, X: x}
		}
	}
	if i, ok := want.(*ir.Interface); ok {
		t := x.Type()
		if t.Kind() == ir.KStruct || t.Kind() == ir.KEnum || t.Kind() == ir.KTypeParam || t.Kind() == ir.KInterface || ir.IsPrimitive(t) || t == ir.LockType && i.Lockeable {
			if c.conforms(t, i, p, true) {
				return &ir.InterfaceValue{Interface: i, X: x}
			}
			if ir.IsError(i) {
				return bad
			}
		}
	}
	return x
}
func (c *checker) unionHint(want ir.Type, e syntax.Expr) ir.Type {
	u, ok := want.(*ir.Union)
	if !ok {
		return ir.Invalid
	}
	if tuple, ok := unparen(e).(*syntax.TupleExpr); ok {
		inferred := c.typeHint(tuple)
		var candidates []*ir.Tuple
		for _, m := range u.Members {
			t, ok := m.Type.(*ir.Tuple)
			if !ok || len(t.Elems) != len(tuple.Elems) {
				continue
			}
			if t == inferred {
				return t
			}
			candidates = append(candidates, t)
		}
		if len(candidates) == 1 {
			return candidates[0]
		}
		return inferred
	}
	if isUntyped(e) {
		text := ""
		x := unparen(e)
		if neg, ok := x.(*syntax.Unary); ok && neg.Op == syntax.SUB {
			text = "-"
			x = unparen(neg.X)
		}
		if lit, ok := x.(*syntax.FloatLit); ok {
			var fallback ir.Type = ir.Invalid
			for _, m := range u.Members {
				if !ir.IsFloat(m.Type) {
					continue
				}
				literal := &ir.Const{T: m.Type, Text: text + lit.Text}
				if key := literalKey(literal); key != "" {
					if m.Literal == nil {
						fallback = m.Type
					} else if key == literalKey(m.Literal) {
						return m.Type
					}
				}
			}
			return fallback
		}
		lit, ok := x.(*syntax.IntLit)
		if !ok {
			return ir.Invalid
		}
		value, ok := new(big.Int).SetString(text+strings.ReplaceAll(lit.Text, "_", ""), 10)
		if !ok {
			return ir.Invalid
		}
		for _, m := range u.Members {
			if n, ok := m.Literal.(*ir.Const); ok && ir.IsInt(m.Type) {
				candidate, valid := new(big.Int).SetString(strings.ReplaceAll(n.Text, "_", ""), 10)
				if valid && candidate.Cmp(value) == 0 {
					return m.Type
				}
			}
		}
		for _, m := range u.Members {
			if m.Literal == nil && ir.IsInt(m.Type) {
				lo, hi := new(big.Int), new(big.Int).Lsh(big.NewInt(1), ir.Bits(m.Type))
				if ir.IsSigned(m.Type) {
					hi.Rsh(hi, 1)
					lo.Neg(hi)
				}
				hi.Sub(hi, big.NewInt(1))
				if value.Cmp(lo) >= 0 && value.Cmp(hi) <= 0 {
					return m.Type
				}
			}
		}
	}
	return ir.Invalid
}

func memberOrder(m ir.UnionMember) string {
	key := unionTypeOrder(m.Type)
	if m.Literal != nil {
		v, _ := switchKey(m.Literal)
		key += ":" + v
	}
	return key
}

func unionTypeOrder(t ir.Type) string {
	if d, ok := t.(ir.Declaration); ok && d.DeclModule() != nil {
		return d.DeclModule().Path + ":" + d.DeclName()
	}
	switch t := t.(type) {
	case *ir.Array:
		return "[" + unionTypeOrder(t.Elem) + "]"
	case *ir.Optional:
		return unionTypeOrder(t.Elem) + "?"
	case *ir.Tuple:
		parts := make([]string, len(t.Elems))
		for n, e := range t.Elems {
			parts[n] = unionTypeOrder(e)
		}
		return "(" + strings.Join(parts, ", ") + ")"
	}
	return t.String()
}
