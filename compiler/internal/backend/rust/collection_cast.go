package rust

import "github.com/my-rv/zeruleang/internal/ir"

// El Buffer debe devolver su reserva a su propia memoria. Se vacía desde
// el final para mover en tiempo lineal y se restaura el orden antes de usarlo.
func (e *emitter) moveArrayValues(x ir.Expr) string {
	code := e.expr(x, owned)
	if !bufferExpr(x) {
		return code
	}
	src, dst, item := e.temp(), e.temp(), e.temp()
	return "{ let mut " + src + " = " + code + "; let mut " + dst + " = ::std::vec::Vec::with_capacity(" + src + ".len()); " +
		"while let Some(" + item + ") = " + src + ".pop() { " + dst + ".push(" + item + "); } " + dst + ".reverse(); " + dst + " }"
}

// TryFrom devuelve el Vec intacto si el largo no coincide. Así se puede
// informar su largo después de entregarlo, sin evaluar dos veces el origen.
func (e *emitter) fixedArrayCast(x *ir.ArrayCall, c ctx) string {
	target := x.T.(*ir.Result).Elem.(*ir.Array)
	source := e.temp()
	message := "format!(\"largo de arreglo incorrecto: se esperaba {}, llegó {}\", " + e.rustType(target.Len, false) + ", " + source + ".len())"
	result := e.rustType(target, false)
	if !ir.CollectionCopies(target.Elem) {
		code := "<" + result + " as ::std::convert::TryFrom<::std::vec::Vec<_>>>::try_from(" +
			e.moveArrayValues(x.X) + ").map_err(|" + source + "| " + e.basicError(message) + ")"
		return e.valueAdapt(code, x.Type(), c)
	}
	convert := e.fixedArrayRef(target, source)
	if ir.IsCopy(target.Elem) {
		convert += ".copied()"
	} else {
		items, index := e.temp(), e.temp()
		convert += ".map(|" + items + "| ::std::array::from_fn::<_, " + e.rustType(target.Len, false) + ", _>(|" + index +
			"| " + e.enumCaseCopy(items+"["+index+"]", target.Elem.(*ir.Enum)) + "))"
	}
	code := "{ let " + source + " = " + e.arraySlice(x.X) + "; " +
		convert + ".map_err(|_| " + e.basicError(message) + ") }"
	return e.valueAdapt(code, x.Type(), c)
}
