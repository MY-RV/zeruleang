#![forbid(unsafe_code)]
// Generado por zer desde conjunto.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

pub(crate) trait ZrErrorTrait: 'static + Send {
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
    pub(super) struct Failure { pub message: ::std::string::String }
    pub(super) fn fail(message: &str) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string() })
    }
    pub(super) fn raise(error: super::ZrError) -> ! { ::std::panic::panic_any(error) }
    pub(super) fn caught_error(payload: ::std::boxed::Box<dyn ::std::any::Any + Send>) -> super::ZrError {
        let payload = match payload.downcast::<super::ZrError>() { Ok(error) => return *error, Err(payload) => payload };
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
        if let Some(e) = payload.downcast_ref::<Failure>() { return e.message.clone(); }
        if let Some(e) = payload.downcast_ref::<super::ZrError>() { return e.to_string(); }
        let message = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap_or("fallo de la máquina");
        if message.contains("overflow") { "overflow entero".to_string() }
        else if message.contains("divide by zero") || message.contains("divisor of zero") { "división entera por cero".to_string() }
        else if message.contains("index out of bounds") { "índice fuera de rango".to_string() }
        else if message.contains("Option::unwrap()") { "valor vacío: revisa si es nil".to_string() }
        else { message.to_string() }
    }
}

pub(crate) trait ZrPrint { fn render(&self, out: &mut ::std::string::String, nested: bool); }
impl crate::ZrPrint for i32 {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        ::std::fmt::Write::write_fmt(out, format_args!("{}", self)).unwrap();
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

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut s: ::zrrt::collections::HashSet<i32> = ::zrrt::collections::HashSet::<i32>::new();
    (s).add(1);
    let (_, alta) = (match (s).try_add(2).map_err(|msg| ZrError::from(String::from(msg))) { ::std::result::Result::Ok(__zr_value_0) => ((), None), ::std::result::Result::Err(__zr_error_1) => ((), Some(__zr_error_1)) });
    if (alta).is_some() {
        crate::zr_rt::raise((alta).unwrap());
    }
    (s).add(1);
    let (_, duplicado) = (match (s).try_add(1).map_err(|msg| ZrError::from(String::from(msg))) { ::std::result::Result::Ok(__zr_value_2) => ((), None), ::std::result::Result::Err(__zr_error_3) => ((), Some(__zr_error_3)) });
    if (duplicado).is_some() {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((duplicado).as_ref().unwrap())));
    }
    println!("{} {} {}", { let mut __zr_out_4 = String::new(); crate::ZrPrint::render(&(s), &mut __zr_out_4, false); __zr_out_4 }, (s).len(), (s).contains::<i32>(&(2)));
    let copia: ::zrrt::collections::HashSet<i32> = s.clone();
    let (_, baja) = (match (s).remove::<i32>(&(1)).map_err(|msg| ZrError::from(String::from(msg))) { ::std::result::Result::Ok(__zr_value_5) => ((), None), ::std::result::Result::Err(__zr_error_6) => ((), Some(__zr_error_6)) });
    if (baja).is_some() {
        crate::zr_rt::raise((baja).unwrap());
    }
    let (_, falta) = (match (s).remove::<i32>(&(1)).map_err(|msg| ZrError::from(String::from(msg))) { ::std::result::Result::Ok(__zr_value_7) => ((), None), ::std::result::Result::Err(__zr_error_8) => ((), Some(__zr_error_8)) });
    if (falta).is_some() {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((falta).as_ref().unwrap())));
    }
    (s).add(1);
    println!("{} {}", { let mut __zr_out_9 = String::new(); crate::ZrPrint::render(&(s), &mut __zr_out_9, false); __zr_out_9 }, (&s == &copia));
    for x in (s).iter() {
        println!("{}", (*x));
    }
    println!("{}", { let mut __zr_out_10 = String::new(); crate::ZrPrint::render(&({ let __zr_tmp_13 = &s; let mut __zr_tmp_11 = __zr_tmp_13.iter().copied(); let __zr_tmp_14 = &(::std::boxed::Box::new(|x: i32| x * 2)); let mut __zr_tmp_15 = ::std::vec::Vec::new(); while let Some(__zr_tmp_12) = ::std::iter::Iterator::next(&mut __zr_tmp_11) { __zr_tmp_15.push((__zr_tmp_14)(__zr_tmp_12)); } __zr_tmp_15 }), &mut __zr_out_10, false); __zr_out_10 });
    println!("{}", (({ let __zr_tmp_19 = &s; let mut __zr_tmp_17 = __zr_tmp_19.iter().copied(); let __zr_tmp_20 = &(::std::boxed::Box::new(|x: i32| x == 1)); let mut __zr_tmp_21 = ::std::vec::Vec::new(); while let Some(__zr_tmp_18) = ::std::iter::Iterator::next(&mut __zr_tmp_17) { if (__zr_tmp_20)(__zr_tmp_18) { __zr_tmp_21.push(__zr_tmp_18); } } __zr_tmp_21 }).len()));
    (s).clear();
    println!("{} {} {}", (s).len(), (s).contains::<i32>(&(1)), (&s != &copia));
}
