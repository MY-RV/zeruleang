package rust

import "github.com/my-rv/zeruleang/compiler/internal/ir"

// El recorte usa un final exclusivo. El índice se ensancha antes de buscar su
// sucesor, así que 255u8 llega a un array de 256. Si no cabe en usize, o es
// negativo, el propio recorte da el error de rango.
func (e *emitter) sliceBound(bound ir.Expr, inclusive, upper bool) string {
	if !inclusive {
		return e.asIndex(bound)
	}
	value := e.expr(bound, natural)
	if !upper {
		return "usize::try_from(" + value + ").unwrap_or(usize::MAX)"
	}
	return "usize::try_from(" + value + ").ok().and_then(|end| end.checked_add(1)).unwrap_or(usize::MAX)"
}

// asIndex convierte una posición a usize. Un entero de 128 bits puede no caber:
// recortarlo leería otro elemento sin avisar, así que se lleva fuera de rango.
func (e *emitter) asIndex(at ir.Expr) string {
	value := e.expr(at, natural)
	if t := at.Type(); t == ir.I128 || t == ir.U128 {
		return "usize::try_from(" + value + ").unwrap_or(usize::MAX)"
	}
	return "(" + value + ") as usize"
}

func (e *emitter) slice(x *ir.Slice, c ctx) string {
	if ir.IsText(x.Type()) {
		return e.textSlice(x, c)
	}
	lo, hi := "", ""
	if x.Lo != nil {
		lo = e.sliceBound(x.Lo, x.Incl, false)
	}
	if x.Hi != nil {
		hi = e.sliceBound(x.Hi, x.Incl, true)
	}
	code := "&(" + e.expr(x.X, view) + ")[" + lo + ".." + hi + "]"
	if c == owned {
		return "(" + code + ").to_owned()"
	}
	return code
}

func (e *scanState) scanSlice(x *ir.Slice) {
	if ir.IsText(x.Type()) {
		e.usesText = true
	}
	e.usesRuntime = true
	e.scanExpr(x.X)
	e.scanExpr(x.Lo)
	e.scanExpr(x.Hi)
}
