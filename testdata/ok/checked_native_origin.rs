#![forbid(unsafe_code)]
// Generado por zer desde checked_native_origin.zr. No editar.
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
        PANIC_ORIGIN.with(|p| p.get()) == Some(origin)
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
    enum __zr_actions_8<P0> {
        Action0(P0),
    }
    let mut __zr_pending_9: ::std::vec::Vec<__zr_actions_8<(Option<u64>,)>> = ::std::vec::Vec::new();
    enum __zr_flow_10<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    let __zr_once_21 = crate::zr_rt::Once;
    let mut __zr_result_22 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_10<(), i32> {
        ::std::mem::drop(__zr_once_21);
        __zr_flow_10::Value({
            let (__zr_tmp_11, __zr_tmp_12) = {
                let __zr_origin_13 = crate::zr_rt::origin();
                match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    let __zr_origin_15 = crate::zr_rt::Origin::enter(Some(__zr_origin_13));
                    '__zr_blk_16: {
                        if n == 0 {
                            let __zr_defer_origin_4 = Some(__zr_origin_13);
                            __zr_pending_9.push(__zr_actions_8::Action0((__zr_defer_origin_4,)));
                            break '__zr_blk_16 0;
                        }
                        break '__zr_blk_16 recursive(n - 1);
                    }
                })) {
                    Ok(__zr_tmp_17) => {
                        (Some(__zr_tmp_17), None)
                    },
                    Err(__zr_tmp_18) => {
                        if !crate::zr_rt::is_origin(__zr_tmp_18.as_ref(), __zr_origin_13) { ::std::panic::resume_unwind(__zr_tmp_18); }
                        (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_18.as_ref()) }))
                    },
                }
            };
            __zr_live_6.0 = ::std::option::Option::Some(__zr_tmp_11);
            __zr_live_7.0 = ::std::option::Option::Some(__zr_tmp_12);
            if ((*__zr_live_7)).is_some() {
                println!("no: recursión capturada");
            }
            return __zr_flow_10::Exit0(1);
        })
    }));
    let __zr_failed_23 = __zr_result_22.is_err();
    let mut __zr_cleanup_result_24: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    while let ::std::option::Option::Some(__zr_action_25) = __zr_pending_9.pop() {
        match __zr_action_25 {
            __zr_actions_8::Action0((mut __zr_deferred_5,)) => {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_24, __zr_failed_23, || {
                    let mut __zr_deferred_5 = __zr_deferred_5;
                    let __zr_origin_26 = crate::zr_rt::Origin::enter(__zr_deferred_5);
                    let divisor: i32 = 0;
                    println!("{}", 1 / divisor);
                });
            }
        }
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_27) = __zr_cleanup_result_24 { __zr_result_22 = ::std::result::Result::Err(__zr_cleanup_failure_27); }
    match __zr_result_22 {
        Ok(__zr_flow_10::Value(__zr_tmp_19)) => {
            unreachable!()
        },
        Ok(__zr_flow_10::Exit0(__zr_tmp_19)) => {
            return __zr_tmp_19;
        },
        Err(__zr_tmp_20) => {
            ::std::panic::resume_unwind(__zr_tmp_20)
        },
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_call_origin_28 = crate::zr_rt::arrow_origin();
    let __zr_origin_29 = crate::zr_rt::Origin::enter(__zr_call_origin_28);
    let (value, err) = {
        let __zr_origin_30 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_32 = crate::zr_rt::Origin::enter(Some(__zr_origin_30));
            '__zr_blk_33: {
                let mut __zr_live_38: crate::zr_rt::Live<i32> = crate::zr_rt::Live(::std::option::Option::None);
                let mut __zr_pending_41: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                let mut __zr_pending_42: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                enum __zr_flow_43<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                let __zr_once_46 = crate::zr_rt::Once;
                let mut __zr_result_47 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_43<(), i32> {
                    ::std::mem::drop(__zr_once_46);
                    __zr_flow_43::Value({
                        let __zr_defer_origin_34 = Some(__zr_origin_30);
                        __zr_pending_41 = ::std::option::Option::Some((__zr_defer_origin_34,));
                        __zr_live_38.0 = ::std::option::Option::Some(0);
                        let __zr_defer_origin_36 = Some(__zr_origin_30);
                        __zr_pending_42 = ::std::option::Option::Some((__zr_defer_origin_36,));
                        return __zr_flow_43::Exit0(7);
                    })
                }));
                let __zr_failed_48 = __zr_result_47.is_err();
                let mut __zr_cleanup_result_49: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some((mut __zr_deferred_37,)) = __zr_pending_42.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_49, __zr_failed_48, || {
                        let mut __zr_deferred_37 = __zr_deferred_37;
                        let __zr_origin_50 = crate::zr_rt::Origin::enter(__zr_deferred_37);
                        println!("{}", 1 / (*__zr_live_38));
                    });
                }
                if let ::std::option::Option::Some((mut __zr_deferred_35,)) = __zr_pending_41.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_49, __zr_failed_48, || {
                        let mut __zr_deferred_35 = __zr_deferred_35;
                        let __zr_origin_51 = crate::zr_rt::Origin::enter(__zr_deferred_35);
                        {
                            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                                '__zr_blk_53: {
                                    outside();
                                }
                            })) {
                                Ok(__zr_tmp_54) => {
                                    __zr_tmp_54
                                },
                                Err(__zr_tmp_55) => {
                                    let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_55.as_ref()) };
                                    '__zr_blk_53: {
                                        println!("rescate secundario");
                                    }
                                },
                            }
                        };
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_56) = __zr_cleanup_result_49 { __zr_result_47 = ::std::result::Result::Err(__zr_cleanup_failure_56); }
                match __zr_result_47 {
                    Ok(__zr_flow_43::Value(__zr_tmp_44)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_43::Exit0(__zr_tmp_44)) => {
                        break '__zr_blk_33 __zr_tmp_44;
                    },
                    Err(__zr_tmp_45) => {
                        ::std::panic::resume_unwind(__zr_tmp_45)
                    },
                }
            }
        })) {
            Ok(__zr_tmp_57) => {
                (Some(__zr_tmp_57), None)
            },
            Err(__zr_tmp_58) => {
                if !crate::zr_rt::is_origin(__zr_tmp_58.as_ref(), __zr_origin_30) { ::std::panic::resume_unwind(__zr_tmp_58); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_58.as_ref()) }))
            },
        }
    };
    println!("{}: {}", (value).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_60: {
                let (result, calledErr) = {
                    let __zr_origin_61 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_63 = crate::zr_rt::Origin::enter(Some(__zr_origin_61));
                        '__zr_blk_64: {
                            let mut __zr_live_67: crate::zr_rt::Live<i32> = crate::zr_rt::Live(::std::option::Option::None);
                            let mut __zr_pending_70: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                            enum __zr_flow_71<Value, Exit0> {
                                Value(Value),
                                Exit0(Exit0),
                            }
                            let __zr_once_74 = crate::zr_rt::Once;
                            let mut __zr_result_75 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_71<(), i32> {
                                ::std::mem::drop(__zr_once_74);
                                __zr_flow_71::Value({
                                    __zr_live_67.0 = ::std::option::Option::Some(0);
                                    let __zr_defer_origin_65 = Some(__zr_origin_61);
                                    __zr_pending_70 = ::std::option::Option::Some((__zr_defer_origin_65,));
                                    outside();
                                    return __zr_flow_71::Exit0(1);
                                })
                            }));
                            let __zr_failed_76 = __zr_result_75.is_err();
                            let mut __zr_cleanup_result_77: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                            if let ::std::option::Option::Some((mut __zr_deferred_66,)) = __zr_pending_70.take() {
                                crate::zr_rt::cleanup(&mut __zr_cleanup_result_77, __zr_failed_76, || {
                                    let mut __zr_deferred_66 = __zr_deferred_66;
                                    let __zr_origin_78 = crate::zr_rt::Origin::enter(__zr_deferred_66);
                                    println!("{}", 1 / (*__zr_live_67));
                                });
                            }
                            if let ::std::result::Result::Err(__zr_cleanup_failure_79) = __zr_cleanup_result_77 { __zr_result_75 = ::std::result::Result::Err(__zr_cleanup_failure_79); }
                            match __zr_result_75 {
                                Ok(__zr_flow_71::Value(__zr_tmp_72)) => {
                                    unreachable!()
                                },
                                Ok(__zr_flow_71::Exit0(__zr_tmp_72)) => {
                                    break '__zr_blk_64 __zr_tmp_72;
                                },
                                Err(__zr_tmp_73) => {
                                    ::std::panic::resume_unwind(__zr_tmp_73)
                                },
                            }
                        }
                    })) {
                        Ok(__zr_tmp_80) => {
                            (Some(__zr_tmp_80), None)
                        },
                        Err(__zr_tmp_81) => {
                            if !crate::zr_rt::is_origin(__zr_tmp_81.as_ref(), __zr_origin_61) { ::std::panic::resume_unwind(__zr_tmp_81); }
                            (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_81.as_ref()) }))
                        },
                    }
                };
                println!("no: llamada capturada");
            }
        })) {
            Ok(__zr_tmp_82) => {
                __zr_tmp_82
            },
            Err(__zr_tmp_83) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_83.as_ref()) };
                '__zr_blk_60: {
                    println!("llamada: {}", e);
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_85: {
                println!("{}", recursive(1));
            }
        })) {
            Ok(__zr_tmp_86) => {
                __zr_tmp_86
            },
            Err(__zr_tmp_87) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_87.as_ref()) };
                '__zr_blk_85: {
                    println!("recursión: {}", e);
                }
            },
        }
    };
    let (good, outerErr) = {
        let __zr_origin_88 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_90 = crate::zr_rt::Origin::enter(Some(__zr_origin_88));
            '__zr_blk_91: {
                let (nested, innerErr) = {
                    let __zr_origin_92 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_94 = crate::zr_rt::Origin::enter(Some(__zr_origin_92));
                        '__zr_blk_95: {
                            let divisor: i32 = 0;
                            println!("{}", 1 / divisor);
                            break '__zr_blk_95 1;
                        }
                    })) {
                        Ok(__zr_tmp_96) => {
                            (Some(__zr_tmp_96), None)
                        },
                        Err(__zr_tmp_97) => {
                            if !crate::zr_rt::is_origin(__zr_tmp_97.as_ref(), __zr_origin_92) { ::std::panic::resume_unwind(__zr_tmp_97); }
                            (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_97.as_ref()) }))
                        },
                    }
                };
                if (innerErr).is_some() {
                    println!("interior: {}", (innerErr).as_ref().unwrap());
                }
                break '__zr_blk_91 9;
            }
        })) {
            Ok(__zr_tmp_98) => {
                (Some(__zr_tmp_98), None)
            },
            Err(__zr_tmp_99) => {
                if !crate::zr_rt::is_origin(__zr_tmp_99.as_ref(), __zr_origin_88) { ::std::panic::resume_unwind(__zr_tmp_99); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_99.as_ref()) }))
            },
        }
    };
    if !(outerErr).is_some() {
        println!("{}", (good).unwrap() + 1);
    }
}
