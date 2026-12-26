#![forbid(unsafe_code)]
// Generado por zer desde float_as_int.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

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
    ::std::thread_local! {
        static CURRENT_ORIGIN: ::std::cell::Cell<Option<u64>> = const { ::std::cell::Cell::new(None) };
        static PANIC_ORIGIN: ::std::cell::Cell<Option<u64>> = const { ::std::cell::Cell::new(None) };
    }
    static NEXT_ORIGIN: ::std::sync::atomic::AtomicU64 = ::std::sync::atomic::AtomicU64::new(1);
    pub(super) fn origin() -> u64 { NEXT_ORIGIN.fetch_add(1, ::std::sync::atomic::Ordering::Relaxed) }
    ::std::thread_local! { static ARROW_ORIGIN: ::std::cell::Cell<Option<u64>> = const { ::std::cell::Cell::new(None) }; }
    pub(super) fn arrow_origin() -> Option<u64> { ARROW_ORIGIN.with(|c| c.take()) }
    pub(super) fn checked_arrow<T>(origin: u64, call: impl FnOnce() -> T) -> T {
        struct Restore(Option<u64>); impl Drop for Restore { fn drop(&mut self) { ARROW_ORIGIN.with(|c| c.set(self.0)); } }
        let _restore = Restore(ARROW_ORIGIN.with(|c| c.replace(Some(origin)))); call()
    }
    pub(super) struct Origin(Option<u64>);
    impl Origin {
        pub(super) fn enter(origin: Option<u64>) -> Self { Self(CURRENT_ORIGIN.with(|c| c.replace(origin))) }
    }
    impl Drop for Origin {
        fn drop(&mut self) { CURRENT_ORIGIN.with(|c| c.set(self.0)); }
    }
    pub(super) fn is_arithmetic_origin(payload: &(dyn ::std::any::Any + Send), origin: u64) -> bool {
        let native = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied());
        PANIC_ORIGIN.with(|p| p.get()) == Some(origin) && native.is_some_and(|message| {
            message.starts_with("attempt to ") && (message.ends_with("with overflow") || message.ends_with("by zero") || message.ends_with("divisor of zero"))
        })
    }
    pub(super) fn caught_error(payload: ::std::boxed::Box<dyn ::std::any::Any + Send>) -> super::ZrError {
        super::ZrError::from(message(payload.as_ref()))
    }
    pub(super) fn run(main: fn()) {
        ::std::panic::set_hook(::std::boxed::Box::new(|_| PANIC_ORIGIN.with(|p| p.set(CURRENT_ORIGIN.with(|c| c.get())))));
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
    let __zr_call_origin_0 = crate::zr_rt::arrow_origin();
    let __zr_origin_1 = crate::zr_rt::Origin::enter(__zr_call_origin_0);
    let (positive, positiveErr) = (match { let __zr_truncated_2 = ::std::primitive::f64::trunc(1.9); if __zr_truncated_2.is_nan() || __zr_truncated_2 < (::std::primitive::i32::MIN as f64) || __zr_truncated_2 >= ((::std::primitive::i32::MAX / 2 + 1) as f64) * 2.0 { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) } else { ::std::result::Result::Ok(__zr_truncated_2 as i32) } } { ::std::result::Result::Ok(__zr_value_3) => (Some(__zr_value_3), None), ::std::result::Result::Err(__zr_error_4) => (None, Some(__zr_error_4)) });
    if !(positiveErr).is_some() {
        println!("{}", (positive).unwrap());
    }
    let (negative, negativeErr) = (match { let __zr_truncated_5 = ::std::primitive::f64::trunc(-1.9); if __zr_truncated_5.is_nan() || __zr_truncated_5 < (::std::primitive::i32::MIN as f64) || __zr_truncated_5 >= ((::std::primitive::i32::MAX / 2 + 1) as f64) * 2.0 { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) } else { ::std::result::Result::Ok(__zr_truncated_5 as i32) } } { ::std::result::Result::Ok(__zr_value_6) => (Some(__zr_value_6), None), ::std::result::Result::Err(__zr_error_7) => (None, Some(__zr_error_7)) });
    if !(negativeErr).is_some() {
        println!("{}", (negative).unwrap());
    }
    let (rounded, roundedErr) = (match { let __zr_truncated_8 = ::std::primitive::f64::trunc(::std::primitive::f64::round(2.6)); if __zr_truncated_8.is_nan() || __zr_truncated_8 < (::std::primitive::i32::MIN as f64) || __zr_truncated_8 >= ((::std::primitive::i32::MAX / 2 + 1) as f64) * 2.0 { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) } else { ::std::result::Result::Ok(__zr_truncated_8 as i32) } } { ::std::result::Result::Ok(__zr_value_9) => (Some(__zr_value_9), None), ::std::result::Result::Err(__zr_error_10) => (None, Some(__zr_error_10)) });
    if !(roundedErr).is_some() {
        println!("{}", (rounded).unwrap());
    }
    let (_, rangeErr) = (match { let __zr_truncated_11 = ::std::primitive::f64::trunc(300.5); if __zr_truncated_11.is_nan() || __zr_truncated_11 < (::std::primitive::i8::MIN as f64) || __zr_truncated_11 >= ((::std::primitive::i8::MAX / 2 + 1) as f64) * 2.0 { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) } else { ::std::result::Result::Ok(__zr_truncated_11 as i8) } } { ::std::result::Result::Ok(__zr_value_12) => (Some(__zr_value_12), None), ::std::result::Result::Err(__zr_error_13) => (None, Some(__zr_error_13)) });
    println!("{}", (rangeErr).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (low, lowErr) = (match { let __zr_truncated_14 = ::std::primitive::f64::trunc(-128.9); if __zr_truncated_14.is_nan() || __zr_truncated_14 < (::std::primitive::i8::MIN as f64) || __zr_truncated_14 >= ((::std::primitive::i8::MAX / 2 + 1) as f64) * 2.0 { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) } else { ::std::result::Result::Ok(__zr_truncated_14 as i8) } } { ::std::result::Result::Ok(__zr_value_15) => (Some(__zr_value_15), None), ::std::result::Result::Err(__zr_error_16) => (None, Some(__zr_error_16)) });
    let (high, highErr) = (match { let __zr_truncated_17 = ::std::primitive::f64::trunc(127.9); if __zr_truncated_17.is_nan() || __zr_truncated_17 < (::std::primitive::i8::MIN as f64) || __zr_truncated_17 >= ((::std::primitive::i8::MAX / 2 + 1) as f64) * 2.0 { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) } else { ::std::result::Result::Ok(__zr_truncated_17 as i8) } } { ::std::result::Result::Ok(__zr_value_18) => (Some(__zr_value_18), None), ::std::result::Result::Err(__zr_error_19) => (None, Some(__zr_error_19)) });
    let (unsignedZero, unsignedErr) = (match { let __zr_truncated_20 = ::std::primitive::f32::trunc(-0.9f32) as f64; if __zr_truncated_20.is_nan() || __zr_truncated_20 < (::std::primitive::u8::MIN as f64) || __zr_truncated_20 >= ((::std::primitive::u8::MAX / 2 + 1) as f64) * 2.0 { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) } else { ::std::result::Result::Ok(__zr_truncated_20 as u8) } } { ::std::result::Result::Ok(__zr_value_21) => (Some(__zr_value_21), None), ::std::result::Result::Err(__zr_error_22) => (None, Some(__zr_error_22)) });
    if !(lowErr).is_some() && !(highErr).is_some() && !(unsignedErr).is_some() {
        println!("{} {} {}", (low).unwrap(), (high).unwrap(), (unsignedZero).unwrap());
    }
    let (_, signedUpperErr) = (match { let __zr_truncated_23 = ::std::primitive::f32::trunc(2147483648.0f32) as f64; if __zr_truncated_23.is_nan() || __zr_truncated_23 < (::std::primitive::i32::MIN as f64) || __zr_truncated_23 >= ((::std::primitive::i32::MAX / 2 + 1) as f64) * 2.0 { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) } else { ::std::result::Result::Ok(__zr_truncated_23 as i32) } } { ::std::result::Result::Ok(__zr_value_24) => (Some(__zr_value_24), None), ::std::result::Result::Err(__zr_error_25) => (None, Some(__zr_error_25)) });
    let (_, unsignedUpperErr) = (match { let __zr_truncated_26 = ::std::primitive::f64::trunc(340282366920938463463374607431768211456.0); if __zr_truncated_26.is_nan() || __zr_truncated_26 < (::std::primitive::u128::MIN as f64) || __zr_truncated_26 >= ((::std::primitive::u128::MAX / 2 + 1) as f64) * 2.0 { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) } else { ::std::result::Result::Ok(__zr_truncated_26 as u128) } } { ::std::result::Result::Ok(__zr_value_27) => (Some(__zr_value_27), None), ::std::result::Result::Err(__zr_error_28) => (None, Some(__zr_error_28)) });
    println!("{} / {}", (signedUpperErr).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (unsignedUpperErr).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let zero: f64 = 0.0;
    let (_, nanErr) = (match { let __zr_truncated_29 = ::std::primitive::f64::trunc(zero / zero); if __zr_truncated_29.is_nan() || __zr_truncated_29 < (::std::primitive::i128::MIN as f64) || __zr_truncated_29 >= ((::std::primitive::i128::MAX / 2 + 1) as f64) * 2.0 { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) } else { ::std::result::Result::Ok(__zr_truncated_29 as i128) } } { ::std::result::Result::Ok(__zr_value_30) => (Some(__zr_value_30), None), ::std::result::Result::Err(__zr_error_31) => (None, Some(__zr_error_31)) });
    let (_, infiniteErr) = (match { let __zr_truncated_32 = ::std::primitive::f64::trunc(1.0 / zero); if __zr_truncated_32.is_nan() || __zr_truncated_32 < (::std::primitive::usize::MIN as f64) || __zr_truncated_32 >= ((::std::primitive::usize::MAX / 2 + 1) as f64) * 2.0 { ::std::result::Result::Err(ZrError::from(String::from("número fuera de rango"))) } else { ::std::result::Result::Ok(__zr_truncated_32 as usize) } } { ::std::result::Result::Ok(__zr_value_33) => (Some(__zr_value_33), None), ::std::result::Result::Err(__zr_error_34) => (None, Some(__zr_error_34)) });
    println!("{} / {}", (nanErr).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (infiniteErr).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{} {} {} {}", ::std::primitive::f32::round(-2.5f32), ::std::primitive::f64::round(2.5), ::std::primitive::f32::trunc(-2.6f32), ::std::primitive::f64::trunc(2.6));
    println!("{} {} {}", ::std::primitive::i8::abs(-7i8), (7u64), ::std::primitive::f64::abs(-2.5));
    let minSigned: i8 = -128i8;
    let (_, absErr) = (match {
        let __zr_origin_35 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_37 = crate::zr_rt::Origin::enter(Some(__zr_origin_35));
            '__zr_blk_38: {
                break '__zr_blk_38 i8::checked_abs(minSigned).expect("attempt to calculate with overflow");
            }
        })) {
            Ok(__zr_tmp_39) => {
                ::std::result::Result::Ok(__zr_tmp_39)
            },
            Err(__zr_tmp_40) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_40.as_ref(), __zr_origin_35) { ::std::panic::resume_unwind(__zr_tmp_40); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_40))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_41) => (Some(__zr_value_41), None), ::std::result::Result::Err(__zr_error_42) => (None, Some(__zr_error_42)) });
    println!("{}", (absErr).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{} {} {} {} {} {}", <::std::primitive::i32 as ::std::cmp::Ord>::min(4, -3), <::std::primitive::i32 as ::std::cmp::Ord>::max(4, -3), <::std::primitive::u8 as ::std::cmp::Ord>::min(4u8, 3u8), <::std::primitive::u8 as ::std::cmp::Ord>::max(4u8, 3u8), ::std::primitive::f64::min(4.5, 3.5), ::std::primitive::f64::max(4.5, 3.5));
    let (nearest, nearestErr) = (match ::std::result::Result::<f32, ZrError>::Ok((16777216 + 1) as f32) { ::std::result::Result::Ok(__zr_value_43) => (Some(__zr_value_43), None), ::std::result::Result::Err(__zr_error_44) => (None, Some(__zr_error_44)) });
    if !(nearestErr).is_some() {
        println!("{}", (nearest).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((nearestErr).as_ref().unwrap())));
    }
    let (one, oneErr) = (match ::std::result::Result::<f64, ZrError>::Ok((1i64) as f64) { ::std::result::Result::Ok(__zr_value_45) => (Some(__zr_value_45), None), ::std::result::Result::Err(__zr_error_46) => (None, Some(__zr_error_46)) });
    if !(oneErr).is_some() {
        println!("{}", (one).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((oneErr).as_ref().unwrap())));
    }
    let (nearest64, nearest64Err) = (match ::std::result::Result::<f64, ZrError>::Ok((9007199254740993i64) as f64) { ::std::result::Result::Ok(__zr_value_47) => (Some(__zr_value_47), None), ::std::result::Result::Err(__zr_error_48) => (None, Some(__zr_error_48)) });
    if !(nearest64Err).is_some() {
        println!("{}", (nearest64).unwrap());
    } else {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((nearest64Err).as_ref().unwrap())));
    }
    let (wideUnsigned, wideUnsignedErr) = (match ::std::result::Result::<f64, ZrError>::Ok((9007199254740993u64) as f64) { ::std::result::Result::Ok(__zr_value_49) => (Some(__zr_value_49), None), ::std::result::Result::Err(__zr_error_50) => (None, Some(__zr_error_50)) });
    let (wideSigned, wideSignedErr) = (match ::std::result::Result::<f64, ZrError>::Ok((-9007199254740993i128) as f64) { ::std::result::Result::Ok(__zr_value_51) => (Some(__zr_value_51), None), ::std::result::Result::Err(__zr_error_52) => (None, Some(__zr_error_52)) });
    let (wideTo32, wideTo32Err) = (match ::std::result::Result::<f32, ZrError>::Ok((16777217u128) as f32) { ::std::result::Result::Ok(__zr_value_53) => (Some(__zr_value_53), None), ::std::result::Result::Err(__zr_error_54) => (None, Some(__zr_error_54)) });
    if !(wideUnsignedErr).is_some() && !(wideSignedErr).is_some() && !(wideTo32Err).is_some() {
        println!("{} {} {}", (wideUnsigned).unwrap(), (wideSigned).unwrap(), (wideTo32).unwrap());
    }
}

mod zr_math {
}
