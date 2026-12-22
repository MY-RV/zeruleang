package rust

import "github.com/my-rv/zeruleang/internal/ir"

// El recorte usa un final exclusivo. El índice se ensancha antes de buscar su
// sucesor, así que 255u8 llega a un array de 256. Si no cabe en usize, o es
// negativo, el propio recorte da el error de rango.
func (e *emitter) sliceBound(bound ir.Expr, inclusive, upper bool) string {
	value := e.expr(bound, natural)
	if !inclusive {
		return "(" + value + ") as usize"
	}
	if !upper {
		return "usize::try_from(" + value + ").unwrap_or(usize::MAX)"
	}
	return "usize::try_from(" + value + ").ok().and_then(|end| end.checked_add(1)).unwrap_or(usize::MAX)"
}
