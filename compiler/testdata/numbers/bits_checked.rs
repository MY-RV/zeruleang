#![forbid(unsafe_code)]
// Generado por zer desde bits_checked.zr. No editar.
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
            message.starts_with("corrimiento de ") ||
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

pub(crate) trait ZrTypeListInteger: ::std::marker::Copy + ::std::convert::TryInto<i128> + ::std::ops::Not<Output = Self> + ::std::ops::BitAnd<Self, Output = Self> + ::std::ops::BitAndAssign<Self> + ::std::ops::BitOr<Self, Output = Self> + ::std::ops::BitOrAssign<Self> + ::std::ops::BitXor<Self, Output = Self> + ::std::ops::BitXorAssign<Self> + ::std::ops::Shl<i128, Output = Self> + ::std::ops::ShlAssign<i128> + ::std::ops::Shr<i128, Output = Self> + ::std::ops::ShrAssign<i128> {}
impl ZrTypeListInteger for i8 {}
impl ZrTypeListInteger for i16 {}
impl ZrTypeListInteger for i32 {}
impl ZrTypeListInteger for i64 {}
impl ZrTypeListInteger for isize {}
impl ZrTypeListInteger for u8 {}
impl ZrTypeListInteger for u16 {}
impl ZrTypeListInteger for u32 {}
impl ZrTypeListInteger for u64 {}
impl ZrTypeListInteger for usize {}

fn desplaza<T: ::std::clone::Clone + 'static + crate::ZrTypeListInteger + ::std::cmp::Ord + ::std::cmp::PartialEq + ::std::fmt::Display, N: ::std::clone::Clone + 'static + crate::ZrTypeListInteger + ::std::cmp::Ord + ::std::cmp::PartialEq + ::std::fmt::Display>(x: &T, n: &N) -> T {
    let __zr_call_origin_2 = crate::zr_rt::arrow_origin();
    let __zr_origin_3 = crate::zr_rt::Origin::enter(__zr_call_origin_2);
    return (*x).clone() >> ::std::convert::TryInto::<i128>::try_into((*n).clone()).ok().unwrap();
}

fn __zr_checked_0<T: ::std::clone::Clone + 'static + crate::ZrTypeListInteger + ::std::cmp::Ord + ::std::cmp::PartialEq + ::std::fmt::Display, N: ::std::clone::Clone + 'static + crate::ZrTypeListInteger + ::std::cmp::Ord + ::std::cmp::PartialEq + ::std::fmt::Display>(x: &T, n: &N, __zr_origin_param_1: u64) -> T {
    let __zr_call_origin_4 = Some(__zr_origin_param_1);
    let __zr_origin_5 = crate::zr_rt::Origin::enter(__zr_call_origin_4);
    return (*x).clone() >> { let __zr_tmp_6 = ::std::convert::TryInto::<i128>::try_into((*n).clone()).ok().unwrap(); assert!((__zr_tmp_6 as u128) < (::std::mem::size_of::<T>() * 8) as u128, "corrimiento de {} bits en un {}", __zr_tmp_6, ::std::any::type_name::<T>()); __zr_tmp_6 };
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_call_origin_7 = crate::zr_rt::arrow_origin();
    let __zr_origin_8 = crate::zr_rt::Origin::enter(__zr_call_origin_7);
    let n: i32 = 32;
    let (_, limite) = (match {
        let __zr_origin_9 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_11 = crate::zr_rt::Origin::enter(Some(__zr_origin_9));
            '__zr_blk_12: {
                break '__zr_blk_12 3 << { let __zr_tmp_13 = n; assert!((__zr_tmp_13 as u128) < (::std::mem::size_of::<i32>() * 8) as u128, "corrimiento de {} bits en un {}", __zr_tmp_13, ::std::any::type_name::<i32>()); __zr_tmp_13 };
            }
        })) {
            Ok(__zr_tmp_14) => {
                ::std::result::Result::Ok(__zr_tmp_14)
            },
            Err(__zr_tmp_15) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_15.as_ref(), __zr_origin_9) { ::std::panic::resume_unwind(__zr_tmp_15); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_15))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_16) => (Some(__zr_value_16), None), ::std::result::Result::Err(__zr_error_17) => (None, Some(__zr_error_17)) });
    println!("{}", (limite).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let negativo: i64 = -1i64;
    let (_, signo) = (match {
        let __zr_origin_18 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_20 = crate::zr_rt::Origin::enter(Some(__zr_origin_18));
            '__zr_blk_21: {
                break '__zr_blk_21 __zr_checked_0::<i16, i64>(&(-12i16), &(negativo), __zr_origin_18);
            }
        })) {
            Ok(__zr_tmp_22) => {
                ::std::result::Result::Ok(__zr_tmp_22)
            },
            Err(__zr_tmp_23) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_23.as_ref(), __zr_origin_18) { ::std::panic::resume_unwind(__zr_tmp_23); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_23))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_24) => (Some(__zr_value_24), None), ::std::result::Result::Err(__zr_error_25) => (None, Some(__zr_error_25)) });
    println!("{}", (signo).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let grande: u128 = 4294967297u128;
    let mut xs: Vec<u8> = vec![5u8];
    let (_, exceso) = (match {
        let __zr_origin_26 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_28 = crate::zr_rt::Origin::enter(Some(__zr_origin_26));
            '__zr_blk_29: {
                {
                    let __zr_tmp_31 = (0) as usize;
                    let _ = &((xs)[__zr_tmp_31]);
                    let __zr_tmp_30 = { let __zr_tmp_32 = grande; assert!((__zr_tmp_32 as u128) < (::std::mem::size_of::<u8>() * 8) as u128, "corrimiento de {} bits en un {}", __zr_tmp_32, ::std::any::type_name::<u8>()); __zr_tmp_32 };
                    (xs)[__zr_tmp_31] <<= __zr_tmp_30;
                }
                break '__zr_blk_29 (xs)[(0) as usize];
            }
        })) {
            Ok(__zr_tmp_33) => {
                ::std::result::Result::Ok(__zr_tmp_33)
            },
            Err(__zr_tmp_34) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_34.as_ref(), __zr_origin_26) { ::std::panic::resume_unwind(__zr_tmp_34); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_34))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_35) => (Some(__zr_value_35), None), ::std::result::Result::Err(__zr_error_36) => (None, Some(__zr_error_36)) });
    println!("{}", (exceso).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (xs)[(0) as usize]);
    let valido: u16 = 7u16;
    let (valor, err) = (match {
        let __zr_origin_37 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_39 = crate::zr_rt::Origin::enter(Some(__zr_origin_37));
            '__zr_blk_40: {
                break '__zr_blk_40 3u8 << { let __zr_tmp_41 = valido; assert!((__zr_tmp_41 as u128) < (::std::mem::size_of::<u8>() * 8) as u128, "corrimiento de {} bits en un {}", __zr_tmp_41, ::std::any::type_name::<u8>()); __zr_tmp_41 };
            }
        })) {
            Ok(__zr_tmp_42) => {
                ::std::result::Result::Ok(__zr_tmp_42)
            },
            Err(__zr_tmp_43) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_43.as_ref(), __zr_origin_37) { ::std::panic::resume_unwind(__zr_tmp_43); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_43))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_44) => (Some(__zr_value_44), None), ::std::result::Result::Err(__zr_error_45) => (None, Some(__zr_error_45)) });
    println!("{} {}", (valor).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}
