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
    pub(super) fn is_origin(payload: &(dyn ::std::any::Any + Send), origin: u64) -> bool {
        if let Some(e) = payload.downcast_ref::<Failure>() { return e.origin == Some(origin); }
        PANIC_ORIGIN.with(|p| p.get()) == Some(origin)
    }
    pub(super) struct Failure { pub message: ::std::string::String, pub origin: Option<u64> }
    pub(super) fn fail(message: &str, origin: Option<u64>) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string(), origin })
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
        let __zr_call_origin_8 = crate::zr_rt::arrow_origin();
        let __zr_origin_9 = crate::zr_rt::Origin::enter(__zr_call_origin_8);
        self.n += 100i8;
        return self.n;
    }

    fn __zr_checked_4(&mut self, __zr_origin_param_5: u64) -> i8 {
        let __zr_call_origin_10 = Some(__zr_origin_param_5);
        let __zr_origin_11 = crate::zr_rt::Origin::enter(__zr_call_origin_10);
        self.n += 100i8;
        return self.n;
    }
}

impl<T: ::std::clone::Clone + 'static> Box<T> {
    fn get(&self, ok: bool) -> T {
        let __zr_call_origin_12 = crate::zr_rt::arrow_origin();
        let __zr_origin_13 = crate::zr_rt::Origin::enter(__zr_call_origin_12);
        if !ok {
            crate::zr_rt::fail(&("get").to_string(), __zr_call_origin_12);
        }
        return (self.v).clone();
    }

    fn __zr_checked_6(&self, ok: bool, __zr_origin_param_7: u64) -> T {
        let __zr_call_origin_14 = Some(__zr_origin_param_7);
        let __zr_origin_15 = crate::zr_rt::Origin::enter(__zr_call_origin_14);
        if !ok {
            crate::zr_rt::fail(&("get").to_string(), Some(__zr_origin_param_7));
        }
        return (self.v).clone();
    }
}

fn pick<T: ::std::clone::Clone + 'static>(x: &T, ok: bool) -> T {
    let __zr_call_origin_16 = crate::zr_rt::arrow_origin();
    let __zr_origin_17 = crate::zr_rt::Origin::enter(__zr_call_origin_16);
    if !ok {
        crate::zr_rt::fail(&("pick").to_string(), __zr_call_origin_16);
    }
    return (*x).clone();
}

fn __zr_checked_0<T: ::std::clone::Clone + 'static>(x: &T, ok: bool, __zr_origin_param_1: u64) -> T {
    let __zr_call_origin_18 = Some(__zr_origin_param_1);
    let __zr_origin_19 = crate::zr_rt::Origin::enter(__zr_call_origin_18);
    if !ok {
        crate::zr_rt::fail(&("pick").to_string(), Some(__zr_origin_param_1));
    }
    return (*x).clone();
}

fn cleanup() -> i32 {
    let __zr_call_origin_20 = crate::zr_rt::arrow_origin();
    let __zr_origin_21 = crate::zr_rt::Origin::enter(__zr_call_origin_20);
    let mut __zr_pending_26: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
    enum __zr_flow_27<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    let __zr_once_30 = crate::zr_rt::Once;
    let mut __zr_result_31 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_27<(), i32> {
        ::std::mem::drop(__zr_once_30);
        __zr_flow_27::Value({
            let __zr_defer_origin_22 = __zr_call_origin_20;
            __zr_pending_26 = ::std::option::Option::Some((__zr_defer_origin_22,));
            return __zr_flow_27::Exit0(2);
        })
    }));
    let __zr_failed_32 = __zr_result_31.is_err();
    let mut __zr_cleanup_result_33: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some((mut __zr_deferred_23,)) = __zr_pending_26.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_33, __zr_failed_32, || {
            let mut __zr_deferred_23 = __zr_deferred_23;
            let __zr_origin_34 = crate::zr_rt::Origin::enter(__zr_deferred_23);
            crate::zr_rt::fail(&("cleanup").to_string(), __zr_deferred_23);
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_35) = __zr_cleanup_result_33 { __zr_result_31 = ::std::result::Result::Err(__zr_cleanup_failure_35); }
    match __zr_result_31 {
        Ok(__zr_flow_27::Value(__zr_tmp_28)) => {
            unreachable!()
        },
        Ok(__zr_flow_27::Exit0(__zr_tmp_28)) => {
            return __zr_tmp_28;
        },
        Err(__zr_tmp_29) => {
            ::std::panic::resume_unwind(__zr_tmp_29)
        },
    }
}

fn __zr_checked_2(__zr_origin_param_3: u64) -> i32 {
    let __zr_call_origin_36 = Some(__zr_origin_param_3);
    let __zr_origin_37 = crate::zr_rt::Origin::enter(__zr_call_origin_36);
    let mut __zr_pending_42: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
    enum __zr_flow_43<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    let __zr_once_46 = crate::zr_rt::Once;
    let mut __zr_result_47 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_43<(), i32> {
        ::std::mem::drop(__zr_once_46);
        __zr_flow_43::Value({
            let __zr_defer_origin_38 = Some(__zr_origin_param_3);
            __zr_pending_42 = ::std::option::Option::Some((__zr_defer_origin_38,));
            return __zr_flow_43::Exit0(2);
        })
    }));
    let __zr_failed_48 = __zr_result_47.is_err();
    let mut __zr_cleanup_result_49: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some((mut __zr_deferred_39,)) = __zr_pending_42.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_49, __zr_failed_48, || {
            let mut __zr_deferred_39 = __zr_deferred_39;
            let __zr_origin_50 = crate::zr_rt::Origin::enter(__zr_deferred_39);
            crate::zr_rt::fail(&("cleanup").to_string(), __zr_deferred_39);
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_51) = __zr_cleanup_result_49 { __zr_result_47 = ::std::result::Result::Err(__zr_cleanup_failure_51); }
    match __zr_result_47 {
        Ok(__zr_flow_43::Value(__zr_tmp_44)) => {
            unreachable!()
        },
        Ok(__zr_flow_43::Exit0(__zr_tmp_44)) => {
            return __zr_tmp_44;
        },
        Err(__zr_tmp_45) => {
            ::std::panic::resume_unwind(__zr_tmp_45)
        },
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_call_origin_52 = crate::zr_rt::arrow_origin();
    let __zr_origin_53 = crate::zr_rt::Origin::enter(__zr_call_origin_52);
    let mut c: Counter = Counter { n: 100i8 };
    let (n, e) = {
        let __zr_origin_54 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_56 = crate::zr_rt::Origin::enter(Some(__zr_origin_54));
            '__zr_blk_57: {
                break '__zr_blk_57 c.__zr_checked_4(__zr_origin_54);
            }
        })) {
            Ok(__zr_tmp_58) => {
                (Some(__zr_tmp_58), None)
            },
            Err(__zr_tmp_59) => {
                if !crate::zr_rt::is_origin(__zr_tmp_59.as_ref(), __zr_origin_54) { ::std::panic::resume_unwind(__zr_tmp_59); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_59.as_ref()) }))
            },
        }
    };
    println!("{}", (e).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let b: Box<i32> = Box::<i32> { v: 4 };
    let (v, err) = {
        let __zr_origin_60 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_62 = crate::zr_rt::Origin::enter(Some(__zr_origin_60));
            '__zr_blk_63: {
                break '__zr_blk_63 b.__zr_checked_6(false, __zr_origin_60);
            }
        })) {
            Ok(__zr_tmp_64) => {
                (Some(__zr_tmp_64), None)
            },
            Err(__zr_tmp_65) => {
                if !crate::zr_rt::is_origin(__zr_tmp_65.as_ref(), __zr_origin_60) { ::std::panic::resume_unwind(__zr_tmp_65); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_65.as_ref()) }))
            },
        }
    };
    println!("{}", (err).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (good, ge) = {
        let __zr_origin_66 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_68 = crate::zr_rt::Origin::enter(Some(__zr_origin_66));
            '__zr_blk_69: {
                break '__zr_blk_69 __zr_checked_0::<i32>(&(7), true, __zr_origin_66);
            }
        })) {
            Ok(__zr_tmp_70) => {
                (Some(__zr_tmp_70), None)
            },
            Err(__zr_tmp_71) => {
                if !crate::zr_rt::is_origin(__zr_tmp_71.as_ref(), __zr_origin_66) { ::std::panic::resume_unwind(__zr_tmp_71); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_71.as_ref()) }))
            },
        }
    };
    if !(ge).is_some() {
        println!("{}", (good).unwrap() + 1);
    }
    let (bad, be) = {
        let __zr_origin_72 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_74 = crate::zr_rt::Origin::enter(Some(__zr_origin_72));
            '__zr_blk_75: {
                break '__zr_blk_75 __zr_checked_0::<String>(&(("x").to_string()), false, __zr_origin_72);
            }
        })) {
            Ok(__zr_tmp_76) => {
                (Some(__zr_tmp_76), None)
            },
            Err(__zr_tmp_77) => {
                if !crate::zr_rt::is_origin(__zr_tmp_77.as_ref(), __zr_origin_72) { ::std::panic::resume_unwind(__zr_tmp_77); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_77.as_ref()) }))
            },
        }
    };
    println!("{}", (be).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (cleaned, ce) = {
        let __zr_origin_78 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_80 = crate::zr_rt::Origin::enter(Some(__zr_origin_78));
            '__zr_blk_81: {
                break '__zr_blk_81 __zr_checked_2(__zr_origin_78);
            }
        })) {
            Ok(__zr_tmp_82) => {
                (Some(__zr_tmp_82), None)
            },
            Err(__zr_tmp_83) => {
                if !crate::zr_rt::is_origin(__zr_tmp_83.as_ref(), __zr_origin_78) { ::std::panic::resume_unwind(__zr_tmp_83); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_83.as_ref()) }))
            },
        }
    };
    println!("{}", (ce).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}
