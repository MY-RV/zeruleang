package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) refIdentity(e *syntax.Binary) ir.Expr {
	x := c.expr(e.X, ir.Invalid)
	if ir.IsHandleType(x.Type()) {
		defer c.hold(x)()
	}
	y := c.expr(e.Y, ir.Invalid)
	if x.Type() == ir.Invalid || y.Type() == ir.Invalid {
		return bad
	}
	if cmp := c.handleComparison("===", x, y, e.Pos); cmp != nil {
		return cmp
	}
	c.errf(e.Pos, "=== es solo para ref; usa ==")
	return bad
}

func handleHint(t ir.Type) string {
	switch ir.HandleName(t) {
	case "Ref":
		return "; usa lock sobre la portilla .read o .write y accede al contenido con .v"
	case "VRef":
		return "; usa lock sobre la portilla .read y accede al contenido con .v"
	case "IRef":
		return "; lee el contenido con .v"
	}
	return ""
}

func (c *checker) legacyAutolock(arg syntax.Expr) bool {
	tuple, ok := unparen(arg).(*syntax.TupleExpr)
	if !ok || len(tuple.Elems) != 2 {
		return false
	}
	options := tuple.Elems[1]
	if brace, ok := unparen(options).(*syntax.BraceValue); ok {
		options = brace.Group
	}
	for _, field := range c.optionFields(options) {
		if field.Name == "autolock" {
			c.errf(field.Pos, "autolock ya no existe; usa lock sobre la portilla .read o .write")
			return true
		}
	}
	return false
}

func (c *checker) checkRefValue(t ir.Type, pos syntax.Pos) bool {
	switch t := t.(type) {
	case *ir.Async:
		c.errf(pos, "una tarea no se guarda en Ref; usa iref t para compartirla")
		return false
	case *ir.TypeParam:
		c.paramUses[parameterUse{fn: c.cloneOwner, param: t, use: boxRef}] = true
	}
	return true
}
