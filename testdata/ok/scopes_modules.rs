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
    let __zr_origin_0 = crate::zr_rt::Origin::enter(None);
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_2: {
                let (result, err) = {
                    let __zr_origin_3 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_5 = crate::zr_rt::Origin::enter(Some(__zr_origin_3));
                        '__zr_blk_6: {
                            break '__zr_blk_6 failLater();
                        }
                    })) {
                        Ok(__zr_tmp_7) => {
                            (Some(__zr_tmp_7), None)
                        },
                        Err(__zr_tmp_8) => {
                            if !crate::zr_rt::is_origin(__zr_tmp_8.as_ref(), __zr_origin_3) { ::std::panic::resume_unwind(__zr_tmp_8); }
                            (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_8.as_ref()) }))
                        },
                    }
                };
                println!("no");
            }
        })) {
            Ok(__zr_tmp_9) => {
                __zr_tmp_9
            },
            Err(__zr_tmp_10) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_10.as_ref()) };
                '__zr_blk_2: {
                    println!("afuera: {}", e);
                }
            },
        }
    };
}

mod later {

    pub(crate) fn failLater() -> i32 {
        let __zr_origin_11 = crate::zr_rt::Origin::enter(None);
        let mut __zr_live_14: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
        let mut __zr_live_15: crate::zr_rt::Live<Option<crate::ZrError>> = crate::zr_rt::Live(::std::option::Option::None);
        enum __zr_actions_16<P0> {
            Action0(P0),
        }
        let mut __zr_pending_17: ::std::vec::Vec<__zr_actions_16<(Option<u64>,)>> = ::std::vec::Vec::new();
        enum __zr_flow_18<Value, Exit0> {
            Value(Value),
            Exit0(Exit0),
        }
        let __zr_once_29 = crate::zr_rt::Once;
        let mut __zr_result_30 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_18<(), i32> {
            ::std::mem::drop(__zr_once_29);
            __zr_flow_18::Value({
                let (__zr_tmp_19, __zr_tmp_20) = {
                    let __zr_origin_21 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_23 = crate::zr_rt::Origin::enter(Some(__zr_origin_21));
                        '__zr_blk_24: {
                            let __zr_defer_origin_12 = Some(__zr_origin_21);
                            __zr_pending_17.push(__zr_actions_16::Action0((__zr_defer_origin_12,)));
                            break '__zr_blk_24 1;
                        }
                    })) {
                        Ok(__zr_tmp_25) => {
                            (Some(__zr_tmp_25), None)
                        },
                        Err(__zr_tmp_26) => {
                            if !crate::zr_rt::is_origin(__zr_tmp_26.as_ref(), __zr_origin_21) { ::std::panic::resume_unwind(__zr_tmp_26); }
                            (None, Some(crate::ZrError { msg: crate::zr_rt::message(__zr_tmp_26.as_ref()) }))
                        },
                    }
                };
                __zr_live_14.0 = ::std::option::Option::Some(__zr_tmp_19);
                __zr_live_15.0 = ::std::option::Option::Some(__zr_tmp_20);
                return __zr_flow_18::Exit0(1);
            })
        }));
        let __zr_failed_31 = __zr_result_30.is_err();
        let mut __zr_cleanup_result_32: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
        while let ::std::option::Option::Some(__zr_action_33) = __zr_pending_17.pop() {
            match __zr_action_33 {
                __zr_actions_16::Action0((mut __zr_deferred_13,)) => {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_32, __zr_failed_31, || {
                        let mut __zr_deferred_13 = __zr_deferred_13;
                        let __zr_origin_34 = crate::zr_rt::Origin::enter(__zr_deferred_13);
                        crate::zr_rt::fail(&("diferido").to_string(), __zr_deferred_13);
                    });
                }
            }
        }
        if let ::std::result::Result::Err(__zr_cleanup_failure_35) = __zr_cleanup_result_32 { __zr_result_30 = ::std::result::Result::Err(__zr_cleanup_failure_35); }
        match __zr_result_30 {
            Ok(__zr_flow_18::Value(__zr_tmp_27)) => {
                unreachable!()
            },
            Ok(__zr_flow_18::Exit0(__zr_tmp_27)) => {
                return __zr_tmp_27;
            },
            Err(__zr_tmp_28) => {
                ::std::panic::resume_unwind(__zr_tmp_28)
            },
        }
    }
}
