package rust

import (
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

func utfVariant(t ir.Type) string {
	switch t {
	case ir.String:
		return "U8"
	case ir.Utf16:
		return "U16"
	case ir.Utf32:
		return "U32"
	}
	return ""
}

func (e *emitter) utfOwned(x ir.Expr) string {
	if variant := utfVariant(x.Type()); variant != "" {
		return "crate::" + e.textModule + "::UtfValue::" + variant + "(" + e.expr(x, owned) + ")"
	}
	return e.textOwned(e.utfInputView(x), ir.UTF)
}

func (e *emitter) utfInputView(x ir.Expr) string {
	code := e.textView(x)
	if variant := utfVariant(x.Type()); variant != "" {
		return "crate::" + e.textModule + "::UtfView::" + variant + "(" + code + ")"
	}
	if e.usesGenericUTF {
		return "crate::" + e.textModule + "::SourceRef::borrowed_utf(" + code + ")"
	}
	return "crate::" + e.textModule + "::ErasedSource::erased_utf(" + code + ")"
}

func (e *emitter) utfView(x ir.Expr) string {
	if code, ok := e.enumTablePlace(x); ok {
		return code
	}
	switch x := x.(type) {
	case *ir.InterfaceValue:
		return e.utfInputView(x.X)
	case *ir.VarRef:
		if utfMutableParam(x.Var) {
			return "crate::" + e.textModule + "::ErasedSource::erased_utf(&*" + e.varName(x.Var) + ")"
		}
		if x.Var.IsView || x.Var.Param && x.Var.Mode == "" {
			return e.expr(x, view)
		}
	case *ir.StringCall:
		if x.View {
			return e.textCall(x, view)
		}
	case *ir.Call:
		if x.Func.ReturnBorrow != nil && !x.Func.ReturnBorrow.Mutable {
			return e.expr(x, view)
		}
	case *ir.Invoke:
		if x.T.ReturnBorrow != nil {
			return e.expr(x, view)
		}
	case *ir.ViewValue:
		return e.utfView(x.X)
	case *ir.ViewBlock:
		return e.expr(x, view)
	}
	return "(" + e.expr(x, natural) + ").as_utf()"
}

func (e *emitter) utfCall(x *ir.StringCall, c ctx) string {
	recv := "(" + e.utfView(x.X) + ")"
	switch x.Name {
	case "runes":
		return recv + ".runes()"
	case "toRunes":
		return e.valueAdapt(recv+".runes().collect::<Vec<char>>()", x.T, c)
	case "trim":
		code := recv + ".trim()"
		if c == owned {
			return e.textOwned(code, x.T)
		}
		return code
	case "split":
		return e.valueAdapt(recv+".split(&("+e.text8(x.Args[0])+"))", x.T, c)
	}
	var args []string
	for _, a := range x.Args {
		args = append(args, "("+e.text8(a)+").as_str()")
	}
	name := map[string]string{"toUpper": "to_uppercase", "toLower": "to_lowercase", "replace": "replace"}[x.Name]
	call := "." + name + "(" + strings.Join(args, ", ") + ")"
	return e.valueAdapt(recv+".map_text(|value| value"+call+")", x.T, c)
}

const erasedUTFRuntime = `
    #[derive(Clone, Debug)]
    pub(crate) enum UtfValue { U8(String), U16(Utf16), U32(Utf32) }

    #[derive(Clone, Copy)]
    pub(crate) enum UtfView<'a> { U8(&'a str), U16(&'a [[u8; 2]]), U32(&'a [[u8; 4]]) }

    impl UtfValue {
        pub(crate) fn as_utf(&self) -> UtfView<'_> {
            match self {
                Self::U8(s) => UtfView::U8(s),
                Self::U16(s) => UtfView::U16(s),
                Self::U32(s) => UtfView::U32(s),
            }
        }
    }

    impl<'a> UtfView<'a> {
        pub(crate) fn to_owned(self) -> UtfValue {
            match self {
                Self::U8(s) => UtfValue::U8(s.to_owned()),
                Self::U16(s) => UtfValue::U16(Utf16(s.to_vec())),
                Self::U32(s) => UtfValue::U32(Utf32(s.to_vec())),
            }
        }
        pub(crate) fn text(self) -> String {
            match self {
                Self::U8(s) => s.text(),
                Self::U16(s) => s.text(),
                Self::U32(s) => s.text(),
            }
        }
        pub(crate) fn runes(self) -> Runes<'a> {
            match self {
                Self::U8(s) => s.runes(),
                Self::U16(s) => s.runes(),
                Self::U32(s) => s.runes(),
            }
        }
        pub(crate) fn trim(self) -> Self {
            match self {
                Self::U8(s) => Self::U8(s.trim()),
                Self::U16(s) => Self::U16(s.text_trim(true, true)),
                Self::U32(s) => Self::U32(s.text_trim(true, true)),
            }
        }
        fn build(self, text: String) -> UtfValue {
            match self {
                Self::U8(_) => UtfValue::U8(text),
                Self::U16(_) => UtfValue::U16(Utf16::from_text(&text)),
                Self::U32(_) => UtfValue::U32(Utf32::from_text(&text)),
            }
        }
        pub(crate) fn map_text(self, f: impl FnOnce(String) -> String) -> UtfValue {
            self.build(f(self.text()))
        }
        pub(crate) fn split(self, sep: &str) -> Vec<UtfValue> {
            self.text().split(sep).map(|part| self.build(part.to_owned())).collect()
        }
    }

    pub(crate) trait ErasedSource {
        fn erased_utf(&self) -> UtfView<'_>;
    }
    impl ErasedSource for str {
        fn erased_utf(&self) -> UtfView<'_> { UtfView::U8(self) }
    }
    impl ErasedSource for String {
        fn erased_utf(&self) -> UtfView<'_> { UtfView::U8(self) }
    }
    impl ErasedSource for [[u8; 2]] {
        fn erased_utf(&self) -> UtfView<'_> { UtfView::U16(self) }
    }
    impl ErasedSource for Utf16 {
        fn erased_utf(&self) -> UtfView<'_> { UtfView::U16(self) }
    }
    impl ErasedSource for [[u8; 4]] {
        fn erased_utf(&self) -> UtfView<'_> { UtfView::U32(self) }
    }
    impl ErasedSource for Utf32 {
        fn erased_utf(&self) -> UtfView<'_> { UtfView::U32(self) }
    }
`
