package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

// Una rama mixta (nil, T) no prueba la presencia. El else se ejecuta al
// final, aunque se haya escrito antes de la rama nil.
func optionalBranchPresence(s *syntax.SwitchExpr, b *syntax.SwitchBranch) (present, known bool) {
	if b.Else {
		for _, branch := range s.Branches {
			for _, k := range branch.Keys {
				if _, nilKey := unparen(k).(*syntax.NilLit); nilKey {
					return true, true
				}
			}
		}
		return false, false
	}
	for i, k := range b.Keys {
		_, nilKey := unparen(k).(*syntax.NilLit)
		if i > 0 && present == nilKey {
			return false, false
		}
		present = !nilKey
	}
	return present, true
}

// Para (A | B)? se reconoce aquí nil y se dejan A y B al match de uniones.
func (c *checker) optionalMatchKey(k syntax.Expr, o *ir.Optional, b *ir.SwitchBranch, seen map[string]bool) bool {
	key := "nil"
	if _, nilKey := unparen(k).(*syntax.NilLit); nilKey {
		b.Keys = append(b.Keys, &ir.Nil{T: o})
	} else {
		if o.Elem.Kind() == ir.KUnion {
			return false
		}
		te := c.unionCaseType(k)
		if te == nil || c.resolveType(te) != o.Elem {
			c.errf(k.ExprPos(), "branch for %s must be nil or %s", o, o.Elem)
			return true
		}
		b.Present = true
		key = "present"
	}
	if seen[key] {
		c.errf(k.ExprPos(), "duplicate key in match; remove the duplicate")
	}
	seen[key] = true
	return true
}

// Si ya se separaron nil y todos los tipos menos uno, el else también
// tiene un único payload. Un literal no excluye el tipo que lo contiene.
func (c *checker) optionalRemainder(s *syntax.SwitchExpr, o *ir.Optional) (int, ir.Type) {
	u, ok := o.Elem.(*ir.Union)
	if !ok {
		return -1, nil
	}
	covered := map[ir.Type]bool{}
	hasNil := false
	for _, b := range s.Branches {
		for _, k := range b.Keys {
			if _, ok := unparen(k).(*syntax.NilLit); ok {
				hasNil = true
			} else if te := c.unionCaseType(k); te != nil {
				covered[c.resolveType(te)] = true
			}
		}
	}
	remaining := -1
	if hasNil {
		for i, m := range u.Members {
			if m.Literal != nil {
				return -1, nil
			}
			if !covered[m.Type] {
				if remaining >= 0 {
					return -1, nil
				}
				remaining = i
			}
		}
	}
	if remaining < 0 {
		return -1, nil
	}
	return remaining, u.Members[remaining].Type
}

func (c *checker) branchTypeHint(s *syntax.SwitchExpr, b *syntax.SwitchBranch) ir.Type {
	subject := c.typeHint(s.Subject)
	var narrowed ir.Type
	if o, ok := subject.(*ir.Optional); ok {
		if present, known := optionalBranchPresence(s, b); !known || !present {
			return nil
		}
		if b.Else {
			if _, member := c.optionalRemainder(s, o); member != nil {
				return member
			}
		}
		subject, narrowed = o.Elem, o.Elem
	}
	if _, ok := subject.(*ir.Union); ok && len(b.Keys) == 1 {
		if t := c.unionCaseType(b.Keys[0]); t != nil {
			return c.resolveType(t)
		}
	}
	return narrowed
}
