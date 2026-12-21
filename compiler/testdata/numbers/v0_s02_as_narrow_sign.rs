#![forbid(unsafe_code)]
// Generado por zer desde v0_s02_as_narrow_sign.zr. No editar.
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

fn convert(n: i64) -> (Option<i32>, Option<ZrError>) {
    return (match (match <i32 as ::std::convert::TryFrom<i64>>::try_from(n) { ::std::result::Result::Ok(__zr_tmp_0) => ::std::result::Result::Ok(__zr_tmp_0), ::std::result::Result::Err(__zr_tmp_1) => ::std::result::Result::Err(ZrError::from(__zr_tmp_1.to_string())) }) { ::std::result::Result::Ok(__zr_value_2) => (Some(__zr_value_2), None), ::std::result::Result::Err(__zr_error_3) => (None, Some(__zr_error_3)) });
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let (good, goodErr) = convert(42i64);
    if !(goodErr).is_some() {
        println!("{}", (good).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((goodErr).as_ref().unwrap())));
    }
    let (large, largeErr) = (match (match <u8 as ::std::convert::TryFrom<i32>>::try_from(300) { ::std::result::Result::Ok(__zr_tmp_4) => ::std::result::Result::Ok(__zr_tmp_4), ::std::result::Result::Err(__zr_tmp_5) => ::std::result::Result::Err(ZrError::from(__zr_tmp_5.to_string())) }) { ::std::result::Result::Ok(__zr_value_6) => (Some(__zr_value_6), None), ::std::result::Result::Err(__zr_error_7) => (None, Some(__zr_error_7)) });
    if (largeErr).is_some() {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((largeErr).as_ref().unwrap())));
    } else {
        println!("{}", (large).unwrap());
    }
    let (negative, negativeErr) = (match (match <usize as ::std::convert::TryFrom<i32>>::try_from(-1) { ::std::result::Result::Ok(__zr_tmp_8) => ::std::result::Result::Ok(__zr_tmp_8), ::std::result::Result::Err(__zr_tmp_9) => ::std::result::Result::Err(ZrError::from(__zr_tmp_9.to_string())) }) { ::std::result::Result::Ok(__zr_value_10) => (Some(__zr_value_10), None), ::std::result::Result::Err(__zr_error_11) => (None, Some(__zr_error_11)) });
    if (negativeErr).is_some() {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((negativeErr).as_ref().unwrap())));
    } else {
        println!("{}", (negative).unwrap());
    }
    let (signed, signedErr) = (match (match <i8 as ::std::convert::TryFrom<u8>>::try_from(127u8) { ::std::result::Result::Ok(__zr_tmp_12) => ::std::result::Result::Ok(__zr_tmp_12), ::std::result::Result::Err(__zr_tmp_13) => ::std::result::Result::Err(ZrError::from(__zr_tmp_13.to_string())) }) { ::std::result::Result::Ok(__zr_value_14) => (Some(__zr_value_14), None), ::std::result::Result::Err(__zr_error_15) => (None, Some(__zr_error_15)) });
    if !(signedErr).is_some() {
        println!("{}", (signed).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((signedErr).as_ref().unwrap())));
    }
    let (signFail, signErr) = (match (match <i8 as ::std::convert::TryFrom<u8>>::try_from(128u8) { ::std::result::Result::Ok(__zr_tmp_16) => ::std::result::Result::Ok(__zr_tmp_16), ::std::result::Result::Err(__zr_tmp_17) => ::std::result::Result::Err(ZrError::from(__zr_tmp_17.to_string())) }) { ::std::result::Result::Ok(__zr_value_18) => (Some(__zr_value_18), None), ::std::result::Result::Err(__zr_error_19) => (None, Some(__zr_error_19)) });
    if (signErr).is_some() {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((signErr).as_ref().unwrap())));
    } else {
        println!("{}", (signFail).unwrap());
    }
    let (wide, wideErr) = (match (match <i64 as ::std::convert::TryFrom<u64>>::try_from(18446744073709551615u64) { ::std::result::Result::Ok(__zr_tmp_20) => ::std::result::Result::Ok(__zr_tmp_20), ::std::result::Result::Err(__zr_tmp_21) => ::std::result::Result::Err(ZrError::from(__zr_tmp_21.to_string())) }) { ::std::result::Result::Ok(__zr_value_22) => (Some(__zr_value_22), None), ::std::result::Result::Err(__zr_error_23) => (None, Some(__zr_error_23)) });
    if (wideErr).is_some() {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((wideErr).as_ref().unwrap())));
    } else {
        println!("{}", (wide).unwrap());
    }
    let (value, valueErr) = (match (match <u8 as ::std::convert::TryFrom<i32>>::try_from(255) { ::std::result::Result::Ok(__zr_tmp_24) => ::std::result::Result::Ok(__zr_tmp_24), ::std::result::Result::Err(__zr_tmp_25) => ::std::result::Result::Err(ZrError::from(__zr_tmp_25.to_string())) }) { ::std::result::Result::Ok(__zr_value_26) => (Some(__zr_value_26), None), ::std::result::Result::Err(__zr_error_27) => (None, Some(__zr_error_27)) });
    if (value).is_some() {
        println!("{}", (value).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((valueErr).as_ref().unwrap())));
    }
    let (zero, zeroErr) = (match (match <u128 as ::std::convert::TryFrom<i128>>::try_from(0i128) { ::std::result::Result::Ok(__zr_tmp_28) => ::std::result::Result::Ok(__zr_tmp_28), ::std::result::Result::Err(__zr_tmp_29) => ::std::result::Result::Err(ZrError::from(__zr_tmp_29.to_string())) }) { ::std::result::Result::Ok(__zr_value_30) => (Some(__zr_value_30), None), ::std::result::Result::Err(__zr_error_31) => (None, Some(__zr_error_31)) });
    if !(zeroErr).is_some() {
        println!("{}", (zero).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((zeroErr).as_ref().unwrap())));
    }
}
