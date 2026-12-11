#![forbid(unsafe_code)]
// Generado por zer desde v0_s02_as_narrow_sign.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

#[derive(Clone, Debug)]
struct ZrError { msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

mod zr_rt {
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
    return (match (match <i32 as ::std::convert::TryFrom<i64>>::try_from(n) { ::std::result::Result::Ok(__zr_tmp_0) => ::std::result::Result::Ok(__zr_tmp_0), ::std::result::Result::Err(__zr_tmp_1) => ::std::result::Result::Err(ZrError { msg: __zr_tmp_1.to_string() }) }) { ::std::result::Result::Ok(__zr_value_2) => (Some(__zr_value_2), None), ::std::result::Result::Err(__zr_error_3) => (None, Some(__zr_error_3)) });
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let (good, goodErr) = convert(42i64);
    if !(goodErr).is_some() {
        println!("{}", (good).unwrap());
    } else {
        println!("{}", (goodErr).as_ref().unwrap());
    }
    let (large, largeErr) = (match (match <u8 as ::std::convert::TryFrom<i32>>::try_from(300) { ::std::result::Result::Ok(__zr_tmp_4) => ::std::result::Result::Ok(__zr_tmp_4), ::std::result::Result::Err(__zr_tmp_5) => ::std::result::Result::Err(ZrError { msg: __zr_tmp_5.to_string() }) }) { ::std::result::Result::Ok(__zr_value_6) => (Some(__zr_value_6), None), ::std::result::Result::Err(__zr_error_7) => (None, Some(__zr_error_7)) });
    if (largeErr).is_some() {
        println!("{}", (largeErr).as_ref().unwrap());
    } else {
        println!("{}", (large).unwrap());
    }
    let (negative, negativeErr) = (match (match <usize as ::std::convert::TryFrom<i32>>::try_from(-1) { ::std::result::Result::Ok(__zr_tmp_8) => ::std::result::Result::Ok(__zr_tmp_8), ::std::result::Result::Err(__zr_tmp_9) => ::std::result::Result::Err(ZrError { msg: __zr_tmp_9.to_string() }) }) { ::std::result::Result::Ok(__zr_value_10) => (Some(__zr_value_10), None), ::std::result::Result::Err(__zr_error_11) => (None, Some(__zr_error_11)) });
    if (negativeErr).is_some() {
        println!("{}", (negativeErr).as_ref().unwrap());
    } else {
        println!("{}", (negative).unwrap());
    }
    let (signed, signedErr) = (match (match <i8 as ::std::convert::TryFrom<u8>>::try_from(127u8) { ::std::result::Result::Ok(__zr_tmp_12) => ::std::result::Result::Ok(__zr_tmp_12), ::std::result::Result::Err(__zr_tmp_13) => ::std::result::Result::Err(ZrError { msg: __zr_tmp_13.to_string() }) }) { ::std::result::Result::Ok(__zr_value_14) => (Some(__zr_value_14), None), ::std::result::Result::Err(__zr_error_15) => (None, Some(__zr_error_15)) });
    if !(signedErr).is_some() {
        println!("{}", (signed).unwrap());
    } else {
        println!("{}", (signedErr).as_ref().unwrap());
    }
    let (signFail, signErr) = (match (match <i8 as ::std::convert::TryFrom<u8>>::try_from(128u8) { ::std::result::Result::Ok(__zr_tmp_16) => ::std::result::Result::Ok(__zr_tmp_16), ::std::result::Result::Err(__zr_tmp_17) => ::std::result::Result::Err(ZrError { msg: __zr_tmp_17.to_string() }) }) { ::std::result::Result::Ok(__zr_value_18) => (Some(__zr_value_18), None), ::std::result::Result::Err(__zr_error_19) => (None, Some(__zr_error_19)) });
    if (signErr).is_some() {
        println!("{}", (signErr).as_ref().unwrap());
    } else {
        println!("{}", (signFail).unwrap());
    }
    let (wide, wideErr) = (match (match <i64 as ::std::convert::TryFrom<u64>>::try_from(18446744073709551615u64) { ::std::result::Result::Ok(__zr_tmp_20) => ::std::result::Result::Ok(__zr_tmp_20), ::std::result::Result::Err(__zr_tmp_21) => ::std::result::Result::Err(ZrError { msg: __zr_tmp_21.to_string() }) }) { ::std::result::Result::Ok(__zr_value_22) => (Some(__zr_value_22), None), ::std::result::Result::Err(__zr_error_23) => (None, Some(__zr_error_23)) });
    if (wideErr).is_some() {
        println!("{}", (wideErr).as_ref().unwrap());
    } else {
        println!("{}", (wide).unwrap());
    }
    let (value, valueErr) = (match (match <u8 as ::std::convert::TryFrom<i32>>::try_from(255) { ::std::result::Result::Ok(__zr_tmp_24) => ::std::result::Result::Ok(__zr_tmp_24), ::std::result::Result::Err(__zr_tmp_25) => ::std::result::Result::Err(ZrError { msg: __zr_tmp_25.to_string() }) }) { ::std::result::Result::Ok(__zr_value_26) => (Some(__zr_value_26), None), ::std::result::Result::Err(__zr_error_27) => (None, Some(__zr_error_27)) });
    if (value).is_some() {
        println!("{}", (value).unwrap());
    } else {
        println!("{}", (valueErr).as_ref().unwrap());
    }
    let (zero, zeroErr) = (match (match <u128 as ::std::convert::TryFrom<i128>>::try_from(0i128) { ::std::result::Result::Ok(__zr_tmp_28) => ::std::result::Result::Ok(__zr_tmp_28), ::std::result::Result::Err(__zr_tmp_29) => ::std::result::Result::Err(ZrError { msg: __zr_tmp_29.to_string() }) }) { ::std::result::Result::Ok(__zr_value_30) => (Some(__zr_value_30), None), ::std::result::Result::Err(__zr_error_31) => (None, Some(__zr_error_31)) });
    if !(zeroErr).is_some() {
        println!("{}", (zero).unwrap());
    } else {
        println!("{}", (zeroErr).as_ref().unwrap());
    }
}
