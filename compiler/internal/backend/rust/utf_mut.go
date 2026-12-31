package rust

import (
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

func utfMutableParam(v *ir.Var) bool {
	return v.Type == ir.UTF && v.Mode == "&" && !v.Generic && !v.Variadic
}

func utfMutation(name string) bool {
	switch name {
	case "push", "pop", "tryPop", "clear", "reserve":
		return true
	}
	return false
}

func (e *emitter) utfMutable(x ir.Expr) string {
	if coerce, ok := x.(*ir.InterfaceValue); ok {
		x = coerce.X
	}
	x = e.captureExpr(x)
	switch x := x.(type) {
	case *ir.MutableTemp:
		return "&mut (" + e.expr(x.X, owned) + ")"
	case *ir.VarRef:
		if x.Var.MutableView || x.Var.Borrowed || x.Var.Param && x.Var.Mode == "&" {
			return "&mut *" + e.varName(x.Var)
		}
	case *ir.Call:
		if b := x.Func.ReturnBorrow; b != nil && b.Mutable {
			return e.expr(x, view)
		}
	case *ir.Unwrap:
		return e.place(x)
	}
	return "&mut " + e.place(x)
}

func (e *emitter) utfMutableSupport() {
	runtime := erasedUTFMutRuntime
	if e.usesTasks {
		runtime = strings.Replace(runtime, "ErasedMut: ErasedSource", "ErasedMut: ErasedSource + Send + Sync", 1)
	}
	e.sb.WriteString(runtime)
}

const erasedUTFOwnedSource = `
    impl ErasedSource for UtfValue {
        fn erased_utf(&self) -> UtfView<'_> { self.as_utf() }
    }
`

const erasedUTFMutRuntime = `
    pub(crate) trait ErasedMut: ErasedSource {
        fn text_push(&mut self, s: &str);
        fn text_pop(&mut self) -> Option<char>;
        fn text_clear(&mut self);
        fn text_reserve(&mut self, n: usize);
        fn take_value(&mut self) -> UtfValue;
        fn replace_value(&mut self, value: UtfValue);
    }

    macro_rules! mut_text {
        ($($ty:ty => $variant:ident),*) => {$(
            impl ErasedMut for $ty {
                fn text_push(&mut self, s: &str) { Utf::text_push(self, s) }
                fn text_pop(&mut self) -> Option<char> { Utf::text_pop(self) }
                fn text_clear(&mut self) { Utf::text_clear(self) }
                fn text_reserve(&mut self, n: usize) { Utf::text_reserve(self, n) }
                fn take_value(&mut self) -> UtfValue {
                    UtfValue::$variant(std::mem::replace(self, Self::from_text("")))
                }
                fn replace_value(&mut self, value: UtfValue) {
                    *self = match value {
                        UtfValue::$variant(text) => text,
                        other => Self::from_text(&other.as_utf().text()),
                    };
                }
            }
        )*};
    }
    mut_text!(String => U8, Utf16 => U16, Utf32 => U32);

    impl UtfValue {
        fn as_erased_mut(&mut self) -> &mut dyn ErasedMut {
            match self {
                Self::U8(s) => s,
                Self::U16(s) => s,
                Self::U32(s) => s,
            }
        }
    }
    impl ErasedMut for UtfValue {
        fn text_push(&mut self, s: &str) { self.as_erased_mut().text_push(s) }
        fn text_pop(&mut self) -> Option<char> { self.as_erased_mut().text_pop() }
        fn text_clear(&mut self) { self.as_erased_mut().text_clear() }
        fn text_reserve(&mut self, n: usize) { self.as_erased_mut().text_reserve(n) }
        fn take_value(&mut self) -> UtfValue {
            std::mem::replace(self, UtfValue::U8(String::new()))
        }
        fn replace_value(&mut self, value: UtfValue) { *self = value; }
    }

    // Move the buffer into the generic parameter's sized storage for the
    // duration of the exclusive call. Restore it even if the call fails.
    pub(crate) struct UtfWriteback<'a> {
        target: &'a mut dyn ErasedMut,
        pub(crate) value: UtfValue,
    }
    impl<'a> UtfWriteback<'a> {
        pub(crate) fn new(target: &'a mut dyn ErasedMut) -> Self {
            let value = target.take_value();
            Self { target, value }
        }
    }
    impl Drop for UtfWriteback<'_> {
        fn drop(&mut self) {
            let value = std::mem::replace(&mut self.value, UtfValue::U8(String::new()));
            self.target.replace_value(value);
        }
    }
`
