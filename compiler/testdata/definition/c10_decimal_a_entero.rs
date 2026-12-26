#![forbid(unsafe_code)]
// Generado por zer desde c10_decimal_a_entero.zr. No editar.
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
    let x: f64 = 2.7;
    let (a, e) = (match { let __zr_truncated_0 = ::std::primitive::f64::trunc(x); if __zr_truncated_0.is_nan() || __zr_truncated_0 < (::std::primitive::i32::MIN as f64) || __zr_truncated_0 >= ((::std::primitive::i32::MAX / 2 + 1) as f64) * 2.0 { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) } else { ::std::result::Result::Ok(__zr_truncated_0 as i32) } } { ::std::result::Result::Ok(__zr_value_1) => (Some(__zr_value_1), None), ::std::result::Result::Err(__zr_error_2) => (None, Some(__zr_error_2)) });
    let (b, e2) = (match { let __zr_truncated_3 = ::std::primitive::f64::trunc(::std::primitive::f64::round(x)); if __zr_truncated_3.is_nan() || __zr_truncated_3 < (::std::primitive::i32::MIN as f64) || __zr_truncated_3 >= ((::std::primitive::i32::MAX / 2 + 1) as f64) * 2.0 { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) } else { ::std::result::Result::Ok(__zr_truncated_3 as i32) } } { ::std::result::Result::Ok(__zr_value_4) => (Some(__zr_value_4), None), ::std::result::Result::Err(__zr_error_5) => (None, Some(__zr_error_5)) });
    if !(e).is_some() && !(e2).is_some() {
        println!("{} {}", (a).unwrap(), (b).unwrap());
    }
}

mod zr_math {
}
