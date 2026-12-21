package check

import (
	"fmt"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

type unsafeFrame struct {
	outer *unsafeFrame
	site  unsafeBlockSite
	level ir.UnsafeLevel
}

type unsafeBlockSite struct {
	file  string
	pos   syntax.Pos
	level ir.UnsafeLevel
}

func (c *checker) unsafeOptions(config syntax.Expr) ir.UnsafeLevel {
	if config == nil {
		return ir.UnsafeStructured
	}
	space, ok := unparen(config).(*syntax.GroupLit)
	if !ok {
		c.errf(config.ExprPos(), "las opciones de unsafe deben ser un space: usa { level: \"structured\" } o { level: \"unstructured\" }")
		return ir.UnsafeNone
	}
	for _, field := range space.Fields {
		if field.Name != "level" {
			c.errf(field.Pos, "opción desconocida %s en unsafe; usa level", field.Name)
			return ir.UnsafeNone
		}
	}
	if len(space.Fields) != 1 {
		c.errf(space.Pos, "las opciones de unsafe necesitan exactamente un campo level")
		return ir.UnsafeNone
	}
	field := space.Fields[0]
	level, ok := syntax.UnsafeLevelLiteral(field.Value)
	if !ok {
		c.errf(field.Pos, "level de unsafe necesita un literal \"structured\" o \"unstructured\"")
		return ir.UnsafeNone
	}
	switch level {
	case syntax.UnsafeStructured:
		return ir.UnsafeStructured
	case syntax.UnsafeUnstructured:
		return ir.UnsafeUnstructured
	default:
		c.errf(field.Pos, "nivel de unsafe desconocido %q; usa \"structured\" o \"unstructured\"", level)
		return ir.UnsafeNone
	}
}

func (c *checker) checkUnsafeCall(fn *ir.Func, pos syntax.Pos) {
	if fn.UnsafeLevel != ir.UnsafeNone {
		c.requireUnsafe(fn.UnsafeLevel, pos, fn.Name+"() solo se llama")
	}
}

// Los contratos implícitos sin nivel propio necesitan métodos seguros.
func (c *checker) safeProtocol(fn *ir.Func, contract string, pos syntax.Pos) bool {
	if fn == nil || fn.UnsafeLevel == ir.UnsafeNone {
		return true
	}
	c.errf(pos, "%s() está marcado unsafe; %s necesita un método seguro", fn.Name, contract)
	return false
}

// requireUnsafe registra el uso en el bloque más interno que lo permite.
// Un uso de structured no justifica que ese bloque sea unstructured.
func (c *checker) requireUnsafe(level ir.UnsafeLevel, pos syntax.Pos, action string) {
	for frame := c.unsafeFrame; frame != nil; frame = frame.outer {
		if frame.level >= level {
			if frame.level == level && frame.site.level != ir.UnsafeNone {
				c.unsafeUses[frame.site] = true
			}
			return
		}
	}
	if level == ir.UnsafeStructured {
		c.errf(pos, "%s dentro de un bloque unsafe", action)
	} else {
		c.errf(pos, "%s dentro de un bloque unsafe de nivel %q", action, level)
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

	frame := &unsafeFrame{outer: c.unsafeFrame, level: level}
	if level == ir.UnsafeNone {
		frame.level = ir.UnsafeStructured // conserva el contexto al recuperar de una opción inválida
	}
	if level != ir.UnsafeNone {
		// La misma posición puede revisarse varias veces y los accesos a
		// globales se validan incluso después de cerrar el bloque.
		frame.site = unsafeBlockSite{file: c.module.Path, pos: e.Pos, level: level}
		if _, seen := c.unsafeUses[frame.site]; !seen {
			c.unsafeUses[frame.site] = false
		}
	}
	body := c.blockWithUnsafe(e.Body, frame)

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

func unusedUnsafeWarnings(uses map[unsafeBlockSite]bool) []syntax.Error {
	var warnings []syntax.Error
	for site, used := range uses {
		if !used {
			warnings = append(warnings, syntax.Error{
				Severity: syntax.Warning,
				File:     site.file,
				Pos:      site.pos,
				Msg:      fmt.Sprintf("bloque unsafe innecesario: no usa operaciones de nivel %q", site.level),
			})
		}
	}
	return warnings
}
