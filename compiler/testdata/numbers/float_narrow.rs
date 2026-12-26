#![forbid(unsafe_code)]
// Generado por zer desde float_narrow.zr. No editar.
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
    let (evenLow, lowErr) = (match { let __zr_decimal_0: f64 = 16777217.0; let __zr_rounded_1 = __zr_decimal_0 as f32; if __zr_decimal_0.is_finite() && __zr_rounded_1.is_infinite() { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) } else { ::std::result::Result::Ok(__zr_rounded_1) } } { ::std::result::Result::Ok(__zr_value_2) => (Some(__zr_value_2), None), ::std::result::Result::Err(__zr_error_3) => (None, Some(__zr_error_3)) });
    let (evenHigh, highErr) = (match { let __zr_decimal_4: f64 = 16777219.0; let __zr_rounded_5 = __zr_decimal_4 as f32; if __zr_decimal_4.is_finite() && __zr_rounded_5.is_infinite() { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) } else { ::std::result::Result::Ok(__zr_rounded_5) } } { ::std::result::Result::Ok(__zr_value_6) => (Some(__zr_value_6), None), ::std::result::Result::Err(__zr_error_7) => (None, Some(__zr_error_7)) });
    if !(lowErr).is_some() && !(highErr).is_some() {
        println!("{} {}", (evenLow).unwrap() == 16777216.0f32, (evenHigh).unwrap() == 16777220.0f32);
    }
    let (tiny, tinyErr) = (match { let __zr_decimal_8: f64 = 1.401298464324817e-45; let __zr_rounded_9 = __zr_decimal_8 as f32; if __zr_decimal_8.is_finite() && __zr_rounded_9.is_infinite() { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) } else { ::std::result::Result::Ok(__zr_rounded_9) } } { ::std::result::Result::Ok(__zr_value_10) => (Some(__zr_value_10), None), ::std::result::Result::Err(__zr_error_11) => (None, Some(__zr_error_11)) });
    let (zero, zeroErr) = (match { let __zr_decimal_12: f64 = 1e-50; let __zr_rounded_13 = __zr_decimal_12 as f32; if __zr_decimal_12.is_finite() && __zr_rounded_13.is_infinite() { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) } else { ::std::result::Result::Ok(__zr_rounded_13) } } { ::std::result::Result::Ok(__zr_value_14) => (Some(__zr_value_14), None), ::std::result::Result::Err(__zr_error_15) => (None, Some(__zr_error_15)) });
    if !(tinyErr).is_some() && !(zeroErr).is_some() {
        println!("{} {}", (tiny).unwrap() > 0.0f32, (zero).unwrap() == 0.0f32);
    }
    let (largest, largestErr) = (match { let __zr_decimal_16: f64 = 3.4028234663852886e38; let __zr_rounded_17 = __zr_decimal_16 as f32; if __zr_decimal_16.is_finite() && __zr_rounded_17.is_infinite() { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) } else { ::std::result::Result::Ok(__zr_rounded_17) } } { ::std::result::Result::Ok(__zr_value_18) => (Some(__zr_value_18), None), ::std::result::Result::Err(__zr_error_19) => (None, Some(__zr_error_19)) });
    if !(largestErr).is_some() {
        println!("{}", (largest).unwrap() == 3.4028234663852886e38f32);
    }
    let (belowOverflow, belowOverflowErr) = (match { let __zr_decimal_20: f64 = 3.4028235e38; let __zr_rounded_21 = __zr_decimal_20 as f32; if __zr_decimal_20.is_finite() && __zr_rounded_21.is_infinite() { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) } else { ::std::result::Result::Ok(__zr_rounded_21) } } { ::std::result::Result::Ok(__zr_value_22) => (Some(__zr_value_22), None), ::std::result::Result::Err(__zr_error_23) => (None, Some(__zr_error_23)) });
    if !(belowOverflowErr).is_some() {
        println!("{}", (belowOverflow).unwrap() == 3.4028234663852886e38f32);
    }
    let (_, overflow) = (match { let __zr_decimal_24: f64 = 3.5e38; let __zr_rounded_25 = __zr_decimal_24 as f32; if __zr_decimal_24.is_finite() && __zr_rounded_25.is_infinite() { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) } else { ::std::result::Result::Ok(__zr_rounded_25) } } { ::std::result::Result::Ok(__zr_value_26) => (Some(__zr_value_26), None), ::std::result::Result::Err(__zr_error_27) => (None, Some(__zr_error_27)) });
    let (_, negativeOverflow) = (match { let __zr_decimal_28: f64 = -3.5e38; let __zr_rounded_29 = __zr_decimal_28 as f32; if __zr_decimal_28.is_finite() && __zr_rounded_29.is_infinite() { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) } else { ::std::result::Result::Ok(__zr_rounded_29) } } { ::std::result::Result::Ok(__zr_value_30) => (Some(__zr_value_30), None), ::std::result::Result::Err(__zr_error_31) => (None, Some(__zr_error_31)) });
    println!("{} / {}", (overflow).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (negativeOverflow).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let divisor: f64 = 0.0;
    let (positive, positiveErr) = (match { let __zr_decimal_32: f64 = 1.0 / divisor; let __zr_rounded_33 = __zr_decimal_32 as f32; if __zr_decimal_32.is_finite() && __zr_rounded_33.is_infinite() { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) } else { ::std::result::Result::Ok(__zr_rounded_33) } } { ::std::result::Result::Ok(__zr_value_34) => (Some(__zr_value_34), None), ::std::result::Result::Err(__zr_error_35) => (None, Some(__zr_error_35)) });
    let (negative, negativeErr) = (match { let __zr_decimal_36: f64 = -1.0 / divisor; let __zr_rounded_37 = __zr_decimal_36 as f32; if __zr_decimal_36.is_finite() && __zr_rounded_37.is_infinite() { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) } else { ::std::result::Result::Ok(__zr_rounded_37) } } { ::std::result::Result::Ok(__zr_value_38) => (Some(__zr_value_38), None), ::std::result::Result::Err(__zr_error_39) => (None, Some(__zr_error_39)) });
    let (nan, nanErr) = (match { let __zr_decimal_40: f64 = divisor / divisor; let __zr_rounded_41 = __zr_decimal_40 as f32; if __zr_decimal_40.is_finite() && __zr_rounded_41.is_infinite() { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) } else { ::std::result::Result::Ok(__zr_rounded_41) } } { ::std::result::Result::Ok(__zr_value_42) => (Some(__zr_value_42), None), ::std::result::Result::Err(__zr_error_43) => (None, Some(__zr_error_43)) });
    if !(positiveErr).is_some() && !(negativeErr).is_some() && !(nanErr).is_some() {
        println!("{} {} {}", (positive).unwrap(), (negative).unwrap(), (nan).unwrap() != (nan).unwrap());
    }
}
