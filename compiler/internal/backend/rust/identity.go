package rust

import "github.com/my-rv/zeruleang/internal/ir"

func (e *emitter) identity(x *ir.Binary) string {
	left, right := e.identityAddress(x.X), e.identityAddress(x.Y)
	return "::std::ptr::eq(" + left + ", " + right + ")"
}

func (e *emitter) identityAddress(x ir.Expr) string {
	code := e.identityPointer(x)
	if globalBase(x) != nil || e.inlineLockPlace(x) {
		// Finish the read guard before evaluating another operand, even when
		// both places belong to the same global or lock.
		return "{ let address = " + code + "; address }"
	}
	return code
}

func (e *emitter) identityPointer(x ir.Expr) string {
	x = e.captureExpr(x)
	if t := x.Type(); ir.IsText(t) {
		switch t {
		case ir.UTF:
			types := "crate::" + e.textModule + "::UtfView::"
			return "match " + e.utfView(x) + " { " +
				types + "U8(s) => s.as_ptr().cast::<()>(), " +
				types + "U16(s) => s.as_ptr().cast::<()>(), " +
				types + "U32(s) => s.as_ptr().cast::<()>(), }"
		case ir.String, ir.Utf16, ir.Utf32:
			return "(" + e.textView(x) + ").as_ptr().cast::<()>()"
		default:
			if e.usesGenericUTF {
				return e.genericUTFIdentity(x, e.none)
			}
			return identityThinPtr(e.identityGenericTextView(x))
		}
	}
	if x.Type().Kind() == ir.KArray {
		return "(" + e.identityReference(x) + ").as_ptr().cast::<()>()"
	}
	if ix, ok := x.(*ir.Index); ok && ir.IsText(ix.X.Type()) {
		index := "(" + e.expr(ix.At, natural) + ") as usize"
		switch ix.X.Type() {
		case ir.String:
			return identityThinPtr("&(" + e.textView(ix.X) + ").as_bytes()[" + index + "]")
		case ir.Utf16, ir.Utf32:
			return identityThinPtr("&(" + e.textView(ix.X) + ")[" + index + "]")
		default:
			if e.usesGenericUTF {
				return e.genericUTFIdentity(ix.X, e.some+"("+index+")")
			}
			// The three UTF representations store each unit in as many bytes as
			// its decoded type. The address need not be a valid reference to it.
			source, at := e.temp(), e.temp()
			module := "crate::" + e.textModule + "::Source::"
			return "{ let " + source + " = " + e.identityGenericTextView(ix.X) + "; " +
				"let " + at + " = " + index + "; " +
				"assert!(" + at + " < " + module + "unit_len(" + source + "), \"index out of bounds\"); " +
				identityThinPtr(source) + ".wrapping_byte_add(" + at + " * ::std::mem::size_of::<" + e.rustType(ix.Type(), false) + ">()) }"
		}
	}
	return identityThinPtr(e.identityReference(x))
}

func identityThinPtr(reference string) string {
	return "::std::ptr::from_ref(" + reference + ").cast::<()>()"
}

func (e *emitter) identityGenericTextView(x ir.Expr) string {
	if v, ok := x.(*ir.VarRef); ok && v.Var.IsView {
		return e.textView(x)
	}
	return "crate::" + e.textModule + "::Source::text_slice(" + e.identityReference(x) + ", 0, " + e.none + ")"
}

func (e *emitter) identityReference(x ir.Expr) string {
	switch x := x.(type) {
	case *ir.VarRef:
		v := x.Var
		if v.MixedView {
			return e.expr(x, view)
		}
		if v.Borrowed || v.IsView || v.MutableView || v.Param && (v.AddressParam || v.Mode != "*" && (ir.BorrowedInput(v) || v == e.receiver || v.Type.Kind() == ir.KFunction)) {
			return "&*(" + e.varName(v) + ")"
		}
	case *ir.Unwrap:
		return "(" + e.identityReference(x.X) + ").as_ref().unwrap()"
	case *ir.Index:
		if v, ok := x.X.(*ir.VarRef); ok && ir.BorrowedVariadic(v.Var) {
			return "&*(" + e.readPlace(x) + ")"
		}
	}
	return "&(" + e.readPlace(x) + ")"
}
