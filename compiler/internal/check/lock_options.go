package check

import (
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

// Los campos de un espacio local ya se evaluaron. Se valida el conjunto
// de literales posibles sin volver a ejecutar la expresión que los produjo.
type optionTexts uint8

const (
	optionDefault optionTexts = 1 << iota
	optionImmediate
	optionError
)

func (c *checker) optionText(x ir.Expr) optionTexts {
	switch v := x.(type) {
	case *ir.Str:
		switch v.Value {
		case "default":
			return optionDefault
		case "immediate":
			return optionImmediate
		case "error":
			return optionError
		}
	case *ir.ConstantRef:
		return c.optionText(v.Decl.Value)
	case *ir.VarRef:
		return c.st.optionTexts[v.Var]
	case *ir.ViewValue:
		return c.optionText(v.X)
	case *ir.Clone:
		return c.optionText(v.X)
	case *ir.Cond:
		a, b := c.optionText(v.A), c.optionText(v.B)
		if a != 0 && b != 0 {
			return a | b
		}
	}
	return 0
}

func (c *checker) bindOptionField(v *ir.Var, x ir.Expr, p syntax.Pos) {
	if v.Type == ir.String {
		if s := c.optionText(x); s != 0 {
			c.st.optionTexts[v] = s
		}
	}
	c.bindToken(v, x, p)
}

func optionFlag(x ir.Expr, value string) ir.Expr {
	if lit, ok := x.(*ir.Str); ok {
		if lit.Value == value {
			return &ir.Const{T: ir.Bool, Text: "true"}
		}
		return nil
	}
	return &ir.Binary{X: x, Op: "==", Y: &ir.Str{Value: value}, T: ir.Bool}
}

// El valor cero representa entry y poisoned por defecto, sin token.
func (c *checker) lockOptions(value syntax.Expr) (ir.LockOptions, syntax.Expr, bool) {
	var condition syntax.Expr
	var opts ir.LockOptions
	valid := true
	seen := map[string]bool{}
	group, _ := c.groupBinding(value)
	for _, f := range c.optionFields(value) {
		if seen[f.Name] {
			c.errf(f.Pos, "duplicate field %s", f.Name)
			valid = false
			continue
		}
		seen[f.Name] = true
		var x ir.Expr
		if group != nil {
			x = c.groupField(group, f.Name, f.Pos, true)
		}
		switch f.Name {
		case "entry", "poisoned":
			if x == nil {
				if _, nilValue := unparen(f.Value).(*syntax.NilLit); nilValue {
					c.errf(f.Pos, "%s in lock does not accept nil; use \"default\"", f.Name)
					valid = false
					continue
				}
				if call := c.lockUntilCall(f.Value); f.Name == "entry" && call != nil {
					if !c.untilArity(call) {
						valid = false
						continue
					}
					condition = call.Args[0]
					pos := condition.ExprPos()
					opts.Until = &ir.LockUntil{Line: pos.Line, Col: pos.Col}
					if len(call.Args) == 2 {
						opts.Until.WaitOptions = c.waitOptions(call.Args[1], "Async:until")
					}
					continue
				}
				x = c.expr(f.Value, ir.Invalid)
			}
			if x.Type().Kind() == ir.KAsync && f.Name == "entry" {
				c.errf(f.Pos, "entry in lock needs Async:until directly; a task that has already started cannot be retried")
				valid = false
				continue
			}
			s := c.optionText(x)
			if f.Name == "entry" {
				if s == 0 || s&optionError != 0 {
					c.errf(f.Pos, "entry in lock needs \"default\", \"immediate\", or Async:until")
					valid = false
				}
				opts.Immediate = optionFlag(x, "immediate")
			} else {
				if s == 0 || s&optionImmediate != 0 {
					c.errf(f.Pos, "poisoned in lock needs \"default\" or \"error\"")
					valid = false
				}
				opts.PoisonedError = optionFlag(x, "error")
			}
		case "token":
			if x == nil {
				x = c.expr(f.Value, ir.OptionalOf(ir.LockToken))
			}
			if _, empty := x.(*ir.Nil); empty {
				continue
			}
			if !ir.IsLockToken(x.Type()) {
				if x.Type() != ir.Invalid {
					c.errf(f.Pos, "lock token needs @LockToken or nil; import LockToken from zr:sync")
				}
				valid = false
				continue
			}
			if x.Type() == ir.LockToken {
				x = &ir.Some{X: x}
			}
			opts.Token = x
		default:
			c.errf(f.Pos, "unknown option %s; remove it", f.Name)
			valid = false
		}
	}
	return opts, condition, valid
}
