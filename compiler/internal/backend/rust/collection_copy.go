package rust

import "github.com/my-rv/zeruleang/compiler/internal/ir"

// Ptr no implementa Clone. Como en vec![v; n], la última posición
// recibe el propio relleno y solo las anteriores necesitan otra dirección.
func (e *emitter) pushFill(dst, n, value string, elem ir.Type) string {
	return "for _ in 1.." + n + " { " + dst + ".push(" + e.clonePlace(value, elem) + "); } " +
		"if " + n + " != 0 { " + dst + ".push(" + value + "); } "
}

func (e *emitter) fixedFill(dst, value string, elem ir.Type) string {
	if !needsPointerClone(elem) {
		return dst + ".fill(" + value + "); "
	}
	last, rest, item := e.temp(), e.temp(), e.temp()
	return "if let Some((" + last + ", " + rest + ")) = " + dst + ".split_last_mut() { for " +
		item + " in " + rest + " { *" + item + " = " + e.clonePlace(value, elem) + "; } *" + last + " = " + value + "; } "
}

func (e *emitter) copyFromValue(target *ir.Array, source ir.Expr) string {
	if ir.IsFixedArray(source.Type()) {
		return e.copyExpr(source)
	}
	value := e.fixedArrayRef(target, e.arraySlice(source))
	const checkLen = ".unwrap_or_else(|_| panic!(\"copyFrom needs two arrays of the same length\"))"
	if needsPointerClone(target) {
		return e.clonePlace(value+checkLen, target)
	}
	return value + ".cloned()" + checkLen
}
