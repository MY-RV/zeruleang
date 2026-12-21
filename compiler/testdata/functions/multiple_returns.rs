#![forbid(unsafe_code)]
// Generado por zer desde multiple_returns.zr. No editar.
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

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let (n, err) = parse("42");
    if (err).is_some() {
        return;
    }
    println!("{}", (n).unwrap() + 1);
    let (_v, _e) = parse("");
    println!("{}", (_e).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (_v, _e) = parse("1");
    let mut a: Option<i32> = None;
    let mut e: Option<ZrError> = None;
    (a, e) = parse("1");
    if (e).is_some() {
        return;
    }
    println!("{}", (a).unwrap() + 2);
    let (v, _) = pair();
    println!("{}", v);
    let mut p: Option<i32> = None;
    let mut q: String = String::from("");
    let (__zr_tmp_0, __zr_tmp_1) = pair();
    p = Some(__zr_tmp_0);
    q = __zr_tmp_1;
    println!("{} {}", (p).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), q);
    let (_, _) = parse("1");
    let (mut left, mut right) = ordered();
    println!("{} {}", left, right);
    left = String::from("y");
    println!("{}", left);
    (_, right) = ordered();
    println!("{}", right);
    let __zr_tuple_0: i32 = 9;
    let (__zr_tmp_2, _) = counted();
    p = Some(__zr_tmp_2);
    println!("{} {}", (p).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), __zr_tuple_0);
    for i in 0..2 {
        let (k, failure) = parse("1");
        if (failure).is_some() {
            continue;
        }
        println!("{}", (k).unwrap() + i);
    }
    loop {
        let (k2, failure2) = parse("1");
        if (failure2).is_some() {
            break;
        }
        println!("{}", (k2).unwrap() + 3);
        break;
    }
}

fn parse(s: &str) -> (Option<i32>, Option<ZrError>) {
    if ((s).to_string() == ("").to_string()) {
        return (None, Some(ZrError::from(("vacío").to_string())));
    }
    return (Some(42), None);
}

fn pair() -> (i32, String) {
    return (3, String::from("descartado"));
}

fn ordered() -> (String, String) {
    let content: String = String::from("x");
    return (content.clone(), content);
}

fn counted() -> (i32, i32) {
    println!("una llamada");
    return (4, 5);
}
