#![forbid(unsafe_code)]
// Generado por zer desde uso_diario.zr. No editar.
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
impl<T: crate::ZrPrint> crate::ZrPrint for ::zrrt::collections::HashSet<T> {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push('{');
        for (i, item) in self.iter().enumerate() {
            if i != 0 { out.push_str(", "); }
            crate::ZrPrint::render(item, out, true);
        }
        out.push('}');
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

fn contar<K: ::std::clone::Clone + 'static + ::std::hash::Hash + ::std::cmp::Eq>(xs: &[K]) -> ::zrrt::collections::HashMap<K, i32> {
    let mut veces: ::zrrt::collections::HashMap<K, i32> = ::zrrt::collections::HashMap::<K, i32>::new();
    for x in (xs).iter() {
        let mut n = (veces).get_or_set((x).clone(), 0);
        (*n) += 1;
    }
    return veces;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut edades: ::zrrt::collections::HashMap<String, i32> = ::zrrt::collections::HashMap::<String, i32>::new();
    (edades).set(String::from("Ana"), 31);
    (edades).set(String::from("Luis"), 28);
    (edades).set(String::from("Ana"), 32);
    println!("{} {}", { let mut __zr_out_0 = String::new(); crate::ZrPrint::render(&(edades), &mut __zr_out_0, false); __zr_out_0 }, (edades).len());
    let mut __zr_found_14: bool = false;
    let edad: Option<i32> = (edades).get::<str>("Ana").inspect(|_| __zr_found_14 = true).copied();
    let _: Option<ZrError> = (if __zr_found_14 { None } else { Some(ZrError::from(String::from("la clave no está"))) });
    if (edad).is_some() {
        println!("Ana tiene {}", (edad).unwrap());
    }
    let err: Option<ZrError> = ((edades).try_set(String::from("Ana"), 40).map_err(|msg| ZrError::from(String::from(msg)))).err();
    println!("trySet: {}", (err).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (n, falla) = (match (edades).remove::<str>("Eva").map_err(|msg| ZrError::from(String::from(msg))) { ::std::result::Result::Ok(__zr_value_1) => (Some(__zr_value_1), None), ::std::result::Result::Err(__zr_error_2) => (None, Some(__zr_error_2)) });
    println!("{} {}", (n).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (falla).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let mut grupos: ::zrrt::collections::HashMap<String, Vec<String>> = ::zrrt::collections::HashMap::<String, Vec<String>>::new();
    { let __zr_tmp_3 = (grupos).get_or_set(String::from("rojo"), vec![]); let __zr_tmp_4 = String::from("auto"); let __zr_tmp_5 = &mut ((*__zr_tmp_3)); __zr_tmp_5.push(__zr_tmp_4);  };
    { let __zr_tmp_6 = (grupos).get_or_set(String::from("rojo"), vec![]); let __zr_tmp_7 = String::from("casa"); let __zr_tmp_8 = &mut ((*__zr_tmp_6)); __zr_tmp_8.push(__zr_tmp_7);  };
    for (i, __zr_tuple_16) in (grupos).iter().enumerate() {
        let color = &__zr_tuple_16.0;
        let cosas = &__zr_tuple_16.1;
        println!("{} {}: {}", i, color.as_str(), { let mut __zr_out_9 = String::new(); crate::ZrPrint::render(&(cosas), &mut __zr_out_9, false); __zr_out_9 });
    }
    for __zr_tuple_18 in (contar::<String>(&(vec![String::from("a"), String::from("b"), String::from("a")]))).iter() {
        let palabra = &__zr_tuple_18.0;
        let total = &__zr_tuple_18.1;
        println!("{} {}", palabra.as_str(), (*total));
    }
    let mut vistos: ::zrrt::collections::HashSet<i32> = ::zrrt::collections::HashSet::<i32>::new();
    for x in (&(vec![1, 2, 2, 3])).iter() {
        (vistos).add((*x));
    }
    println!("{} {}", { let mut __zr_out_10 = String::new(); crate::ZrPrint::render(&(vistos), &mut __zr_out_10, false); __zr_out_10 }, (vistos).contains::<i32>(&(2)));
}
