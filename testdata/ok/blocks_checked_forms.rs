#![forbid(unsafe_code)]
// Generado por zer desde blocks_checked_forms.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

#[derive(Clone, Debug)]
struct ZrError { msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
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
    pub(super) struct Failure { pub message: ::std::string::String }
    pub(super) fn fail(message: &str) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string() })
    }
    pub(super) fn run(main: fn()) {
        ::std::panic::set_hook(::std::boxed::Box::new(|_| PANIC_ORIGIN.with(|p| p.set(CURRENT_ORIGIN.with(|c| c.get())))));
        if let Err(error) = ::std::panic::catch_unwind(main) {
            eprintln!("limitación: {}", message(error.as_ref()));
            ::std::process::exit(1);
        }
    }
    pub(super) fn message(payload: &(dyn ::std::any::Any + Send)) -> ::std::string::String {
        if let Some(e) = payload.downcast_ref::<Failure>() { return e.message.clone(); }
        let message = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap_or("fallo de la máquina");
        if message.contains("overflow") { "overflow entero".to_string() }
        else if message.contains("divide by zero") || message.contains("divisor of zero") { "división entera por cero".to_string() }
        else if message.contains("index out of bounds") { "índice fuera de rango".to_string() }
        else if message.contains("Option::unwrap()") { "valor vacío: revisa si es nil".to_string() }
        else { message.to_string() }
    }
    pub(super) struct Once;
    type CleanupFailure = Box<dyn ::std::any::Any + Send>;
    // The future borrows state through this owner. Dropping a suspended future runs
    // its registered actions before destroying the locals, without self references.
    pub(super) struct Scope<S, F: FnMut(&mut S, bool) -> Option<CleanupFailure>> {
        pub state: S,
        action: Option<F>,
    }
    impl<S, F: FnMut(&mut S, bool) -> Option<CleanupFailure>> Scope<S, F> {
        pub(super) fn new(state: S, action: F) -> Self { Self { state, action: Some(action) } }
        pub(super) fn finish(&mut self, original_failure: bool) -> Option<CleanupFailure> {
            self.action.take().and_then(|mut action| action(&mut self.state, original_failure))
        }
    }
    impl<S, F: FnMut(&mut S, bool) -> Option<CleanupFailure>> Drop for Scope<S, F> {
        fn drop(&mut self) {
            if let Some(error) = self.finish(::std::thread::panicking()) { ::std::panic::resume_unwind(error); }
        }
    }
    // Locals outlive the protected body so cleanup observes their final values.
    pub(super) struct Live<T>(pub Option<T>);
    impl<T> ::std::ops::Deref for Live<T> {
        type Target = T;
        fn deref(&self) -> &T { self.0.as_ref().unwrap() }
    }
    impl<T> ::std::ops::DerefMut for Live<T> {
        fn deref_mut(&mut self) -> &mut T { self.0.as_mut().unwrap() }
    }
    pub(super) fn cleanup<T>(result: &mut Result<T, Box<dyn ::std::any::Any + Send>>, original_failure: bool, action: impl FnOnce()) {
        let origin = PANIC_ORIGIN.with(|p| p.get());
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(action)) {
            Err(error) if !original_failure => *result = Err(error),
            _ => { if original_failure || result.is_err() { PANIC_ORIGIN.with(|p| p.set(origin)); } }
        }
    }
}

#[derive(Clone, Copy)]
struct Counter {
    n: i8,
}

#[derive(Clone, Copy)]
struct Box<T: ::std::clone::Clone + 'static> {
    v: T,
}

impl Counter {
    fn bump(&mut self) -> i8 {
        let __zr_call_origin_6 = crate::zr_rt::arrow_origin();
        let __zr_origin_7 = crate::zr_rt::Origin::enter(__zr_call_origin_6);
        self.n += 100i8;
        return self.n;
    }

    fn __zr_checked_4(&mut self, __zr_origin_param_5: u64) -> i8 {
        let __zr_call_origin_8 = Some(__zr_origin_param_5);
        let __zr_origin_9 = crate::zr_rt::Origin::enter(__zr_call_origin_8);
        self.n += 100i8;
        return self.n;
    }
}

impl<T: ::std::clone::Clone + 'static> Box<T> {
    fn get(&self, ok: bool) -> T {
        let __zr_call_origin_10 = crate::zr_rt::arrow_origin();
        let __zr_origin_11 = crate::zr_rt::Origin::enter(__zr_call_origin_10);
        if !ok {
            crate::zr_rt::fail(&("get").to_string());
        }
        return (self.v).clone();
    }
}

fn pick<T: ::std::clone::Clone + 'static>(x: &T, ok: bool) -> T {
    let __zr_call_origin_12 = crate::zr_rt::arrow_origin();
    let __zr_origin_13 = crate::zr_rt::Origin::enter(__zr_call_origin_12);
    if !ok {
        crate::zr_rt::fail(&("pick").to_string());
    }
    return (*x).clone();
}

fn __zr_checked_0<T: ::std::clone::Clone + 'static>(x: &T, ok: bool, __zr_origin_param_1: u64) -> T {
    let __zr_call_origin_14 = Some(__zr_origin_param_1);
    let __zr_origin_15 = crate::zr_rt::Origin::enter(__zr_call_origin_14);
    if !ok {
        crate::zr_rt::fail(&("pick").to_string());
    }
    return (*x).clone();
}

fn cleanup() -> i32 {
    let __zr_call_origin_16 = crate::zr_rt::arrow_origin();
    let __zr_origin_17 = crate::zr_rt::Origin::enter(__zr_call_origin_16);
    let mut __zr_pending_22: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
    enum __zr_flow_23<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    let __zr_once_26 = crate::zr_rt::Once;
    let mut __zr_result_27 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_23<(), i32> {
        ::std::mem::drop(__zr_once_26);
        __zr_flow_23::Value({
            let __zr_defer_origin_18 = __zr_call_origin_16;
            __zr_pending_22 = ::std::option::Option::Some((__zr_defer_origin_18,));
            return __zr_flow_23::Exit0(2);
        })
    }));
    let __zr_failed_28 = __zr_result_27.is_err();
    let mut __zr_cleanup_result_29: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some((mut __zr_deferred_19,)) = __zr_pending_22.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_29, __zr_failed_28, || {
            let mut __zr_deferred_19 = __zr_deferred_19;
            let __zr_origin_30 = crate::zr_rt::Origin::enter(__zr_deferred_19);
            crate::zr_rt::fail(&("cleanup").to_string());
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_31) = __zr_cleanup_result_29 { __zr_result_27 = ::std::result::Result::Err(__zr_cleanup_failure_31); }
    match __zr_result_27 {
        Ok(__zr_flow_23::Value(__zr_tmp_24)) => {
            unreachable!()
        },
        Ok(__zr_flow_23::Exit0(__zr_tmp_24)) => {
            return __zr_tmp_24;
        },
        Err(__zr_tmp_25) => {
            ::std::panic::resume_unwind(__zr_tmp_25)
        },
    }
}

fn __zr_checked_2(__zr_origin_param_3: u64) -> i32 {
    let __zr_call_origin_32 = Some(__zr_origin_param_3);
    let __zr_origin_33 = crate::zr_rt::Origin::enter(__zr_call_origin_32);
    let mut __zr_pending_38: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
    enum __zr_flow_39<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    let __zr_once_42 = crate::zr_rt::Once;
    let mut __zr_result_43 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_39<(), i32> {
        ::std::mem::drop(__zr_once_42);
        __zr_flow_39::Value({
            let __zr_defer_origin_34 = Some(__zr_origin_param_3);
            __zr_pending_38 = ::std::option::Option::Some((__zr_defer_origin_34,));
            return __zr_flow_39::Exit0(2);
        })
    }));
    let __zr_failed_44 = __zr_result_43.is_err();
    let mut __zr_cleanup_result_45: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some((mut __zr_deferred_35,)) = __zr_pending_38.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_45, __zr_failed_44, || {
            let mut __zr_deferred_35 = __zr_deferred_35;
            let __zr_origin_46 = crate::zr_rt::Origin::enter(__zr_deferred_35);
            crate::zr_rt::fail(&("cleanup").to_string());
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_47) = __zr_cleanup_result_45 { __zr_result_43 = ::std::result::Result::Err(__zr_cleanup_failure_47); }
    match __zr_result_43 {
        Ok(__zr_flow_39::Value(__zr_tmp_40)) => {
            unreachable!()
        },
        Ok(__zr_flow_39::Exit0(__zr_tmp_40)) => {
            return __zr_tmp_40;
        },
        Err(__zr_tmp_41) => {
            ::std::panic::resume_unwind(__zr_tmp_41)
        },
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_call_origin_48 = crate::zr_rt::arrow_origin();
    let __zr_origin_49 = crate::zr_rt::Origin::enter(__zr_call_origin_48);
    let mut c: Counter = Counter { n: 100i8 };
    let (n, overflow) = (match {
        let __zr_origin_50 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_52 = crate::zr_rt::Origin::enter(Some(__zr_origin_50));
            '__zr_blk_53: {
                break '__zr_blk_53 c.__zr_checked_4(__zr_origin_50);
            }
        })) {
            Ok(__zr_tmp_54) => {
                ::std::result::Result::Ok(__zr_tmp_54)
            },
            Err(__zr_tmp_55) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_55.as_ref(), __zr_origin_50) { ::std::panic::resume_unwind(__zr_tmp_55); }
                ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_55.as_ref()) })
            },
        }
    } { ::std::result::Result::Ok(__zr_value_56) => (Some(__zr_value_56), None), ::std::result::Result::Err(__zr_error_57) => (None, Some(__zr_error_57)) });
    println!("{}", (overflow).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let b: Box<i32> = Box::<i32> { v: 4 };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_59: {
                let (v, err) = (match {
                    let __zr_origin_60 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_62 = crate::zr_rt::Origin::enter(Some(__zr_origin_60));
                        '__zr_blk_63: {
                            break '__zr_blk_63 b.get(false);
                        }
                    })) {
                        Ok(__zr_tmp_64) => {
                            ::std::result::Result::Ok(__zr_tmp_64)
                        },
                        Err(__zr_tmp_65) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_65.as_ref(), __zr_origin_60) { ::std::panic::resume_unwind(__zr_tmp_65); }
                            ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_65.as_ref()) })
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_66) => (Some(__zr_value_66), None), ::std::result::Result::Err(__zr_error_67) => (None, Some(__zr_error_67)) });
            }
        })) {
            Ok(__zr_tmp_68) => {
                __zr_tmp_68
            },
            Err(__zr_tmp_69) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_69.as_ref()) };
                '__zr_blk_59: {
                    println!("{}", e);
                }
            },
        }
    };
    let (good, ge) = (match {
        let __zr_origin_70 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_72 = crate::zr_rt::Origin::enter(Some(__zr_origin_70));
            '__zr_blk_73: {
                break '__zr_blk_73 __zr_checked_0::<i32>(&(7), true, __zr_origin_70);
            }
        })) {
            Ok(__zr_tmp_74) => {
                ::std::result::Result::Ok(__zr_tmp_74)
            },
            Err(__zr_tmp_75) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_75.as_ref(), __zr_origin_70) { ::std::panic::resume_unwind(__zr_tmp_75); }
                ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_75.as_ref()) })
            },
        }
    } { ::std::result::Result::Ok(__zr_value_76) => (Some(__zr_value_76), None), ::std::result::Result::Err(__zr_error_77) => (None, Some(__zr_error_77)) });
    if !(ge).is_some() {
        println!("{}", (good).unwrap() + 1);
    }
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_79: {
                let (bad, be) = (match {
                    let __zr_origin_80 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_82 = crate::zr_rt::Origin::enter(Some(__zr_origin_80));
                        '__zr_blk_83: {
                            break '__zr_blk_83 __zr_checked_0::<String>(&(("x").to_string()), false, __zr_origin_80);
                        }
                    })) {
                        Ok(__zr_tmp_84) => {
                            ::std::result::Result::Ok(__zr_tmp_84)
                        },
                        Err(__zr_tmp_85) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_85.as_ref(), __zr_origin_80) { ::std::panic::resume_unwind(__zr_tmp_85); }
                            ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_85.as_ref()) })
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_86) => (Some(__zr_value_86), None), ::std::result::Result::Err(__zr_error_87) => (None, Some(__zr_error_87)) });
            }
        })) {
            Ok(__zr_tmp_88) => {
                __zr_tmp_88
            },
            Err(__zr_tmp_89) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_89.as_ref()) };
                '__zr_blk_79: {
                    println!("{}", e);
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_91: {
                let (cleaned, ce) = (match {
                    let __zr_origin_92 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_94 = crate::zr_rt::Origin::enter(Some(__zr_origin_92));
                        '__zr_blk_95: {
                            break '__zr_blk_95 __zr_checked_2(__zr_origin_92);
                        }
                    })) {
                        Ok(__zr_tmp_96) => {
                            ::std::result::Result::Ok(__zr_tmp_96)
                        },
                        Err(__zr_tmp_97) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_97.as_ref(), __zr_origin_92) { ::std::panic::resume_unwind(__zr_tmp_97); }
                            ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_97.as_ref()) })
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_98) => (Some(__zr_value_98), None), ::std::result::Result::Err(__zr_error_99) => (None, Some(__zr_error_99)) });
            }
        })) {
            Ok(__zr_tmp_100) => {
                __zr_tmp_100
            },
            Err(__zr_tmp_101) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_101.as_ref()) };
                '__zr_blk_91: {
                    println!("{}", e);
                }
            },
        }
    };
}
