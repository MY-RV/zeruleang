#![forbid(unsafe_code)]
// Generado por zer desde optional_names.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

pub(crate) trait ZrErrorTrait: 'static {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait>;
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait;
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait;
    fn errmsg(&self) -> ::std::string::String;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn ZrErrorTrait> {
    fn clone(&self) -> Self { self.__zr_clone_error() }
}
impl ZrErrorTrait for ::std::boxed::Box<dyn ZrErrorTrait> {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait> { ZrErrorTrait::__zr_clone_error(&**self) }
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait { &**self }
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait { &mut **self }
    fn errmsg(&self) -> ::std::string::String { ZrErrorTrait::errmsg(&**self) }
}
pub(crate) type _ZrError = ::std::boxed::Box<dyn ZrErrorTrait>;
#[derive(Clone)]
struct ZrBasicError(::std::string::String);
impl ZrErrorTrait for ZrBasicError {
    fn __zr_clone_error(&self) -> _ZrError { ::std::boxed::Box::new(self.clone()) }
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait { self }
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait { self }
    fn errmsg(&self) -> ::std::string::String { self.0.clone() }
}
impl ::std::convert::From<::std::string::String> for _ZrError {
    fn from(message: ::std::string::String) -> Self { ::std::boxed::Box::new(ZrBasicError(message)) }
}
impl ::std::fmt::Display for dyn ZrErrorTrait {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { f.write_str(&self.errmsg()) }
}
impl ::std::fmt::Debug for dyn ZrErrorTrait {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { ::std::fmt::Display::fmt(self, f) }
}

mod zr_rt {
    pub(super) fn caught_error(payload: ::std::boxed::Box<dyn ::std::any::Any + Send>) -> super::_ZrError {
        super::_ZrError::from(message(payload.as_ref()))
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

#[derive(Clone)]
struct String {
    value: ::std::string::String,
}

#[derive(Clone, Copy)]
struct Option {
    value: i32,
}

#[derive(Clone, Copy)]
struct ZrError {
    value: i32,
}

#[derive(Clone, Copy)]
struct Point {
    x: i32,
}

impl Point {
    fn edit(&mut self) {
        self.x += 1;
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let e: ::std::option::Option<_ZrError> = ::std::option::Option::Some(_ZrError::from(("ok").to_string()));
    println!("{}", (e).as_ref().map(|v| v.to_string()).unwrap_or_else(|| ::std::string::String::from("nil")));
    let mut p: ::std::option::Option<Point> = ::std::option::Option::Some(Point { x: 1 });
    if (p).is_some() {
        (p).as_mut().unwrap().x = 2;
        (p).as_mut().unwrap().edit();
        println!("{}", (p).as_ref().unwrap().x);
    }
    let mut numbers: ::std::option::Option<Vec<i32>> = ::std::option::Option::Some(vec![1]);
    if (numbers).is_some() {
        {
            let __zr_tmp_0 = 3;
            let __zr_tmp_1 = (0) as usize;
            let _ = &(((numbers).as_mut().unwrap())[__zr_tmp_1]);
            ((numbers).as_mut().unwrap())[__zr_tmp_1] = __zr_tmp_0;
        }
        println!("{}", ((numbers).as_ref().unwrap())[(0) as usize]);
    }
}
