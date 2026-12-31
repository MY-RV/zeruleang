package check

import "github.com/my-rv/zeruleang/compiler/internal/ir"

func genericConditionCanFail(p *ir.TypeParam) bool {
	return !ir.IsText(p) && !p.Has("Ordered")
}

func conditionCanFail(t ir.Type) bool {
	switch u := t.(type) {
	case *ir.TypeParam:
		return genericConditionCanFail(u)
	case *ir.Optional:
		return true
	case *ir.Union:
		for _, member := range u.Members {
			if lit, ok := member.Literal.(*ir.Const); ok && member.Type == ir.Bool {
				if lit.Text == "false" {
					return true
				}
			} else if member.Literal == nil && conditionCanFail(member.Type) {
				return true
			}
		}
	}
	return t == ir.Bool
}
