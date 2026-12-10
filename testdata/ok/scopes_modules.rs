#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

#[derive(Clone, Debug)]
pub(crate) struct ZrError { pub(crate) msg: String }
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
use crate::later::failLater;

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_call_origin_0 = crate::zr_rt::arrow_origin();
    let __zr_origin_1 = crate::zr_rt::Origin::enter(__zr_call_origin_0);
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_3: {
                let (result, err) = {
                    let __zr_origin_4 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_6 = crate::zr_rt::Origin::enter(Some(__zr_origin_4));
                        '__zr_blk_7: {
                            break '__zr_blk_7 failLater();
                        }
                    })) {
                        Ok(__zr_tmp_8) => {
                            (Some(__zr_tmp_8), None)
                        },
                        Err(__zr_tmp_9) => {
                            if !crate::zr_rt::is_origin(__zr_tmp_9.as_ref(), __zr_origin_4) { ::std::panic::resume_unwind(__zr_tmp_9); }
                            (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_9.as_ref()) }))
                        },
                    }
                };
                println!("no");
            }
        })) {
            Ok(__zr_tmp_10) => {
                __zr_tmp_10
            },
            Err(__zr_tmp_11) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_11.as_ref()) };
                '__zr_blk_3: {
                    println!("afuera: {}", e);
                }
            },
        }
    };
}

mod later {

    pub(crate) fn failLater() -> i32 {
        let __zr_call_origin_12 = crate::zr_rt::arrow_origin();
        let __zr_origin_13 = crate::zr_rt::Origin::enter(__zr_call_origin_12);
        let mut __zr_live_16: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
        let mut __zr_live_17: crate::zr_rt::Live<Option<crate::ZrError>> = crate::zr_rt::Live(::std::option::Option::None);
        enum __zr_actions_18<P0> {
            Action0(P0),
        }
        let mut __zr_pending_19: ::std::vec::Vec<__zr_actions_18<(Option<u64>,)>> = ::std::vec::Vec::new();
        enum __zr_flow_20<Value, Exit0> {
            Value(Value),
            Exit0(Exit0),
        }
        let __zr_once_31 = crate::zr_rt::Once;
        let mut __zr_result_32 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_20<(), i32> {
            ::std::mem::drop(__zr_once_31);
            __zr_flow_20::Value({
                let (__zr_tmp_21, __zr_tmp_22) = {
                    let __zr_origin_23 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_25 = crate::zr_rt::Origin::enter(Some(__zr_origin_23));
                        '__zr_blk_26: {
                            let __zr_defer_origin_14 = Some(__zr_origin_23);
                            __zr_pending_19.push(__zr_actions_18::Action0((__zr_defer_origin_14,)));
                            break '__zr_blk_26 1;
                        }
                    })) {
                        Ok(__zr_tmp_27) => {
                            (Some(__zr_tmp_27), None)
                        },
                        Err(__zr_tmp_28) => {
                            if !crate::zr_rt::is_origin(__zr_tmp_28.as_ref(), __zr_origin_23) { ::std::panic::resume_unwind(__zr_tmp_28); }
                            (None, Some(crate::ZrError { msg: crate::zr_rt::message(__zr_tmp_28.as_ref()) }))
                        },
                    }
                };
                __zr_live_16.0 = ::std::option::Option::Some(__zr_tmp_21);
                __zr_live_17.0 = ::std::option::Option::Some(__zr_tmp_22);
                return __zr_flow_20::Exit0(1);
            })
        }));
        let __zr_failed_33 = __zr_result_32.is_err();
        let mut __zr_cleanup_result_34: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
        while let ::std::option::Option::Some(__zr_action_35) = __zr_pending_19.pop() {
            match __zr_action_35 {
                __zr_actions_18::Action0((mut __zr_deferred_15,)) => {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_34, __zr_failed_33, || {
                        let mut __zr_deferred_15 = __zr_deferred_15;
                        let __zr_origin_36 = crate::zr_rt::Origin::enter(__zr_deferred_15);
                        crate::zr_rt::fail(&("diferido").to_string(), __zr_deferred_15);
                    });
                }
            }
        }
        if let ::std::result::Result::Err(__zr_cleanup_failure_37) = __zr_cleanup_result_34 { __zr_result_32 = ::std::result::Result::Err(__zr_cleanup_failure_37); }
        match __zr_result_32 {
            Ok(__zr_flow_20::Value(__zr_tmp_29)) => {
                unreachable!()
            },
            Ok(__zr_flow_20::Exit0(__zr_tmp_29)) => {
                return __zr_tmp_29;
            },
            Err(__zr_tmp_30) => {
                ::std::panic::resume_unwind(__zr_tmp_30)
            },
        }
    }
}
