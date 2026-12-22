#![forbid(unsafe_code)]
// Generado por zer desde checked_native_origin.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

pub(crate) trait ZrErrorTrait: 'static {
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

fn outside() {
    let __zr_call_origin_0 = crate::zr_rt::arrow_origin();
    let __zr_origin_1 = crate::zr_rt::Origin::enter(__zr_call_origin_0);
    let divisor: i32 = 0;
    println!("{}", 1 / divisor);
}

fn recursive(n: i32) -> i32 {
    let __zr_call_origin_2 = crate::zr_rt::arrow_origin();
    let __zr_origin_3 = crate::zr_rt::Origin::enter(__zr_call_origin_2);
    let mut __zr_live_6: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_7: crate::zr_rt::Live<Option<ZrError>> = crate::zr_rt::Live(::std::option::Option::None);
    enum __zr_actions_8<P0, P1, P2> {
        Action0(P0),
        Action1(P1),
        Action2(P2),
    }
    let mut __zr_pending_9: ::std::vec::Vec<__zr_actions_8<(Option<u64>,), (), ()>> = ::std::vec::Vec::new();
    enum __zr_flow_10<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    let __zr_once_23 = crate::zr_rt::Once;
    let mut __zr_result_24 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_10<(), i32> {
        ::std::mem::drop(__zr_once_23);
        __zr_flow_10::Value({
            let (__zr_tmp_11, __zr_tmp_12) = (match {
                let __zr_origin_13 = crate::zr_rt::origin();
                match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    let __zr_origin_15 = crate::zr_rt::Origin::enter(Some(__zr_origin_13));
                    '__zr_blk_16: {
                        if n == 0 {
                            let __zr_defer_origin_4 = Some(__zr_origin_13);
                            __zr_pending_9.push(__zr_actions_8::Action0((__zr_defer_origin_4,)));
                            break '__zr_blk_16 0;
                        }
                        break '__zr_blk_16 recursive(i32::checked_sub(n, 1).expect("attempt to calculate with overflow"));
                    }
                })) {
                    Ok(__zr_tmp_17) => {
                        ::std::result::Result::Ok(__zr_tmp_17)
                    },
                    Err(__zr_tmp_18) => {
                        if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_18.as_ref(), __zr_origin_13) { ::std::panic::resume_unwind(__zr_tmp_18); }
                        ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_18))
                    },
                }
            } { ::std::result::Result::Ok(__zr_value_19) => (Some(__zr_value_19), None), ::std::result::Result::Err(__zr_error_20) => (None, Some(__zr_error_20)) });
            __zr_live_6.0 = ::std::option::Option::Some(__zr_tmp_11);
            __zr_live_7.0 = ::std::option::Option::Some(__zr_tmp_12);
            __zr_pending_9.push(__zr_actions_8::Action1(()));
            __zr_pending_9.push(__zr_actions_8::Action2(()));
            if ((*__zr_live_7)).is_some() {
                println!("no: recursión capturada");
            }
            return __zr_flow_10::Exit0(1);
        })
    }));
    let __zr_failed_25 = __zr_result_24.is_err();
    let mut __zr_cleanup_result_26: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    while let ::std::option::Option::Some(__zr_action_27) = __zr_pending_9.pop() {
        match __zr_action_27 {
            __zr_actions_8::Action0((mut __zr_deferred_5,)) => {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_26, __zr_failed_25, || {
                    let mut __zr_deferred_5 = __zr_deferred_5;
                    let __zr_origin_28 = crate::zr_rt::Origin::enter(__zr_deferred_5);
                    let __zr_origin_29 = __zr_deferred_5.unwrap();
                    let divisor: i32 = 0;
                    println!("{}", 1 / divisor);
                });
            }
            __zr_actions_8::Action1(()) => {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_26, __zr_failed_25, || ::std::mem::drop(__zr_live_6.0.take()));
            }
            __zr_actions_8::Action2(()) => {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_26, __zr_failed_25, || ::std::mem::drop(__zr_live_7.0.take()));
            }
        }
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_30) = __zr_cleanup_result_26 { crate::zr_rt::cleanup_failed(&mut __zr_result_24, __zr_cleanup_failure_30); }
    match __zr_result_24 {
        Ok(__zr_flow_10::Value(__zr_tmp_21)) => {
            unreachable!()
        },
        Ok(__zr_flow_10::Exit0(__zr_tmp_21)) => {
            return __zr_tmp_21;
        },
        Err(__zr_tmp_22) => {
            ::std::panic::resume_unwind(__zr_tmp_22)
        },
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_call_origin_31 = crate::zr_rt::arrow_origin();
    let __zr_origin_32 = crate::zr_rt::Origin::enter(__zr_call_origin_31);
    let (value, err) = (match {
        let __zr_origin_33 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_35 = crate::zr_rt::Origin::enter(Some(__zr_origin_33));
            '__zr_blk_36: {
                let mut __zr_live_41: crate::zr_rt::Live<i32> = crate::zr_rt::Live(::std::option::Option::None);
                let mut __zr_pending_44: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                let mut __zr_pending_45: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                enum __zr_flow_46<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                let __zr_once_49 = crate::zr_rt::Once;
                let mut __zr_result_50 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_46<(), i32> {
                    ::std::mem::drop(__zr_once_49);
                    __zr_flow_46::Value({
                        let __zr_defer_origin_37 = Some(__zr_origin_33);
                        __zr_pending_44 = ::std::option::Option::Some((__zr_defer_origin_37,));
                        __zr_live_41.0 = ::std::option::Option::Some(0);
                        let __zr_defer_origin_39 = Some(__zr_origin_33);
                        __zr_pending_45 = ::std::option::Option::Some((__zr_defer_origin_39,));
                        return __zr_flow_46::Exit0(7);
                    })
                }));
                let __zr_failed_51 = __zr_result_50.is_err();
                let mut __zr_cleanup_result_52: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some((mut __zr_deferred_40,)) = __zr_pending_45.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_52, __zr_failed_51, || {
                        let mut __zr_deferred_40 = __zr_deferred_40;
                        let __zr_origin_53 = crate::zr_rt::Origin::enter(__zr_deferred_40);
                        let __zr_origin_54 = __zr_deferred_40.unwrap();
                        println!("{}", 1 / (*__zr_live_41));
                    });
                }
                if let ::std::option::Option::Some((mut __zr_deferred_38,)) = __zr_pending_44.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_52, __zr_failed_51, || {
                        let mut __zr_deferred_38 = __zr_deferred_38;
                        let __zr_origin_55 = crate::zr_rt::Origin::enter(__zr_deferred_38);
                        let __zr_origin_56 = __zr_deferred_38.unwrap();
                        {
                            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                                '__zr_blk_58: {
                                    outside();
                                }
                            })) {
                                Ok(__zr_tmp_59) => {
                                    __zr_tmp_59
                                },
                                Err(__zr_tmp_60) => {
                                    let mut e = crate::zr_rt::caught_error(__zr_tmp_60);
                                    '__zr_blk_58: {
                                        println!("rescate secundario");
                                    }
                                },
                            }
                        };
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_61) = __zr_cleanup_result_52 { crate::zr_rt::cleanup_failed(&mut __zr_result_50, __zr_cleanup_failure_61); }
                match __zr_result_50 {
                    Ok(__zr_flow_46::Value(__zr_tmp_47)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_46::Exit0(__zr_tmp_47)) => {
                        break '__zr_blk_36 __zr_tmp_47;
                    },
                    Err(__zr_tmp_48) => {
                        ::std::panic::resume_unwind(__zr_tmp_48)
                    },
                }
            }
        })) {
            Ok(__zr_tmp_62) => {
                ::std::result::Result::Ok(__zr_tmp_62)
            },
            Err(__zr_tmp_63) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_63.as_ref(), __zr_origin_33) { ::std::panic::resume_unwind(__zr_tmp_63); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_63))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_64) => (Some(__zr_value_64), None), ::std::result::Result::Err(__zr_error_65) => (None, Some(__zr_error_65)) });
    println!("{}: {}", (value).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_67: {
                let (result, calledErr) = (match {
                    let __zr_origin_68 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_70 = crate::zr_rt::Origin::enter(Some(__zr_origin_68));
                        '__zr_blk_71: {
                            let mut __zr_live_74: crate::zr_rt::Live<i32> = crate::zr_rt::Live(::std::option::Option::None);
                            let mut __zr_pending_77: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                            enum __zr_flow_78<Value, Exit0> {
                                Value(Value),
                                Exit0(Exit0),
                            }
                            let __zr_once_81 = crate::zr_rt::Once;
                            let mut __zr_result_82 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_78<(), i32> {
                                ::std::mem::drop(__zr_once_81);
                                __zr_flow_78::Value({
                                    __zr_live_74.0 = ::std::option::Option::Some(0);
                                    let __zr_defer_origin_72 = Some(__zr_origin_68);
                                    __zr_pending_77 = ::std::option::Option::Some((__zr_defer_origin_72,));
                                    outside();
                                    return __zr_flow_78::Exit0(1);
                                })
                            }));
                            let __zr_failed_83 = __zr_result_82.is_err();
                            let mut __zr_cleanup_result_84: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                            if let ::std::option::Option::Some((mut __zr_deferred_73,)) = __zr_pending_77.take() {
                                crate::zr_rt::cleanup(&mut __zr_cleanup_result_84, __zr_failed_83, || {
                                    let mut __zr_deferred_73 = __zr_deferred_73;
                                    let __zr_origin_85 = crate::zr_rt::Origin::enter(__zr_deferred_73);
                                    let __zr_origin_86 = __zr_deferred_73.unwrap();
                                    println!("{}", 1 / (*__zr_live_74));
                                });
                            }
                            if let ::std::result::Result::Err(__zr_cleanup_failure_87) = __zr_cleanup_result_84 { crate::zr_rt::cleanup_failed(&mut __zr_result_82, __zr_cleanup_failure_87); }
                            match __zr_result_82 {
                                Ok(__zr_flow_78::Value(__zr_tmp_79)) => {
                                    unreachable!()
                                },
                                Ok(__zr_flow_78::Exit0(__zr_tmp_79)) => {
                                    break '__zr_blk_71 __zr_tmp_79;
                                },
                                Err(__zr_tmp_80) => {
                                    ::std::panic::resume_unwind(__zr_tmp_80)
                                },
                            }
                        }
                    })) {
                        Ok(__zr_tmp_88) => {
                            ::std::result::Result::Ok(__zr_tmp_88)
                        },
                        Err(__zr_tmp_89) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_89.as_ref(), __zr_origin_68) { ::std::panic::resume_unwind(__zr_tmp_89); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_89))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_90) => (Some(__zr_value_90), None), ::std::result::Result::Err(__zr_error_91) => (None, Some(__zr_error_91)) });
                println!("defer: {}", (calledErr).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
            }
        })) {
            Ok(__zr_tmp_92) => {
                __zr_tmp_92
            },
            Err(__zr_tmp_93) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_93);
                '__zr_blk_67: {
                    println!("llamada: {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_95: {
                println!("{}", recursive(1));
            }
        })) {
            Ok(__zr_tmp_96) => {
                __zr_tmp_96
            },
            Err(__zr_tmp_97) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_97);
                '__zr_blk_95: {
                    println!("recursión: {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
    let (good, outerErr) = (match {
        let __zr_origin_98 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_100 = crate::zr_rt::Origin::enter(Some(__zr_origin_98));
            '__zr_blk_101: {
                let (nested, innerErr) = (match {
                    let __zr_origin_102 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_104 = crate::zr_rt::Origin::enter(Some(__zr_origin_102));
                        '__zr_blk_105: {
                            let divisor: i32 = 0;
                            println!("{}", 1 / divisor);
                            break '__zr_blk_105 1;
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
                if (innerErr).is_some() {
                    println!("interior: {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((innerErr).as_ref().unwrap())));
                }
                break '__zr_blk_101 9;
            }
        })) {
            Ok(__zr_tmp_110) => {
                ::std::result::Result::Ok(__zr_tmp_110)
            },
            Err(__zr_tmp_111) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_111.as_ref(), __zr_origin_98) { ::std::panic::resume_unwind(__zr_tmp_111); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_111))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_112) => (Some(__zr_value_112), None), ::std::result::Result::Err(__zr_error_113) => (None, Some(__zr_error_113)) });
    if !(outerErr).is_some() {
        println!("{}", (good).unwrap() + 1);
    }
}
