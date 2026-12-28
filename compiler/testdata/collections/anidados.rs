#![forbid(unsafe_code)]
// Generado por zer desde anidados.zr. No editar.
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
impl<K: crate::ZrPrint, V: crate::ZrPrint> crate::ZrPrint for ::zrrt::collections::HashMap<K, V> {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push('{');
        for (i, item) in self.iter().enumerate() {
            if i != 0 { out.push_str(", "); }
            crate::ZrPrint::render(&item.0, out, true);
            out.push_str(": ");
            crate::ZrPrint::render(&item.1, out, true);
        }
        out.push('}');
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

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut grupos: ::zrrt::collections::HashMap<String, Vec<i32>> = ::zrrt::collections::HashMap::<String, Vec<i32>>::new();
    { let __zr_tmp_0 = (grupos).get_or_set(String::from("rojo"), vec![]); let __zr_tmp_1 = 4; let __zr_tmp_2 = &mut ((*__zr_tmp_0)); __zr_tmp_2.push(__zr_tmp_1);  };
    { let __zr_tmp_3 = (grupos).get_or_set(String::from("rojo"), vec![90]); let __zr_tmp_4 = 5; let __zr_tmp_5 = &mut ((*__zr_tmp_3)); __zr_tmp_5.push(__zr_tmp_4);  };
    println!("{}", { let mut __zr_out_6 = String::new(); crate::ZrPrint::render(&(grupos), &mut __zr_out_6, false); __zr_out_6 });
    let mut matriz: ::zrrt::collections::HashMap<i32, ::zrrt::collections::HashMap<String, Vec<i32>>> = ::zrrt::collections::HashMap::<i32, ::zrrt::collections::HashMap<String, Vec<i32>>>::new();
    (matriz).set(1, grupos);
    ((matriz).get_or_set(2, ::zrrt::collections::HashMap::<String, Vec<i32>>::new())).set(String::from("azul"), vec![6]);
    println!("{}", { let mut __zr_out_7 = String::new(); crate::ZrPrint::render(&(matriz), &mut __zr_out_7, false); __zr_out_7 });
    let par: (::zrrt::collections::HashMap<i32, ::zrrt::collections::HashMap<String, Vec<i32>>>, i32) = (matriz, 7);
    let mut opcional: Option<::zrrt::collections::HashMap<String, Option<i32>>> = Some(::zrrt::collections::HashMap::<String, Option<i32>>::new());
    if (opcional).is_some() {
        ((opcional).as_mut().unwrap()).set(String::from("vacío"), None);
        let mut __zr_found_3: bool = false;
        let vacio = ((opcional).as_ref().unwrap()).get::<str>("vacío").inspect(|_| __zr_found_3 = true).and_then(|v| v.as_ref());
        let fallo: Option<ZrError> = (if __zr_found_3 { None } else { Some(ZrError::from(String::from("la clave no está"))) });
        println!("{} {} {}", !(vacio).is_some() && !(fallo).is_some(), ((opcional).as_ref().unwrap()).contains::<str>("vacío"), ((opcional).as_ref().unwrap()).contains::<str>("otro"));
    }
    println!("{}", (par.0).len());
}
