package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) unsafeOptions(config syntax.Expr) syntax.UnsafeLevel {
	if config == nil {
		return syntax.UnsafeStructured
	}
	space, ok := unparen(config).(*syntax.GroupLit)
	if !ok {
		c.errf(config.ExprPos(), "las opciones de unsafe deben ser un space: usa { level: \"structured\" } o { level: \"unstructured\" }")
		return syntax.UnsafeStructured
	}
	for _, field := range space.Fields {
		if field.Name != "level" {
			c.errf(field.Pos, "opción desconocida %s en unsafe; usa level", field.Name)
			return syntax.UnsafeStructured
		}
	}
	if len(space.Fields) != 1 {
		c.errf(space.Pos, "las opciones de unsafe necesitan exactamente un campo level")
		return syntax.UnsafeStructured
	}
	field := space.Fields[0]
	level, ok := syntax.UnsafeLevelLiteral(field.Value)
	if !ok {
		c.errf(field.Pos, "level de unsafe necesita un literal \"structured\" o \"unstructured\"")
		return syntax.UnsafeStructured
	}
	switch level {
	case syntax.UnsafeStructured, syntax.UnsafeUnstructured:
		return level
	default:
		c.errf(field.Pos, "nivel de unsafe desconocido %q; usa \"structured\" o \"unstructured\"", level)
		return syntax.UnsafeStructured
	}
}

func (c *checker) checkUnsafeCall(fn *ir.Func, pos syntax.Pos) {
	if fn.Unsafe && c.unsafeLevel == "" {
		c.errf(pos, "%s() solo se llama dentro de un bloque unsafe", fn.Name)
	}
}

func (c *checker) unsafeBlock(e *syntax.UnsafeExpr, want ir.Type, required bool) ir.Expr {
	level := c.unsafeOptions(e.Config)
	explicit := want
	if want == ir.Invalid {
		want = c.typeHint(e)
	}
	ctx := c.returnContext("", want, required, false, e.Pos)
	ctx.valueRequired = required
	ctx.explicit = explicit != ir.Invalid
	ctx.returnsView = c.viewExprs[e]

	body := c.blockWithUnsafe(e.Body, level)

	if required && (!c.st.dead || ctx.empty) {
		c.errf(e.Pos, "falta return: unsafe puede terminar sin valor; devuelve un valor en cada camino")
		c.closeReturn(ctx)
		c.st = merge(append(ctx.exits, c.st)...)
		return bad
	}
	c.finishValue(ctx, body, explicit, e.Pos, "unsafe puede terminar sin valor", !required)
	c.closeReturn(ctx)
	block := &ir.BlockExpr{T: ctx.want, Body: body, ValueOrError: valueOrErrorReturns(ctx)}
	if required {
		block.Label = ctx.label
	}
	return c.finishBlockExpr(ctx, block)
}
