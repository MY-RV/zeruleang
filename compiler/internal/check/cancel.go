package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func cancelResult(name string) ir.Type {
	switch name {
	case "child":
		return ir.CancelToken
	case "cancel":
		return ir.Void
	case "cancelled":
		return ir.Bool
	}
	return nil
}

func (c *checker) cancelCall(call *syntax.Call, sel *syntax.Selector, recv ir.Expr, explicit []*syntax.TypeExpr) ir.Expr {
	result := cancelResult(sel.Name)
	if recv == nil {
		if sel.Name != "new" {
			c.errf(sel.Pos, "CancelToken no tiene la función asociada %s", sel.Name)
			return bad
		}
		result = ir.CancelToken
	} else if result == nil {
		c.errf(sel.Pos, "CancelToken no tiene el método %s", sel.Name)
		return bad
	}
	if len(call.Args) != 0 || len(explicit) != 0 {
		c.errf(sel.Pos, "%s() no recibe argumentos ni tipos", sel.Name)
		return bad
	}
	return &ir.CancelCall{Name: sel.Name, Receiver: recv, T: result}
}

func (c *checker) waitOptions(options syntax.Expr, owner string) ir.WaitOptions {
	var opts ir.WaitOptions
	_, literal := unparen(options).(*syntax.GroupLit)
	_, bound := c.groupBinding(options)
	if !literal && !bound {
		if owner == "wait()" {
			c.errf(options.ExprPos(), "wait() no recibe argumentos posicionales; usa { timeout } o { cancel }")
		} else {
			c.errf(options.ExprPos(), "%s necesita un space de opciones { timeout } o { cancel }", owner)
		}
		return opts
	}
	for _, field := range c.optionFields(options) {
		value := field.Value
		if value == nil {
			value = &syntax.Selector{Pos: field.Pos, Name: field.Name, X: options}
		}
		switch field.Name {
		case "timeout":
			if opts.Timeout != nil {
				c.errf(field.Pos, "opción timeout repetida; déjala una vez")
				continue
			}
			opts.CancelFirst = opts.Cancel != nil
			opts.Timeout = c.expr(value, ir.Time)
			if opts.Timeout.Type() == ir.Time {
				opts.Timeout = c.consume(opts.Timeout, callArgument(owner), field.Pos)
			} else if opts.Timeout.Type() != ir.Invalid {
				c.errf(field.Pos, "timeout necesita Time; llegó %s", opts.Timeout.Type())
			}
		case "cancel":
			if opts.Cancel != nil {
				c.errf(field.Pos, "opción cancel repetida; déjala una vez")
				continue
			}
			// Se presta la manija. La espera conserva su propia referencia.
			opts.Cancel = c.expr(value, ir.CancelToken)
			if t := opts.Cancel.Type(); t != ir.CancelToken && t != ir.Invalid {
				c.errf(field.Pos, "cancel necesita CancelToken; llegó %s", t)
			}
		default:
			c.errf(field.Pos, "opción desconocida %s; usa timeout o cancel", field.Name)
		}
	}
	return opts
}
