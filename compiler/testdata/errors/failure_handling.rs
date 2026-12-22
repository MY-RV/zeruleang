#![forbid(unsafe_code)]
// Generado por zer desde failure_handling.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

pub(crate) trait ZrErrorTrait: 'static + Send {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait>;
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait;
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait;
    fn __zr_report(&self) -> ::std::string::String { self.errmsg() }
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
        if let Some(chain) = payload.downcast_ref::<FailureChain>() { return is_arithmetic_origin(chain.latest.as_ref(), origin); }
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
    pub(super) fn raise(error: super::ZrError) -> ! { ::std::panic::panic_any(error) }
    #[derive(Clone)]
    struct ChainedError(super::ZrError, super::ZrError);
    impl super::ZrErrorTrait for ChainedError {
        fn __zr_clone_error(&self) -> super::ZrError { Box::new(self.clone()) }
        fn __zr_error_view(&self) -> &dyn super::ZrErrorTrait { self }
        fn __zr_error_view_mut(&mut self) -> &mut dyn super::ZrErrorTrait { self }
        fn errmsg(&self) -> String { self.0.errmsg() }
        fn __zr_report(&self) -> String { format!("{}\nfallo anterior: {}", self.0.as_ref().__zr_report(), self.1.as_ref().__zr_report()) }
    }
    pub(super) fn caught_error(payload: ::std::boxed::Box<dyn ::std::any::Any + Send>) -> super::ZrError {
        let payload = match payload.downcast::<FailureChain>() {
            Ok(chain) => return Box::new(ChainedError(caught_error(chain.latest), caught_error(chain.previous))),
            Err(payload) => payload,
        };
        let payload = match payload.downcast::<super::ZrError>() { Ok(error) => return *error, Err(payload) => payload };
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
        if let Some(chain) = payload.downcast_ref::<FailureChain>() { return format!("{}\nfallo anterior: {}", message(chain.latest.as_ref()), message(chain.previous.as_ref())); }
        if let Some(e) = payload.downcast_ref::<Failure>() { return e.message.clone(); }
        if let Some(e) = payload.downcast_ref::<super::ZrError>() { return e.as_ref().__zr_report(); }
        let message = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap_or("fallo de la máquina");
        if message.contains("overflow") { "overflow entero".to_string() }
        else if message.contains("divide by zero") || message.contains("divisor of zero") { "división entera por cero".to_string() }
        else if message.contains("index out of bounds") { "índice fuera de rango".to_string() }
        else if message.contains("Option::unwrap()") { "valor vacío: revisa si es nil".to_string() }
        else { message.to_string() }
    }
    struct FailureChain { latest: CleanupFailure, previous: CleanupFailure }
    pub(super) fn cleanup_failed<T>(result: &mut Result<T, CleanupFailure>, error: CleanupFailure) {
        match result {
            Ok(_) => *result = Err(error),
            Err(current) => {
                let previous = ::std::mem::replace(current, Box::new(()));
                *current = Box::new(FailureChain { latest: error, previous });
            }
        }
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
            let unwinding = ::std::thread::panicking();
            if let Some(error) = self.finish(unwinding) { if !unwinding { ::std::panic::resume_unwind(error); } }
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
            Err(error) => cleanup_failed(result, error),
            _ => { if original_failure || result.is_err() { PANIC_ORIGIN.with(|p| p.set(origin)); } }
        }
    }
}

fn risky() -> i32 {
    let __zr_call_origin_0 = crate::zr_rt::arrow_origin();
    let __zr_origin_1 = crate::zr_rt::Origin::enter(__zr_call_origin_0);
    crate::zr_rt::raise(ZrError::from(("falló").to_string()));
}

fn calleeOverflow() -> i32 {
    let __zr_call_origin_2 = crate::zr_rt::arrow_origin();
    let __zr_origin_3 = crate::zr_rt::Origin::enter(__zr_call_origin_2);
    let n: i32 = 2147483647;
    return n + 1;
}

fn rescued() -> i32 {
    let __zr_call_origin_4 = crate::zr_rt::arrow_origin();
    let __zr_origin_5 = crate::zr_rt::Origin::enter(__zr_call_origin_4);
    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
        let mut __zr_pending_11: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
        let __zr_once_15 = crate::zr_rt::Once;
        let mut __zr_result_16 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            ::std::mem::drop(__zr_once_15);
            let __zr_defer_origin_7 = __zr_call_origin_4;
            __zr_pending_11 = ::std::option::Option::Some((__zr_defer_origin_7,));
            crate::zr_rt::fail(&("función").to_string());
        }));
        let __zr_failed_17 = __zr_result_16.is_err();
        let mut __zr_cleanup_result_18: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
        if let ::std::option::Option::Some((mut __zr_deferred_8,)) = __zr_pending_11.take() {
            crate::zr_rt::cleanup(&mut __zr_cleanup_result_18, __zr_failed_17, || {
                let mut __zr_deferred_8 = __zr_deferred_8;
                let __zr_origin_19 = crate::zr_rt::Origin::enter(__zr_deferred_8);
                println!("limpieza función");
            });
        }
        if let ::std::result::Result::Err(__zr_cleanup_failure_20) = __zr_cleanup_result_18 { crate::zr_rt::cleanup_failed(&mut __zr_result_16, __zr_cleanup_failure_20); }
        match __zr_result_16 {
            Ok(__zr_tmp_13) => {
                unreachable!()
            },
            Err(__zr_tmp_14) => {
                ::std::panic::resume_unwind(__zr_tmp_14)
            },
        }
    })) {
        Ok(__zr_tmp_21) => {
            unreachable!()
        },
        Err(__zr_tmp_22) => {
            let mut e = crate::zr_rt::caught_error(__zr_tmp_22);
            let mut __zr_pending_27: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
            enum __zr_flow_28<Value, Exit0> {
                Value(Value),
                Exit0(Exit0),
            }
            let __zr_once_31 = crate::zr_rt::Once;
            let mut __zr_result_32 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_28<(), i32> {
                ::std::mem::drop(__zr_once_31);
                __zr_flow_28::Value({
                    let __zr_defer_origin_23 = __zr_call_origin_4;
                    __zr_pending_27 = ::std::option::Option::Some((__zr_defer_origin_23,));
                    return __zr_flow_28::Exit0(6);
                })
            }));
            let __zr_failed_33 = __zr_result_32.is_err();
            let mut __zr_cleanup_result_34: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some((mut __zr_deferred_24,)) = __zr_pending_27.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_34, __zr_failed_33, || {
                    let mut __zr_deferred_24 = __zr_deferred_24;
                    let __zr_origin_35 = crate::zr_rt::Origin::enter(__zr_deferred_24);
                    println!("limpieza handler: {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_36) = __zr_cleanup_result_34 { crate::zr_rt::cleanup_failed(&mut __zr_result_32, __zr_cleanup_failure_36); }
            match __zr_result_32 {
                Ok(__zr_flow_28::Value(__zr_tmp_29)) => {
                    unreachable!()
                },
                Ok(__zr_flow_28::Exit0(__zr_tmp_29)) => {
                    return __zr_tmp_29;
                },
                Err(__zr_tmp_30) => {
                    ::std::panic::resume_unwind(__zr_tmp_30)
                },
            }
        },
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_call_origin_37 = crate::zr_rt::arrow_origin();
    let __zr_origin_38 = crate::zr_rt::Origin::enter(__zr_call_origin_37);
    let mut __zr_live_41: crate::zr_rt::Live<i32> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_pending_44: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
    let __zr_once_225 = crate::zr_rt::Once;
    let mut __zr_result_226 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
        ::std::mem::drop(__zr_once_225);
        println!("{}", rescued());
        __zr_live_41.0 = ::std::option::Option::Some(1);
        let __zr_defer_origin_39 = __zr_call_origin_37;
        __zr_pending_44 = ::std::option::Option::Some((__zr_defer_origin_39,));
        __zr_live_41.0 = ::std::option::Option::Some(2);
        let value: i32 = {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_47: {
                    let mut __zr_pending_52: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                    enum __zr_flow_53<Value, Exit0> {
                        Value(Value),
                        Exit0(Exit0),
                    }
                    let __zr_once_56 = crate::zr_rt::Once;
                    let mut __zr_result_57 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_53<(), i32> {
                        ::std::mem::drop(__zr_once_56);
                        __zr_flow_53::Value({
                            let __zr_defer_origin_48 = __zr_call_origin_37;
                            __zr_pending_52 = ::std::option::Option::Some((__zr_defer_origin_48,));
                            return __zr_flow_53::Exit0(risky());
                        })
                    }));
                    let __zr_failed_58 = __zr_result_57.is_err();
                    let mut __zr_cleanup_result_59: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                    if let ::std::option::Option::Some((mut __zr_deferred_49,)) = __zr_pending_52.take() {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_59, __zr_failed_58, || {
                            let mut __zr_deferred_49 = __zr_deferred_49;
                            let __zr_origin_60 = crate::zr_rt::Origin::enter(__zr_deferred_49);
                            println!("limpiar");
                        });
                    }
                    if let ::std::result::Result::Err(__zr_cleanup_failure_61) = __zr_cleanup_result_59 { crate::zr_rt::cleanup_failed(&mut __zr_result_57, __zr_cleanup_failure_61); }
                    match __zr_result_57 {
                        Ok(__zr_flow_53::Value(__zr_tmp_54)) => {
                            unreachable!()
                        },
                        Ok(__zr_flow_53::Exit0(__zr_tmp_54)) => {
                            break '__zr_blk_47 __zr_tmp_54;
                        },
                        Err(__zr_tmp_55) => {
                            ::std::panic::resume_unwind(__zr_tmp_55)
                        },
                    }
                }
            })) {
                Ok(__zr_tmp_62) => {
                    __zr_tmp_62
                },
                Err(__zr_tmp_63) => {
                    let mut e = crate::zr_rt::caught_error(__zr_tmp_63);
                    '__zr_blk_47: {
                        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                        break '__zr_blk_47 5;
                    }
                },
            }
        };
        println!("{}", value);
        let (a, err) = (match {
            let __zr_origin_64 = crate::zr_rt::origin();
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                let __zr_origin_66 = crate::zr_rt::Origin::enter(Some(__zr_origin_64));
                '__zr_blk_67: {
                    break '__zr_blk_67 i32::checked_mul(3, 4).expect("attempt to calculate with overflow");
                }
            })) {
                Ok(__zr_tmp_68) => {
                    ::std::result::Result::Ok(__zr_tmp_68)
                },
                Err(__zr_tmp_69) => {
                    if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_69.as_ref(), __zr_origin_64) { ::std::panic::resume_unwind(__zr_tmp_69); }
                    ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_69))
                },
            }
        } { ::std::result::Result::Ok(__zr_value_70) => (Some(__zr_value_70), None), ::std::result::Result::Err(__zr_error_71) => (None, Some(__zr_error_71)) });
        if !(err).is_some() {
            println!("{}", (a).unwrap() + 1);
        }
        let (b, err2) = (match {
            let __zr_origin_72 = crate::zr_rt::origin();
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                let __zr_origin_74 = crate::zr_rt::Origin::enter(Some(__zr_origin_72));
                '__zr_blk_75: {
                    let max: i32 = 2147483647;
                    break '__zr_blk_75 i32::checked_add(max, 1).expect("attempt to calculate with overflow");
                }
            })) {
                Ok(__zr_tmp_76) => {
                    ::std::result::Result::Ok(__zr_tmp_76)
                },
                Err(__zr_tmp_77) => {
                    if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_77.as_ref(), __zr_origin_72) { ::std::panic::resume_unwind(__zr_tmp_77); }
                    ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_77))
                },
            }
        } { ::std::result::Result::Ok(__zr_value_78) => (Some(__zr_value_78), None), ::std::result::Result::Err(__zr_error_79) => (None, Some(__zr_error_79)) });
        println!("{}: {}", (b).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err2).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        let (c, err3) = (match {
            let __zr_origin_80 = crate::zr_rt::origin();
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                let __zr_origin_82 = crate::zr_rt::Origin::enter(Some(__zr_origin_80));
                '__zr_blk_83: {
                    let zero: i32 = 0;
                    break '__zr_blk_83 10 / zero;
                }
            })) {
                Ok(__zr_tmp_84) => {
                    ::std::result::Result::Ok(__zr_tmp_84)
                },
                Err(__zr_tmp_85) => {
                    if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_85.as_ref(), __zr_origin_80) { ::std::panic::resume_unwind(__zr_tmp_85); }
                    ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_85))
                },
            }
        } { ::std::result::Result::Ok(__zr_value_86) => (Some(__zr_value_86), None), ::std::result::Result::Err(__zr_error_87) => (None, Some(__zr_error_87)) });
        println!("{}: {}", (c).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err3).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_89: {
                    let (d, err4) = (match {
                        let __zr_origin_90 = crate::zr_rt::origin();
                        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                            let __zr_origin_92 = crate::zr_rt::Origin::enter(Some(__zr_origin_90));
                            '__zr_blk_93: {
                                crate::zr_rt::fail(&("explícito").to_string());
                                break '__zr_blk_93 1;
                            }
                        })) {
                            Ok(__zr_tmp_94) => {
                                ::std::result::Result::Ok(__zr_tmp_94)
                            },
                            Err(__zr_tmp_95) => {
                                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_95.as_ref(), __zr_origin_90) { ::std::panic::resume_unwind(__zr_tmp_95); }
                                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_95))
                            },
                        }
                    } { ::std::result::Result::Ok(__zr_value_96) => (Some(__zr_value_96), None), ::std::result::Result::Err(__zr_error_97) => (None, Some(__zr_error_97)) });
                }
            })) {
                Ok(__zr_tmp_98) => {
                    __zr_tmp_98
                },
                Err(__zr_tmp_99) => {
                    let mut e = crate::zr_rt::caught_error(__zr_tmp_99);
                    '__zr_blk_89: {
                        println!("raise: {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                    }
                },
            }
        };
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_101: {
                    let (ignored, err5) = (match {
                        let __zr_origin_102 = crate::zr_rt::origin();
                        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                            let __zr_origin_104 = crate::zr_rt::Origin::enter(Some(__zr_origin_102));
                            '__zr_blk_105: {
                                break '__zr_blk_105 calleeOverflow();
                            }
                        })) {
                            Ok(__zr_tmp_106) => {
                                ::std::result::Result::Ok(__zr_tmp_106)
                            },
                            Err(__zr_tmp_107) => {
                                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_107.as_ref(), __zr_origin_102) { ::std::panic::resume_unwind(__zr_tmp_107); }
                                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_107))
                            },
                        }
                    } { ::std::result::Result::Ok(__zr_value_108) => (Some(__zr_value_108), None), ::std::result::Result::Err(__zr_error_109) => (None, Some(__zr_error_109)) });
                    println!("no");
                }
            })) {
                Ok(__zr_tmp_110) => {
                    __zr_tmp_110
                },
                Err(__zr_tmp_111) => {
                    let mut e = crate::zr_rt::caught_error(__zr_tmp_111);
                    '__zr_blk_101: {
                        println!("afuera: {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                    }
                },
            }
        };
        '__zr_blk_112: for i in 0..2 {
            let mut __zr_pending_117: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
            let __zr_once_121 = crate::zr_rt::Once;
            let mut __zr_result_122 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_121);
                let __zr_defer_origin_113 = __zr_call_origin_37;
                __zr_pending_117 = ::std::option::Option::Some((__zr_defer_origin_113,));
                println!("cuerpo {}", i);
            }));
            let __zr_failed_123 = __zr_result_122.is_err();
            let mut __zr_cleanup_result_124: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some((mut __zr_deferred_114,)) = __zr_pending_117.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_124, __zr_failed_123, || {
                    let mut __zr_deferred_114 = __zr_deferred_114;
                    let __zr_origin_125 = crate::zr_rt::Origin::enter(__zr_deferred_114);
                    println!("vuelta {}", i);
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_126) = __zr_cleanup_result_124 { crate::zr_rt::cleanup_failed(&mut __zr_result_122, __zr_cleanup_failure_126); }
            match __zr_result_122 {
                Ok(__zr_tmp_119) => {
                    __zr_tmp_119
                },
                Err(__zr_tmp_120) => {
                    ::std::panic::resume_unwind(__zr_tmp_120)
                },
            }
        }
        {
            enum __zr_actions_130<P0> {
                Action0(P0),
            }
            let mut __zr_pending_131: ::std::vec::Vec<__zr_actions_130<(Option<u64>, String)>> = ::std::vec::Vec::new();
            let __zr_once_136 = crate::zr_rt::Once;
            let mut __zr_result_137 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_136);
                'files: for i in 0..2 {
                    '__zr_blk_133: for j in 0..2 {
                        let name: String = format!("{}{}", i, j);
                        let __zr_defer_origin_127 = __zr_call_origin_37;
                        __zr_pending_131.push(__zr_actions_130::Action0((__zr_defer_origin_127, name)));
                    }
                }
            }));
            let __zr_failed_138 = __zr_result_137.is_err();
            let mut __zr_cleanup_result_139: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            while let ::std::option::Option::Some(__zr_action_140) = __zr_pending_131.pop() {
                match __zr_action_140 {
                    __zr_actions_130::Action0((mut __zr_deferred_128, mut __zr_deferred_129)) => {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_139, __zr_failed_138, || {
                            let mut __zr_deferred_128 = __zr_deferred_128;
                            let mut __zr_deferred_129 = __zr_deferred_129;
                            let __zr_origin_141 = crate::zr_rt::Origin::enter(__zr_deferred_128);
                            println!("{}", __zr_deferred_129);
                        });
                    }
                }
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_142) = __zr_cleanup_result_139 { crate::zr_rt::cleanup_failed(&mut __zr_result_137, __zr_cleanup_failure_142); }
            match __zr_result_137 {
                Ok(__zr_tmp_134) => {
                    __zr_tmp_134
                },
                Err(__zr_tmp_135) => {
                    ::std::panic::resume_unwind(__zr_tmp_135)
                },
            }
        }
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_144: {
                    crate::zr_rt::fail(&("primero").to_string());
                }
            })) {
                Ok(__zr_tmp_145) => {
                    __zr_tmp_145
                },
                Err(__zr_tmp_146) => {
                    let mut e = crate::zr_rt::caught_error(__zr_tmp_146);
                    '__zr_blk_144: {
                        {
                            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                                '__zr_blk_148: {
                                    crate::zr_rt::raise((*(&e)).clone());
                                }
                            })) {
                                Ok(__zr_tmp_149) => {
                                    __zr_tmp_149
                                },
                                Err(__zr_tmp_150) => {
                                    let mut other = crate::zr_rt::caught_error(__zr_tmp_150);
                                    '__zr_blk_148: {
                                        println!("redisparo: {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&other)));
                                    }
                                },
                            }
                        };
                    }
                },
            }
        };
        '__zr_blk_151: for i in 0..2 {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                if i == 0 {
                    crate::zr_rt::fail(&("vuelta fallida").to_string());
                }
                println!("sigue {}", i);
            })) {
                Ok(__zr_tmp_153) => {
                    __zr_tmp_153
                },
                Err(__zr_tmp_154) => {
                    let mut e = crate::zr_rt::caught_error(__zr_tmp_154);
                    println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                },
            }
        }
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_156: {
                    let mut __zr_live_159: crate::zr_rt::Live<String> = crate::zr_rt::Live(::std::option::Option::None);
                    let mut __zr_pending_162: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                    let __zr_once_166 = crate::zr_rt::Once;
                    let mut __zr_result_167 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        ::std::mem::drop(__zr_once_166);
                        __zr_live_159.0 = ::std::option::Option::Some(String::from("recurso"));
                        let __zr_defer_origin_157 = __zr_call_origin_37;
                        __zr_pending_162 = ::std::option::Option::Some((__zr_defer_origin_157,));
                        crate::zr_rt::fail(&("local").to_string());
                    }));
                    let __zr_failed_168 = __zr_result_167.is_err();
                    let mut __zr_cleanup_result_169: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                    if let ::std::option::Option::Some((mut __zr_deferred_158,)) = __zr_pending_162.take() {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_169, __zr_failed_168, || {
                            let mut __zr_deferred_158 = __zr_deferred_158;
                            let __zr_origin_170 = crate::zr_rt::Origin::enter(__zr_deferred_158);
                            println!("{}", (*__zr_live_159));
                        });
                    }
                    if let ::std::result::Result::Err(__zr_cleanup_failure_171) = __zr_cleanup_result_169 { crate::zr_rt::cleanup_failed(&mut __zr_result_167, __zr_cleanup_failure_171); }
                    match __zr_result_167 {
                        Ok(__zr_tmp_164) => {
                            __zr_tmp_164
                        },
                        Err(__zr_tmp_165) => {
                            ::std::panic::resume_unwind(__zr_tmp_165)
                        },
                    }
                }
            })) {
                Ok(__zr_tmp_172) => {
                    __zr_tmp_172
                },
                Err(__zr_tmp_173) => {
                    let mut e = crate::zr_rt::caught_error(__zr_tmp_173);
                    '__zr_blk_156: {
                        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                    }
                },
            }
        };
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_175: {
                    let mut __zr_pending_182: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                    let mut __zr_pending_183: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                    let __zr_once_187 = crate::zr_rt::Once;
                    let mut __zr_result_188 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        ::std::mem::drop(__zr_once_187);
                        let __zr_defer_origin_176 = __zr_call_origin_37;
                        __zr_pending_182 = ::std::option::Option::Some((__zr_defer_origin_176,));
                        let __zr_defer_origin_178 = __zr_call_origin_37;
                        __zr_pending_183 = ::std::option::Option::Some((__zr_defer_origin_178,));
                    }));
                    let __zr_failed_189 = __zr_result_188.is_err();
                    let mut __zr_cleanup_result_190: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                    if let ::std::option::Option::Some((mut __zr_deferred_179,)) = __zr_pending_183.take() {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_190, __zr_failed_189, || {
                            let mut __zr_deferred_179 = __zr_deferred_179;
                            let __zr_origin_191 = crate::zr_rt::Origin::enter(__zr_deferred_179);
                            println!("segundo defer");
                            crate::zr_rt::fail(&("primero").to_string());
                        });
                    }
                    if let ::std::option::Option::Some((mut __zr_deferred_177,)) = __zr_pending_182.take() {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_190, __zr_failed_189, || {
                            let mut __zr_deferred_177 = __zr_deferred_177;
                            let __zr_origin_192 = crate::zr_rt::Origin::enter(__zr_deferred_177);
                            crate::zr_rt::fail(&("último").to_string());
                        });
                    }
                    if let ::std::result::Result::Err(__zr_cleanup_failure_193) = __zr_cleanup_result_190 { crate::zr_rt::cleanup_failed(&mut __zr_result_188, __zr_cleanup_failure_193); }
                    match __zr_result_188 {
                        Ok(__zr_tmp_185) => {
                            __zr_tmp_185
                        },
                        Err(__zr_tmp_186) => {
                            ::std::panic::resume_unwind(__zr_tmp_186)
                        },
                    }
                }
            })) {
                Ok(__zr_tmp_194) => {
                    __zr_tmp_194
                },
                Err(__zr_tmp_195) => {
                    let mut e = crate::zr_rt::caught_error(__zr_tmp_195);
                    '__zr_blk_175: {
                        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                    }
                },
            }
        };
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_197: {
                    let mut __zr_pending_202: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                    let __zr_once_206 = crate::zr_rt::Once;
                    let mut __zr_result_207 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        ::std::mem::drop(__zr_once_206);
                        let __zr_defer_origin_198 = __zr_call_origin_37;
                        __zr_pending_202 = ::std::option::Option::Some((__zr_defer_origin_198,));
                        crate::zr_rt::fail(&("original").to_string());
                    }));
                    let __zr_failed_208 = __zr_result_207.is_err();
                    let mut __zr_cleanup_result_209: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                    if let ::std::option::Option::Some((mut __zr_deferred_199,)) = __zr_pending_202.take() {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_209, __zr_failed_208, || {
                            let mut __zr_deferred_199 = __zr_deferred_199;
                            let __zr_origin_210 = crate::zr_rt::Origin::enter(__zr_deferred_199);
                            crate::zr_rt::fail(&("secundario").to_string());
                        });
                    }
                    if let ::std::result::Result::Err(__zr_cleanup_failure_211) = __zr_cleanup_result_209 { crate::zr_rt::cleanup_failed(&mut __zr_result_207, __zr_cleanup_failure_211); }
                    match __zr_result_207 {
                        Ok(__zr_tmp_204) => {
                            __zr_tmp_204
                        },
                        Err(__zr_tmp_205) => {
                            ::std::panic::resume_unwind(__zr_tmp_205)
                        },
                    }
                }
            })) {
                Ok(__zr_tmp_212) => {
                    __zr_tmp_212
                },
                Err(__zr_tmp_213) => {
                    let mut e = crate::zr_rt::caught_error(__zr_tmp_213);
                    '__zr_blk_197: {
                        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                    }
                },
            }
        };
        {
            let mut __zr_selected_68 = false;
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                if true {
                    __zr_selected_68 = true;
                    crate::zr_rt::fail(&("rama").to_string());
                }
            })) {
                Ok(__zr_tmp_215) => {
                    __zr_tmp_215
                },
                Err(__zr_tmp_216) => {
                    if !__zr_selected_68 { ::std::panic::resume_unwind(__zr_tmp_216); }
                    let mut e = crate::zr_rt::caught_error(__zr_tmp_216);
                    println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                },
            }
        }
        match 1 {
            1 => {
                match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    {
                        crate::zr_rt::fail(&("switch").to_string());
                    }
                })) {
                    Ok(__zr_tmp_218) => {
                        __zr_tmp_218
                    },
                    Err(__zr_tmp_219) => {
                        let mut e = crate::zr_rt::caught_error(__zr_tmp_219);
                        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                    },
                }
            },
            _ => {
                match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    {
                        println!("no");
                    }
                })) {
                    Ok(__zr_tmp_221) => {
                        __zr_tmp_221
                    },
                    Err(__zr_tmp_222) => {
                        let mut e = crate::zr_rt::caught_error(__zr_tmp_222);
                        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                    },
                }
            },
        }
    }));
    let __zr_failed_227 = __zr_result_226.is_err();
    let mut __zr_cleanup_result_228: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some((mut __zr_deferred_40,)) = __zr_pending_44.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_228, __zr_failed_227, || {
            let mut __zr_deferred_40 = __zr_deferred_40;
            let __zr_origin_229 = crate::zr_rt::Origin::enter(__zr_deferred_40);
            println!("final {}", (*__zr_live_41));
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_230) = __zr_cleanup_result_228 { crate::zr_rt::cleanup_failed(&mut __zr_result_226, __zr_cleanup_failure_230); }
    match __zr_result_226 {
        Ok(__zr_tmp_223) => {
            __zr_tmp_223
        },
        Err(__zr_tmp_224) => {
            ::std::panic::resume_unwind(__zr_tmp_224)
        },
    }
}
