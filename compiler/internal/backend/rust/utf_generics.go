package rust

import (
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

func usesErasedUTFInstantiation(fn *ir.Func) bool {
	base := baseFunc(fn)
	return instantiatedErasedUTF(base.TypeParams, fn.TypeArgs) ||
		instantiatedErasedUTF(base.ReceiverParams, fn.ReceiverArgs)
}

func instantiatedErasedUTF(params []*ir.TypeParam, args []ir.Type) bool {
	for i, p := range params {
		if i < len(args) && args[i] == ir.UTF && p.Has("UTF") {
			return true
		}
	}
	return false
}

// SourceRef toma una vista Copy. Un lugar que ya está prestado en
// exclusiva se vuelve a prestar para leerlo sin mover su &mut.
func mutableTextReference(x ir.Expr) bool {
	switch x := x.(type) {
	case *ir.VarRef:
		return x.Var.MutableView || x.Var.Param && x.Var.Mode == "&"
	case *ir.Call:
		return x.Func.ReturnBorrow != nil && x.Func.ReturnBorrow.Mutable
	case *ir.Unwrap:
		return ir.OptionalMutableLoan(x.X)
	}
	return false
}

func (e *emitter) textSourceMethod(method string) string {
	source := "Source::"
	if e.usesGenericUTF {
		source = "SourceRef::borrowed_"
	}
	return "crate::" + e.textModule + "::" + source + method
}

func (e *emitter) genericUTFIdentity(x ir.Expr, index string) string {
	return "crate::" + e.textModule + "::SourceRef::borrowed_utf(" + e.textView(x) + ").address(" + index + ")"
}

func (e *emitter) genericUTFTransform(x *ir.StringCall, c ctx) string {
	view := "crate::" + e.textModule + "::SourceRef::borrowed_utf(" + e.textView(x.X) + ")"
	fromErased := "<" + e.rustType(x.X.Type(), false) + " as crate::" + e.textModule + "::Utf>::from_erased"
	if x.Name == "split" {
		code := view + ".split(&(" + e.text8(x.Args[0]) + ")).into_iter().map(|s| " + fromErased + "(s.as_utf())).collect::<" + e.vectorType + "<_>>()"
		return e.valueAdapt(code, x.T, c)
	}
	var args []string
	for _, arg := range x.Args {
		args = append(args, "("+e.text8(arg)+").as_str()")
	}
	name := map[string]string{"toUpper": "to_uppercase", "toLower": "to_lowercase", "replace": "replace"}[x.Name]
	code := view + ".map_text(|s| s." + name + "(" + strings.Join(args, ", ") + "))"
	return e.valueAdapt(fromErased+"(("+code+").as_utf())", x.T, c)
}

// A concrete view is an ordinary reference; an erased view carries its encoding
// alongside the reference. The associated lifetime works for both layouts.
func genericUTFRuntime(runtime string) string {
	return strings.NewReplacer(
		"pub(crate) fn units<S: Source + ?Sized>(source: &S) -> impl Iterator<Item=S::Unit> + '_ {",
		"pub(crate) fn units<'a, S: SourceRef<'a> + 'a>(source: S) -> impl Iterator<Item=S::Unit> + 'a {",
		"(0..source.unit_len()).map(move |i| source.unit_at(i))",
		"(0..source.borrowed_unit_len()).map(move |i| source.borrowed_unit_at(i))",
		"trait Source {", "trait Source: ErasedSource {",
		"type View: Source<Unit=Self::Unit> + ?Sized;",
		"type View<'a>: SourceRef<'a, Unit=Self::Unit> where Self: 'a;",
		"type View=str;", "type View<'a> = &'a str;",
		"type View=[[u8; 2]];", "type View<'a> = &'a [[u8; 2]];",
		"type View=[[u8; 4]];", "type View<'a> = &'a [[u8; 4]];",
		"->&Self::View", "->Self::View<'_>",
		"fn from_text(s:&str)->Self;", "fn from_text(s:&str)->Self;\n        fn from_erased(s: UtfView<'_>) -> Self { Self::from_text(&s.text()) }",
	).Replace(runtime)
}

const genericErasedUTFRuntime = `
    pub(crate) trait SourceRef<'a>: Copy {
        type Unit: Copy + std::fmt::Display + PartialEq;
        type View: SourceRef<'a, Unit=Self::Unit>;
        fn borrowed_text(self) -> String;
        fn borrowed_unit_at(self, index: usize) -> Self::Unit;
        fn borrowed_unit_len(self) -> usize;
        fn borrowed_runes(self) -> Runes<'a>;
        fn borrowed_text_slice(self, lo: usize, hi: Option<usize>) -> Self::View;
        fn borrowed_text_trim(self, start: bool, end: bool) -> Self::View;
        fn borrowed_utf(self) -> UtfView<'a>;
    }
    impl<'a, S: Source + ?Sized> SourceRef<'a> for &'a S {
        type Unit = S::Unit;
        type View = S::View<'a>;
        fn borrowed_text(self) -> String { self.text() }
        fn borrowed_unit_at(self, index: usize) -> Self::Unit { self.unit_at(index) }
        fn borrowed_unit_len(self) -> usize { self.unit_len() }
        fn borrowed_runes(self) -> Runes<'a> { self.runes() }
        fn borrowed_text_slice(self, lo: usize, hi: Option<usize>) -> Self::View { self.text_slice(lo, hi) }
        fn borrowed_text_trim(self, start: bool, end: bool) -> Self::View { self.text_trim(start, end) }
        fn borrowed_utf(self) -> UtfView<'a> { self.erased_utf() }
    }

    #[derive(Clone, Copy, PartialEq)]
    pub(crate) enum UtfUnit { U8(u8), U16(u16), U32(char) }
    impl std::fmt::Display for UtfUnit {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                Self::U8(unit) => std::fmt::Display::fmt(unit, f),
                Self::U16(unit) => std::fmt::Display::fmt(unit, f),
                Self::U32(unit) => std::fmt::Display::fmt(unit, f),
            }
        }
    }

    impl<'a> SourceRef<'a> for UtfView<'a> {
        type Unit = UtfUnit;
        type View = Self;
        fn borrowed_text(self) -> String { self.text() }
        fn borrowed_unit_at(self, index: usize) -> Self::Unit {
            match self {
                Self::U8(s) => UtfUnit::U8(s.unit_at(index)),
                Self::U16(s) => UtfUnit::U16(s.unit_at(index)),
                Self::U32(s) => UtfUnit::U32(s.unit_at(index)),
            }
        }
        fn borrowed_unit_len(self) -> usize {
            match self {
                Self::U8(s) => s.len(),
                Self::U16(s) => s.len(),
                Self::U32(s) => s.len(),
            }
        }
        fn borrowed_runes(self) -> Runes<'a> { self.runes() }
        fn borrowed_text_slice(self, lo: usize, hi: Option<usize>) -> Self {
            match self {
                Self::U8(s) => Self::U8(s.text_slice(lo, hi)),
                Self::U16(s) => Self::U16(s.text_slice(lo, hi)),
                Self::U32(s) => Self::U32(s.text_slice(lo, hi)),
            }
        }
        fn borrowed_text_trim(self, start: bool, end: bool) -> Self {
            match self {
                Self::U8(s) => Self::U8(s.text_trim(start, end)),
                Self::U16(s) => Self::U16(s.text_trim(start, end)),
                Self::U32(s) => Self::U32(s.text_trim(start, end)),
            }
        }
        fn borrowed_utf(self) -> Self { self }
    }
    impl UtfView<'_> {
        pub(crate) fn address(self, index: Option<usize>) -> *const () {
            match (self, index) {
                (Self::U8(s), None) => s.as_ptr().cast(),
                (Self::U16(s), None) => s.as_ptr().cast(),
                (Self::U32(s), None) => s.as_ptr().cast(),
                (Self::U8(s), Some(i)) => std::ptr::from_ref(&s.as_bytes()[i]).cast(),
                (Self::U16(s), Some(i)) => std::ptr::from_ref(&s[i]).cast(),
                (Self::U32(s), Some(i)) => std::ptr::from_ref(&s[i]).cast(),
            }
        }
    }
    impl Source for UtfValue {
        type Unit = UtfUnit;
        type View<'a> = UtfView<'a>;
        fn text(&self) -> String { self.as_utf().text() }
        fn unit_at(&self, index: usize) -> Self::Unit { self.as_utf().borrowed_unit_at(index) }
        fn unit_len(&self) -> usize { self.as_utf().borrowed_unit_len() }
        fn runes(&self) -> Runes<'_> { self.as_utf().runes() }
        fn text_slice(&self, lo: usize, hi: Option<usize>) -> UtfView<'_> {
            self.as_utf().borrowed_text_slice(lo, hi)
        }
        fn text_trim(&self, start: bool, end: bool) -> UtfView<'_> {
            self.as_utf().borrowed_text_trim(start, end)
        }
    }
    impl Utf for UtfValue {
        fn from_text(s: &str) -> Self { Self::U8(s.to_owned()) }
        fn from_erased(s: UtfView<'_>) -> Self { s.to_owned() }
        fn text_push(&mut self, suffix: &str) {
            match self {
                Self::U8(s) => Utf::text_push(s, suffix),
                Self::U16(s) => Utf::text_push(s, suffix),
                Self::U32(s) => Utf::text_push(s, suffix),
            }
        }
        fn text_pop(&mut self) -> Option<char> {
            match self {
                Self::U8(s) => Utf::text_pop(s),
                Self::U16(s) => Utf::text_pop(s),
                Self::U32(s) => Utf::text_pop(s),
            }
        }
        fn text_cap(&self) -> usize {
            match self {
                Self::U8(s) => Utf::text_cap(s),
                Self::U16(s) => Utf::text_cap(s),
                Self::U32(s) => Utf::text_cap(s),
            }
        }
        fn text_clear(&mut self) {
            match self {
                Self::U8(s) => Utf::text_clear(s),
                Self::U16(s) => Utf::text_clear(s),
                Self::U32(s) => Utf::text_clear(s),
            }
        }
        fn text_reserve(&mut self, n: usize) {
            match self {
                Self::U8(s) => Utf::text_reserve(s, n),
                Self::U16(s) => Utf::text_reserve(s, n),
                Self::U32(s) => Utf::text_reserve(s, n),
            }
        }
        fn text_set(&mut self, i: usize, v: UtfUnit) {
            match (self, v) {
                (Self::U8(s), UtfUnit::U8(v)) => Utf::text_set(s, i, v),
                (Self::U16(s), UtfUnit::U16(v)) => Utf::text_set(s, i, v),
                (Self::U32(s), UtfUnit::U32(v)) => Utf::text_set(s, i, v),
                _ => panic!("la unidad no corresponde a la codificación del texto"),
            }
        }
    }
`
