#![forbid(unsafe_code)]
// Generado por zer desde math_checked.zr. No editar.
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
    pub(super) struct MathLimitation(pub(super) &'static str);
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
        if payload.is::<MathLimitation>() { return PANIC_ORIGIN.with(|p| p.get()) == Some(origin); }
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
        if let Some(e) = payload.downcast_ref::<MathLimitation>() { return e.0.to_string(); }
        let message = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap_or("fallo de la máquina");
        if message.contains("overflow") { "overflow entero".to_string() }
        else if message.contains("divide by zero") || message.contains("divisor of zero") { "división entera por cero".to_string() }
        else if message.contains("index out of bounds") { "índice fuera de rango".to_string() }
        else if message.contains("Option::unwrap()") { "valor vacío: revisa si es nil".to_string() }
        else { message.to_string() }
    }
}

pub(crate) trait ZrTypeListInteger: Sized {
    fn __zr_list_pow(&self, n: u32) -> Self;
    fn __zr_list_clamp(&self, min: &Self, max: &Self) -> Self;
}
impl ZrTypeListInteger for i8 {
    fn __zr_list_pow(&self, n: u32) -> Self { i8::checked_pow(*self, n).expect("attempt to calculate with overflow") }
    fn __zr_list_clamp(&self, min: &Self, max: &Self) -> Self { ({ let __zr_clamp_2: ::std::primitive::i8 = *self; let __zr_min_3: ::std::primitive::i8 = *min; let __zr_max_4: ::std::primitive::i8 = *max; if __zr_min_3 > __zr_max_4 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_2 < __zr_min_3 { __zr_min_3 } else if __zr_clamp_2 > __zr_max_4 { __zr_max_4 } else { __zr_clamp_2 } }) }
}
impl ZrTypeListInteger for i16 {
    fn __zr_list_pow(&self, n: u32) -> Self { i16::checked_pow(*self, n).expect("attempt to calculate with overflow") }
    fn __zr_list_clamp(&self, min: &Self, max: &Self) -> Self { ({ let __zr_clamp_5: ::std::primitive::i16 = *self; let __zr_min_6: ::std::primitive::i16 = *min; let __zr_max_7: ::std::primitive::i16 = *max; if __zr_min_6 > __zr_max_7 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_5 < __zr_min_6 { __zr_min_6 } else if __zr_clamp_5 > __zr_max_7 { __zr_max_7 } else { __zr_clamp_5 } }) }
}
impl ZrTypeListInteger for i32 {
    fn __zr_list_pow(&self, n: u32) -> Self { i32::checked_pow(*self, n).expect("attempt to calculate with overflow") }
    fn __zr_list_clamp(&self, min: &Self, max: &Self) -> Self { ({ let __zr_clamp_8: ::std::primitive::i32 = *self; let __zr_min_9: ::std::primitive::i32 = *min; let __zr_max_10: ::std::primitive::i32 = *max; if __zr_min_9 > __zr_max_10 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_8 < __zr_min_9 { __zr_min_9 } else if __zr_clamp_8 > __zr_max_10 { __zr_max_10 } else { __zr_clamp_8 } }) }
}
impl ZrTypeListInteger for i64 {
    fn __zr_list_pow(&self, n: u32) -> Self { i64::checked_pow(*self, n).expect("attempt to calculate with overflow") }
    fn __zr_list_clamp(&self, min: &Self, max: &Self) -> Self { ({ let __zr_clamp_11: ::std::primitive::i64 = *self; let __zr_min_12: ::std::primitive::i64 = *min; let __zr_max_13: ::std::primitive::i64 = *max; if __zr_min_12 > __zr_max_13 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_11 < __zr_min_12 { __zr_min_12 } else if __zr_clamp_11 > __zr_max_13 { __zr_max_13 } else { __zr_clamp_11 } }) }
}
impl ZrTypeListInteger for isize {
    fn __zr_list_pow(&self, n: u32) -> Self { isize::checked_pow(*self, n).expect("attempt to calculate with overflow") }
    fn __zr_list_clamp(&self, min: &Self, max: &Self) -> Self { ({ let __zr_clamp_14: ::std::primitive::isize = *self; let __zr_min_15: ::std::primitive::isize = *min; let __zr_max_16: ::std::primitive::isize = *max; if __zr_min_15 > __zr_max_16 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_14 < __zr_min_15 { __zr_min_15 } else if __zr_clamp_14 > __zr_max_16 { __zr_max_16 } else { __zr_clamp_14 } }) }
}
impl ZrTypeListInteger for u8 {
    fn __zr_list_pow(&self, n: u32) -> Self { u8::checked_pow(*self, n).expect("attempt to calculate with overflow") }
    fn __zr_list_clamp(&self, min: &Self, max: &Self) -> Self { ({ let __zr_clamp_17: ::std::primitive::u8 = *self; let __zr_min_18: ::std::primitive::u8 = *min; let __zr_max_19: ::std::primitive::u8 = *max; if __zr_min_18 > __zr_max_19 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_17 < __zr_min_18 { __zr_min_18 } else if __zr_clamp_17 > __zr_max_19 { __zr_max_19 } else { __zr_clamp_17 } }) }
}
impl ZrTypeListInteger for u16 {
    fn __zr_list_pow(&self, n: u32) -> Self { u16::checked_pow(*self, n).expect("attempt to calculate with overflow") }
    fn __zr_list_clamp(&self, min: &Self, max: &Self) -> Self { ({ let __zr_clamp_20: ::std::primitive::u16 = *self; let __zr_min_21: ::std::primitive::u16 = *min; let __zr_max_22: ::std::primitive::u16 = *max; if __zr_min_21 > __zr_max_22 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_20 < __zr_min_21 { __zr_min_21 } else if __zr_clamp_20 > __zr_max_22 { __zr_max_22 } else { __zr_clamp_20 } }) }
}
impl ZrTypeListInteger for u32 {
    fn __zr_list_pow(&self, n: u32) -> Self { u32::checked_pow(*self, n).expect("attempt to calculate with overflow") }
    fn __zr_list_clamp(&self, min: &Self, max: &Self) -> Self { ({ let __zr_clamp_23: ::std::primitive::u32 = *self; let __zr_min_24: ::std::primitive::u32 = *min; let __zr_max_25: ::std::primitive::u32 = *max; if __zr_min_24 > __zr_max_25 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_23 < __zr_min_24 { __zr_min_24 } else if __zr_clamp_23 > __zr_max_25 { __zr_max_25 } else { __zr_clamp_23 } }) }
}
impl ZrTypeListInteger for u64 {
    fn __zr_list_pow(&self, n: u32) -> Self { u64::checked_pow(*self, n).expect("attempt to calculate with overflow") }
    fn __zr_list_clamp(&self, min: &Self, max: &Self) -> Self { ({ let __zr_clamp_26: ::std::primitive::u64 = *self; let __zr_min_27: ::std::primitive::u64 = *min; let __zr_max_28: ::std::primitive::u64 = *max; if __zr_min_27 > __zr_max_28 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_26 < __zr_min_27 { __zr_min_27 } else if __zr_clamp_26 > __zr_max_28 { __zr_max_28 } else { __zr_clamp_26 } }) }
}
impl ZrTypeListInteger for usize {
    fn __zr_list_pow(&self, n: u32) -> Self { usize::checked_pow(*self, n).expect("attempt to calculate with overflow") }
    fn __zr_list_clamp(&self, min: &Self, max: &Self) -> Self { ({ let __zr_clamp_29: ::std::primitive::usize = *self; let __zr_min_30: ::std::primitive::usize = *min; let __zr_max_31: ::std::primitive::usize = *max; if __zr_min_30 > __zr_max_31 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_29 < __zr_min_30 { __zr_min_30 } else if __zr_clamp_29 > __zr_max_31 { __zr_max_31 } else { __zr_clamp_29 } }) }
}

fn power<T: ::std::clone::Clone + 'static + crate::ZrTypeListInteger + ::std::cmp::Ord + ::std::cmp::PartialEq + ::std::fmt::Display>(n: &T, exponent: u32) -> T {
    let __zr_call_origin_32 = crate::zr_rt::arrow_origin();
    let __zr_origin_33 = crate::zr_rt::Origin::enter(__zr_call_origin_32);
    return n.__zr_list_pow(exponent);
}

fn __zr_checked_0<T: ::std::clone::Clone + 'static + crate::ZrTypeListInteger + ::std::cmp::Ord + ::std::cmp::PartialEq + ::std::fmt::Display>(n: &T, exponent: u32, __zr_origin_param_1: u64) -> T {
    let __zr_call_origin_34 = Some(__zr_origin_param_1);
    let __zr_origin_35 = crate::zr_rt::Origin::enter(__zr_call_origin_34);
    return n.__zr_list_pow(exponent);
}

fn within<T: ::std::clone::Clone + 'static + crate::ZrTypeListInteger + ::std::cmp::Ord + ::std::cmp::PartialEq + ::std::fmt::Display>(n: &T, low: &T, high: &T) -> ::std::result::Result<T, ZrError> {
    let __zr_call_origin_36 = crate::zr_rt::arrow_origin();
    let __zr_origin_37 = crate::zr_rt::Origin::enter(__zr_call_origin_36);
    return {
        let __zr_origin_38 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_40 = crate::zr_rt::Origin::enter(Some(__zr_origin_38));
            '__zr_blk_41: {
                break '__zr_blk_41 n.__zr_list_clamp(low, high);
            }
        })) {
            Ok(__zr_tmp_42) => {
                ::std::result::Result::Ok(__zr_tmp_42)
            },
            Err(__zr_tmp_43) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_43.as_ref(), __zr_origin_38) { ::std::panic::resume_unwind(__zr_tmp_43); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_43))
            },
        }
    };
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_call_origin_44 = crate::zr_rt::arrow_origin();
    let __zr_origin_45 = crate::zr_rt::Origin::enter(__zr_call_origin_44);
    let large: i8 = 100i8;
    let (_, overflow) = (match {
        let __zr_origin_46 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_48 = crate::zr_rt::Origin::enter(Some(__zr_origin_46));
            '__zr_blk_49: {
                break '__zr_blk_49 i8::checked_pow(large, 2u32).expect("attempt to calculate with overflow");
            }
        })) {
            Ok(__zr_tmp_50) => {
                ::std::result::Result::Ok(__zr_tmp_50)
            },
            Err(__zr_tmp_51) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_51.as_ref(), __zr_origin_46) { ::std::panic::resume_unwind(__zr_tmp_51); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_51))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_52) => (Some(__zr_value_52), None), ::std::result::Result::Err(__zr_error_53) => (None, Some(__zr_error_53)) });
    println!("{}", (overflow).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (_, genericOverflow) = (match {
        let __zr_origin_54 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_56 = crate::zr_rt::Origin::enter(Some(__zr_origin_54));
            '__zr_blk_57: {
                break '__zr_blk_57 __zr_checked_0::<u8>(&(20u8), 2u32, __zr_origin_54);
            }
        })) {
            Ok(__zr_tmp_58) => {
                ::std::result::Result::Ok(__zr_tmp_58)
            },
            Err(__zr_tmp_59) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_59.as_ref(), __zr_origin_54) { ::std::panic::resume_unwind(__zr_tmp_59); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_59))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_60) => (Some(__zr_value_60), None), ::std::result::Result::Err(__zr_error_61) => (None, Some(__zr_error_61)) });
    println!("{}", (genericOverflow).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let negative: i8 = -1i8;
    let (_, root) = (match {
        let __zr_origin_62 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_64 = crate::zr_rt::Origin::enter(Some(__zr_origin_62));
            '__zr_blk_65: {
                break '__zr_blk_65 ::std::primitive::i8::checked_isqrt(negative).unwrap_or_else(|| ::std::panic::panic_any(crate::zr_rt::MathLimitation("raíz cuadrada de un entero negativo")));
            }
        })) {
            Ok(__zr_tmp_66) => {
                ::std::result::Result::Ok(__zr_tmp_66)
            },
            Err(__zr_tmp_67) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_67.as_ref(), __zr_origin_62) { ::std::panic::resume_unwind(__zr_tmp_67); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_67))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_68) => (Some(__zr_value_68), None), ::std::result::Result::Err(__zr_error_69) => (None, Some(__zr_error_69)) });
    println!("{}", (root).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let low: i32 = 3;
    let high: i32 = 1;
    let (_, integerClamp) = (match {
        let __zr_origin_70 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_72 = crate::zr_rt::Origin::enter(Some(__zr_origin_70));
            '__zr_blk_73: {
                break '__zr_blk_73 ({ let __zr_clamp_74: ::std::primitive::i32 = 2; let __zr_min_75: ::std::primitive::i32 = low; let __zr_max_76: ::std::primitive::i32 = high; if __zr_min_75 > __zr_max_76 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_74 < __zr_min_75 { __zr_min_75 } else if __zr_clamp_74 > __zr_max_76 { __zr_max_76 } else { __zr_clamp_74 } });
            }
        })) {
            Ok(__zr_tmp_77) => {
                ::std::result::Result::Ok(__zr_tmp_77)
            },
            Err(__zr_tmp_78) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_78.as_ref(), __zr_origin_70) { ::std::panic::resume_unwind(__zr_tmp_78); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_78))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_79) => (Some(__zr_value_79), None), ::std::result::Result::Err(__zr_error_80) => (None, Some(__zr_error_80)) });
    println!("{}", (integerClamp).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (_, genericClamp) = (match within::<i32>(&(2), &(low), &(high)) { ::std::result::Result::Ok(__zr_value_81) => (Some(__zr_value_81), None), ::std::result::Result::Err(__zr_error_82) => (None, Some(__zr_error_82)) });
    println!("{}", (genericClamp).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let decimalLow: f32 = 3.0f32;
    let decimalHigh: f32 = 1.0f32;
    let (_, decimalClamp) = (match {
        let __zr_origin_83 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_85 = crate::zr_rt::Origin::enter(Some(__zr_origin_83));
            '__zr_blk_86: {
                break '__zr_blk_86 ({ let __zr_clamp_87: ::std::primitive::f32 = 2.0f32; let __zr_min_88: ::std::primitive::f32 = decimalLow; let __zr_max_89: ::std::primitive::f32 = decimalHigh; if __zr_min_88 > __zr_max_89 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_87 < __zr_min_88 { __zr_min_88 } else if __zr_clamp_87 > __zr_max_89 { __zr_max_89 } else { __zr_clamp_87 } });
            }
        })) {
            Ok(__zr_tmp_90) => {
                ::std::result::Result::Ok(__zr_tmp_90)
            },
            Err(__zr_tmp_91) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_91.as_ref(), __zr_origin_83) { ::std::panic::resume_unwind(__zr_tmp_91); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_91))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_92) => (Some(__zr_value_92), None), ::std::result::Result::Err(__zr_error_93) => (None, Some(__zr_error_93)) });
    println!("{}", (decimalClamp).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}

mod zr_math {
}
