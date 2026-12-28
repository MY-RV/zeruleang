#![forbid(unsafe_code)]
// Generado por zer desde nested.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

pub(crate) trait ZrErrorTrait: 'static {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait>;
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait;
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait;
    fn errmsg(&self) -> String;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn ZrErrorTrait> {
    fn clone(&self) -> Self { self.__zr_clone_error() }
}
impl ZrErrorTrait for ::std::boxed::Box<dyn ZrErrorTrait> {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait> { ZrErrorTrait::__zr_clone_error(&**self) }
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait { &**self }
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait { &mut **self }
    fn errmsg(&self) -> String { ZrErrorTrait::errmsg(&**self) }
}
pub(crate) type ZrError = ::std::boxed::Box<dyn ZrErrorTrait>;
#[derive(Clone)]
struct ZrBasicError(String);
impl ZrErrorTrait for ZrBasicError {
    fn __zr_clone_error(&self) -> ZrError { ::std::boxed::Box::new(self.clone()) }
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait { self }
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait { self }
    fn errmsg(&self) -> String { self.0.clone() }
}
impl ::std::convert::From<String> for ZrError {
    fn from(message: String) -> Self { ::std::boxed::Box::new(ZrBasicError(message)) }
}
impl ::std::fmt::Display for dyn ZrErrorTrait {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { f.write_str(&self.errmsg()) }
}
impl ::std::fmt::Debug for dyn ZrErrorTrait {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { ::std::fmt::Display::fmt(self, f) }
}

mod zr_rt {
    pub(super) fn caught_error(payload: ::std::boxed::Box<dyn ::std::any::Any + Send>) -> super::ZrError {
        super::ZrError::from(message(payload.as_ref()))
    }
    pub(super) fn run(main: fn()) {
        ::std::panic::set_hook(::std::boxed::Box::new(|_| {}));
        if let Err(error) = ::std::panic::catch_unwind(main) {
            eprintln!("limitación: {}", message(error.as_ref()));
            ::std::process::exit(1);
        }
    }
    pub(super) fn message(payload: &(dyn ::std::any::Any + Send)) -> ::std::string::String {
        let message = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap_or("fallo de la máquina");
        if message.contains("overflow") { "overflow entero".to_string() }
        else if message.contains("divide by zero") || message.contains("divisor of zero") { "división entera por cero".to_string() }
        else if message.contains("index out of bounds") { "índice fuera de rango".to_string() }
        else if message.contains("Option::unwrap()") { "valor vacío: revisa si es nil".to_string() }
        else { message.to_string() }
    }
}

fn __zr_quote(out: &mut ::std::string::String, chars: impl ::std::iter::Iterator<Item = char>, quote: char) {
    out.push(quote);
    for c in chars {
        match c {
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '\0' => out.push_str("\\0"),
            '\\' => out.push_str("\\\\"),
            c if c == quote || quote == '"' && matches!(c, '{' | '}') => { out.push('\\'); out.push(c); }
            c if c.is_ascii_control() => ::std::fmt::Write::write_fmt(out, format_args!("\\x{:02x}", c as u32)).unwrap(),
            c => out.push(c),
        }
    }
    out.push(quote);
}

pub(crate) trait ZrPrint { fn render(&self, out: &mut ::std::string::String, nested: bool); }
impl crate::ZrPrint for String {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        let s: &str = self;
        if nested { crate::__zr_quote(out, s.chars(), '"'); } else { out.push_str(s); }
    }
}
impl crate::ZrPrint for i32 {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        ::std::fmt::Write::write_fmt(out, format_args!("{}", self)).unwrap();
    }
}
impl crate::ZrPrint for str {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        let s: &str = self;
        if nested { crate::__zr_quote(out, s.chars(), '"'); } else { out.push_str(s); }
    }
}
impl<T0, T1> crate::ZrPrint for (T0, T1) where T0: crate::ZrPrint, T1: crate::ZrPrint {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push('(');
        crate::ZrPrint::render(&(self).0, out, true);
        out.push_str(", ");
        crate::ZrPrint::render(&(self).1, out, true);
        out.push(')');
    }
}
impl<T: crate::ZrPrint + ?Sized> crate::ZrPrint for &T {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        crate::ZrPrint::render(&**self, out, nested);
    }
}
impl<T: crate::ZrPrint + ?Sized> crate::ZrPrint for &mut T {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        crate::ZrPrint::render(&**self, out, nested);
    }
}
impl<T: crate::ZrPrint> crate::ZrPrint for ::std::option::Option<T> {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        match self {
            ::std::option::Option::Some(value) => {
                crate::ZrPrint::render(value, out, nested);
            }
            ::std::option::Option::None => out.push_str("nil"),
        }
    }
}
impl<T: crate::ZrPrint> crate::ZrPrint for ::std::vec::Vec<T> {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push('[');
        for (i, item) in (self).iter().enumerate() {
            if i != 0 { out.push_str(", "); }
            crate::ZrPrint::render(item, out, true);
        }
        out.push(']');
    }
}
impl<T: crate::ZrPrint> crate::ZrPrint for [T] {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push('[');
        for (i, item) in (self).iter().enumerate() {
            if i != 0 { out.push_str(", "); }
            crate::ZrPrint::render(item, out, true);
        }
        out.push(']');
    }
}

#[derive(Clone)]
pub(crate) enum __zr_union_1 {
    Case0(Marca),
    Case1(String),
}

struct Marca {
    n: i32,
}

#[derive(PartialEq, Eq, Debug)]
#[repr(u8)]
enum Turno {
    Uno,
    Dos,
}
impl Turno {
    fn __zr_values_1() -> &'static [Self; 2] {
        static VALUES: [Turno; 2] = [Turno::Uno, Turno::Dos];
        &VALUES
    }
    fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "Uno" => (Some(Self::Uno), None),
            "Dos" => (Some(Self::Dos), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Turno")))),
        }
    }

    fn __zr_clone2(&self) -> Turno {
        return Turno::Dos;
    }
}
impl ::std::fmt::Display for Turno {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::Uno => "Uno",
            Self::Dos => "Dos",
        })
    }
}

impl Marca {
    fn __zr_clone(&self) -> Marca {
        return Marca { n: self.n + 10 };
    }
}

impl ::std::clone::Clone for Marca {
    fn clone(&self) -> Self { self.__zr_clone() }
}

impl ::std::clone::Clone for Turno {
    fn clone(&self) -> Self { self.__zr_clone2() }
}

fn par() -> (Marca, i32) {
    return (Marca { n: 4 }, 2);
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let a: Option<Marca> = Some(Marca { n: 1 });
    let b: __zr_union_1 = __zr_union_1::Case0(Marca { n: 2 });
    let t: (Marca, Turno) = (Marca { n: 3 }, Turno::Uno);
    println!("{}", { let mut __zr_out_4 = String::new(); crate::ZrPrint::render(&((a).clone()), &mut __zr_out_4, false); __zr_out_4 });
    println!("{}", { let mut __zr_out_5 = String::new(); crate::ZrPrint::render(&((b).clone()), &mut __zr_out_5, false); __zr_out_5 });
    println!("{}", { let mut __zr_out_6 = String::new(); crate::ZrPrint::render(&((t).clone()), &mut __zr_out_6, false); __zr_out_6 });
    println!("{}", { let mut __zr_out_7 = String::new(); crate::ZrPrint::render(&((par()).clone()), &mut __zr_out_7, false); __zr_out_7 });
    println!("{}", Turno::Uno.__zr_clone2());
    let xs: Vec<Marca> = vec![Marca { n: 5 }];
    let mut __zr_found_4: bool = false;
    let prestada = (&(xs)).get(0usize).inspect(|_| __zr_found_4 = true);
    let _: Option<ZrError> = (if __zr_found_4 { None } else { Some(ZrError::from(String::from("no hay un elemento en esa posición"))) });
    println!("{}", { let mut __zr_out_8 = String::new(); crate::ZrPrint::render(&(prestada), &mut __zr_out_8, false); __zr_out_8 });
    let (propia, _) = (match (((&(xs)).get(0usize)).cloned()).ok_or_else(|| ZrError::from(String::from("no hay un elemento en esa posición"))) { ::std::result::Result::Ok(__zr_value_9) => (Some(__zr_value_9), None), ::std::result::Result::Err(__zr_error_10) => (None, Some(__zr_error_10)) });
    println!("{}", { let mut __zr_out_11 = String::new(); crate::ZrPrint::render(&(propia), &mut __zr_out_11, false); __zr_out_11 });
    println!("{}", { let mut __zr_out_12 = String::new(); crate::ZrPrint::render(&({ let mut __zr_tmp_13 = ::std::iter::IntoIterator::into_iter((&(xs)).to_vec()); let __zr_tmp_15 = &(::std::boxed::Box::new(|m: &Marca| true)); let mut __zr_tmp_16 = ::std::vec::Vec::new(); while let Some(__zr_tmp_14) = ::std::iter::Iterator::next(&mut __zr_tmp_13) { if (__zr_tmp_15)(&__zr_tmp_14) { __zr_tmp_16.push(__zr_tmp_14); } } __zr_tmp_16 }), &mut __zr_out_12, false); __zr_out_12 });
    println!("{}", { let mut __zr_out_18 = String::new(); crate::ZrPrint::render(&(xs), &mut __zr_out_18, false); __zr_out_18 });
}
impl crate::ZrPrint for Marca {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push_str("Marca { ");
        out.push_str("n: ");
        crate::ZrPrint::render(&self.n, out, true);
        out.push_str(" }");
    }
}
impl crate::ZrPrint for Turno {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        ::std::fmt::Write::write_fmt(out, format_args!("{}", self)).unwrap();
    }
}
impl crate::ZrPrint for __zr_union_1 {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        match self {
            Self::Case0(value) => {
                crate::ZrPrint::render(value, out, nested);
            }
            Self::Case1(value) => {
                crate::ZrPrint::render(value, out, nested);
            }
        }
    }
}
