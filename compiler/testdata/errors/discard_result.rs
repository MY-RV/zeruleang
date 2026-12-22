#![forbid(unsafe_code)]
// Generado por zer desde discard_result.zr. No editar.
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

fn entrada() -> String {
    let __zr_call_origin_2 = crate::zr_rt::arrow_origin();
    let __zr_origin_3 = crate::zr_rt::Origin::enter(__zr_call_origin_2);
    println!("leída");
    return String::from("no");
}

fn suma(n: i32) -> i32 {
    let __zr_call_origin_4 = crate::zr_rt::arrow_origin();
    let __zr_origin_5 = crate::zr_rt::Origin::enter(__zr_call_origin_4);
    return n + 1;
}

fn __zr_checked_0(n: i32, __zr_origin_param_1: u64) -> i32 {
    let __zr_call_origin_6 = Some(__zr_origin_param_1);
    let __zr_origin_7 = crate::zr_rt::Origin::enter(__zr_call_origin_6);
    return i32::checked_add(n, 1).expect("attempt to calculate with overflow");
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_call_origin_8 = crate::zr_rt::arrow_origin();
    let __zr_origin_9 = crate::zr_rt::Origin::enter(__zr_call_origin_8);
    let _ = (match ((&entrada()).to_string()).parse::<i32>() { ::std::result::Result::Ok(__zr_tmp_10) => ::std::result::Result::Ok(__zr_tmp_10), ::std::result::Result::Err(__zr_tmp_11) => ::std::result::Result::Err(ZrError::from(__zr_tmp_11.to_string())) });
    let _: ::std::result::Result<i32, ZrError> = (match ((&entrada()).to_string()).parse::<i32>() { ::std::result::Result::Ok(__zr_tmp_12) => ::std::result::Result::Ok(__zr_tmp_12), ::std::result::Result::Err(__zr_tmp_13) => ::std::result::Result::Err(ZrError::from(__zr_tmp_13.to_string())) });
    let _ = {
        let __zr_origin_14 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_16 = crate::zr_rt::Origin::enter(Some(__zr_origin_14));
            '__zr_blk_17: {
                break '__zr_blk_17 __zr_checked_0(2147483647, __zr_origin_14);
            }
        })) {
            Ok(__zr_tmp_18) => {
                ::std::result::Result::Ok(__zr_tmp_18)
            },
            Err(__zr_tmp_19) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_19.as_ref(), __zr_origin_14) { ::std::panic::resume_unwind(__zr_tmp_19); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_19))
            },
        }
    };
    let n: i32 = 2147483647;
    let _ = {
        let __zr_origin_20 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_22 = crate::zr_rt::Origin::enter(Some(__zr_origin_20));
            '__zr_blk_23: {
                println!("{}", i32::checked_add(n, 1).expect("attempt to calculate with overflow"));
            }
        })) {
            Ok(__zr_tmp_24) => {
                ::std::result::Result::Ok(__zr_tmp_24)
            },
            Err(__zr_tmp_25) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_25.as_ref(), __zr_origin_20) { ::std::panic::resume_unwind(__zr_tmp_25); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_25))
            },
        }
    };
    {
        '__zr_blk_26: {
            println!("sin cuentas");
        }
    };
    let _: ::std::result::Result<i32, ZrError> = {
        let __zr_origin_27 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_29 = crate::zr_rt::Origin::enter(Some(__zr_origin_27));
            '__zr_blk_30: {
                break '__zr_blk_30 i32::checked_add(n, 1).expect("attempt to calculate with overflow");
            }
        })) {
            Ok(__zr_tmp_31) => {
                ::std::result::Result::Ok(__zr_tmp_31)
            },
            Err(__zr_tmp_32) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_32.as_ref(), __zr_origin_27) { ::std::panic::resume_unwind(__zr_tmp_32); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_32))
            },
        }
    };
    println!("sigue");
}
