package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) timeConstructor(call *syntax.Call, sel *syntax.Selector, flavor string, args []*syntax.TypeExpr) ir.Expr {
	if len(args) != 0 {
		c.errf(sel.Pos, "%s no recibe argumentos de tipo", flavor)
	}
	out := &ir.TimeCall{Name: sel.Name, T: ir.Duration}
	arity := 1
	if flavor == "Instant" {
		out.T = ir.Instant
		arity = 0
		if sel.Name != "now" {
			c.errf(sel.Pos, "Instant no tiene %s; usa Instant:now()", sel.Name)
			return bad
		}
	} else if sel.Name != "millis" && sel.Name != "seconds" && sel.Name != "minutes" {
		c.errf(sel.Pos, "Duration no tiene %s; usa millis, seconds o minutes", sel.Name)
		return bad
	}
	if len(call.Args) != arity {
		c.errf(call.Pos, "%s:%s pide %d argumento(s)", flavor, sel.Name, arity)
		return out
	}
	for _, arg := range call.Args {
		x := c.expr(arg, ir.U64)
		c.assignable(x, ir.U64, arg.ExprPos())
		out.Args = append(out.Args, x)
	}
	return out
}
func (c *checker) timeCall(call *syntax.Call, sel *syntax.Selector, recv ir.Expr, t *ir.Time) ir.Expr {
	out := &ir.TimeCall{X: recv, Name: sel.Name, T: ir.U64}
	if t == ir.Instant && sel.Name == "elapsed" {
		out.T = ir.Duration
	} else if t != ir.Duration || sel.Name != "millis" {
		c.errf(sel.Pos, "%s no tiene el método %s", t, sel.Name)
		return bad
	}
	if len(call.Args) != 0 {
		c.errf(call.Pos, "%s() no recibe argumentos", sel.Name)
	}
	return out
}

// Standard options use spaces, including named local and parameter spaces.
func (c *checker) optionFields(value syntax.Expr, owner string) []syntax.FieldValue {
	g, ok := unparen(value).(*syntax.GroupLit)
	if !ok {
		if binding, bound := c.groupBinding(value); bound {
			g = &syntax.GroupLit{Pos: value.ExprPos()}
			for _, name := range binding.T.Names {
				g.Fields = append(g.Fields, syntax.FieldValue{Pos: g.Pos, Name: name, Value: &syntax.Selector{Pos: g.Pos, X: value, Name: name}})
			}
		} else {
			c.errf(value.ExprPos(), "%s necesita un space de opciones", owner)
			return nil
		}
	}
	seen := map[string]bool{}
	var fields []syntax.FieldValue
	for _, field := range g.Fields {
		if seen[field.Name] {
			c.errf(field.Pos, "opción %s repetida; déjala una vez", field.Name)
			continue
		}
		seen[field.Name] = true
		fields = append(fields, field)
	}
	return fields
}
func (c *checker) taskOptions(value syntax.Expr) ir.Expr {
	if value == nil {
		return nil
	}
	var token ir.Expr
	for _, field := range c.optionFields(value, "la tarea") {
		if field.Name != "token" {
			c.errf(field.Pos, "opción desconocida %s; usa token", field.Name)
			continue
		}
		token = c.expr(field.Value, ir.SyncOf("CancelToken", ir.Void))
		c.assignable(token, ir.SyncOf("CancelToken", ir.Void), field.Pos)
	}
	return token
}
func (c *checker) cancelConstructor(call *syntax.Call, sel *syntax.Selector, args []*syntax.TypeExpr) ir.Expr {
	if sel.Name != "new" {
		c.errf(sel.Pos, "CancelToken no tiene %s; usa :new()", sel.Name)
		return bad
	}
	if len(args) != 0 {
		c.errf(sel.Pos, "CancelToken no recibe argumentos de tipo")
	}
	out := &ir.SyncNew{T: ir.SyncOf("CancelToken", ir.Void)}
	if len(call.Args) > 1 {
		c.errf(call.Pos, "CancelToken:new recibe un space de opciones { parent }")
		return out
	}
	if len(call.Args) == 1 {
		for _, field := range c.optionFields(call.Args[0], "CancelToken:new") {
			if field.Name != "parent" {
				c.errf(field.Pos, "opción desconocida %s; usa parent", field.Name)
				continue
			}
			out.Parent = c.expr(field.Value, out.T)
			c.assignable(out.Parent, out.T, field.Pos)
		}
	}
	return out
}
