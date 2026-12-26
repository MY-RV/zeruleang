package check

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func (c *checker) cloneValueError(t ir.Type, p syntax.Pos) {
	switch {
	case t.Kind() == ir.KYield:
		c.errf(p, "Yield no se puede clonar; crea otro iterador con el mismo origen")
	case containsOwnedYield(t):
		c.errf(p, "%s contiene un Yield que no se puede clonar; crea otro iterador con el mismo origen", t)
	case ir.ContainsOwned(t, func(t ir.Type) bool { return t.Kind() == ir.KFunction }):
		c.errf(p, "%s guarda una función cuya firma no garantiza que sus capturas se puedan clonar; construye otro valor con una función propia", t)
	default:
		c.errf(p, "%s no se puede clonar; usa el valor original", t)
	}
}

func (c *checker) borrowedOwnershipError(x ir.Expr, p syntax.Pos) {
	switch {
	case indexed(x):
		c.errf(p, "no puedes guardar como propio un elemento prestado de tipo %s; extráelo con una operación que lo entregue", x.Type())
	case x.Type().Kind() == ir.KFunction:
		c.errf(p, "no puedes guardar como propia una función prestada; si necesitas quedártela, recíbela con `*`")
	default:
		c.errf(p, "no puedes guardar como propio un %s prestado; recíbelo con `*` o úsalo directamente desde su dueño", x.Type())
	}
}
