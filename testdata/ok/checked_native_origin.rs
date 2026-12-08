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
    let __zr_origin_0 = crate::zr_rt::Origin::enter(None);
    println!("{}", 1 / 0);
}

fn recursive(n: i32) -> i32 {
    let __zr_origin_1 = crate::zr_rt::Origin::enter(None);
    let mut __zr_live_4: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_5: crate::zr_rt::Live<Option<ZrError>> = crate::zr_rt::Live(::std::option::Option::None);
    enum __zr_actions_6<P0> {
        Action0(P0),
    }
    let mut __zr_pending_7: ::std::vec::Vec<__zr_actions_6<(Option<u64>,)>> = ::std::vec::Vec::new();
    enum __zr_flow_8<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    let __zr_once_19 = crate::zr_rt::Once;
    let mut __zr_result_20 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_8<(), i32> {
        ::std::mem::drop(__zr_once_19);
        __zr_flow_8::Value({
            let (__zr_tmp_9, __zr_tmp_10) = {
                let __zr_origin_11 = crate::zr_rt::origin();
                match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    let __zr_origin_13 = crate::zr_rt::Origin::enter(Some(__zr_origin_11));
                    '__zr_blk_14: {
                        if n == 0 {
                            let __zr_defer_origin_2 = Some(__zr_origin_11);
                            __zr_pending_7.push(__zr_actions_6::Action0((__zr_defer_origin_2,)));
                            break '__zr_blk_14 0;
                        }
                        break '__zr_blk_14 recursive(n - 1);
                    }
                })) {
                    Ok(__zr_tmp_15) => {
                        (Some(__zr_tmp_15), None)
                    },
                    Err(__zr_tmp_16) => {
                        if !crate::zr_rt::is_origin(__zr_tmp_16.as_ref(), __zr_origin_11) { ::std::panic::resume_unwind(__zr_tmp_16); }
                        (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_16.as_ref()) }))
                    },
                }
            };
            __zr_live_4.0 = ::std::option::Option::Some(__zr_tmp_9);
            __zr_live_5.0 = ::std::option::Option::Some(__zr_tmp_10);
            if ((*__zr_live_5)).is_some() {
                println!("no: recursión capturada");
            }
            return __zr_flow_8::Exit0(1);
        })
    }));
    let __zr_failed_21 = __zr_result_20.is_err();
    let mut __zr_cleanup_result_22: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    while let ::std::option::Option::Some(__zr_action_23) = __zr_pending_7.pop() {
        match __zr_action_23 {
            __zr_actions_6::Action0((mut __zr_deferred_3,)) => {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_22, __zr_failed_21, || {
                    let mut __zr_deferred_3 = __zr_deferred_3;
                    let __zr_origin_24 = crate::zr_rt::Origin::enter(__zr_deferred_3);
                    println!("{}", 1 / 0);
                });
            }
        }
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_25) = __zr_cleanup_result_22 { __zr_result_20 = ::std::result::Result::Err(__zr_cleanup_failure_25); }
    match __zr_result_20 {
        Ok(__zr_flow_8::Value(__zr_tmp_17)) => {
            unreachable!()
        },
        Ok(__zr_flow_8::Exit0(__zr_tmp_17)) => {
            return __zr_tmp_17;
        },
        Err(__zr_tmp_18) => {
            ::std::panic::resume_unwind(__zr_tmp_18)
        },
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_origin_26 = crate::zr_rt::Origin::enter(None);
    let (value, err) = {
        let __zr_origin_27 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_29 = crate::zr_rt::Origin::enter(Some(__zr_origin_27));
            '__zr_blk_30: {
                let mut __zr_pending_37: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                let mut __zr_pending_38: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                enum __zr_flow_39<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                let __zr_once_42 = crate::zr_rt::Once;
                let mut __zr_result_43 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_39<(), i32> {
                    ::std::mem::drop(__zr_once_42);
                    __zr_flow_39::Value({
                        let __zr_defer_origin_31 = Some(__zr_origin_27);
                        __zr_pending_37 = ::std::option::Option::Some((__zr_defer_origin_31,));
                        let __zr_defer_origin_33 = Some(__zr_origin_27);
                        __zr_pending_38 = ::std::option::Option::Some((__zr_defer_origin_33,));
                        return __zr_flow_39::Exit0(7);
                    })
                }));
                let __zr_failed_44 = __zr_result_43.is_err();
                let mut __zr_cleanup_result_45: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some((mut __zr_deferred_34,)) = __zr_pending_38.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_45, __zr_failed_44, || {
                        let mut __zr_deferred_34 = __zr_deferred_34;
                        let __zr_origin_46 = crate::zr_rt::Origin::enter(__zr_deferred_34);
                        println!("{}", 1 / 0);
                    });
                }
                if let ::std::option::Option::Some((mut __zr_deferred_32,)) = __zr_pending_37.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_45, __zr_failed_44, || {
                        let mut __zr_deferred_32 = __zr_deferred_32;
                        let __zr_origin_47 = crate::zr_rt::Origin::enter(__zr_deferred_32);
                        {
                            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                                '__zr_blk_49: {
                                    outside();
                                }
                            })) {
                                Ok(__zr_tmp_50) => {
                                    __zr_tmp_50
                                },
                                Err(__zr_tmp_51) => {
                                    let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_51.as_ref()) };
                                    '__zr_blk_49: {
                                        println!("rescate secundario");
                                    }
                                },
                            }
                        };
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_52) = __zr_cleanup_result_45 { __zr_result_43 = ::std::result::Result::Err(__zr_cleanup_failure_52); }
                match __zr_result_43 {
                    Ok(__zr_flow_39::Value(__zr_tmp_40)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_39::Exit0(__zr_tmp_40)) => {
                        break '__zr_blk_30 __zr_tmp_40;
                    },
                    Err(__zr_tmp_41) => {
                        ::std::panic::resume_unwind(__zr_tmp_41)
                    },
                }
            }
        })) {
            Ok(__zr_tmp_53) => {
                (Some(__zr_tmp_53), None)
            },
            Err(__zr_tmp_54) => {
                if !crate::zr_rt::is_origin(__zr_tmp_54.as_ref(), __zr_origin_27) { ::std::panic::resume_unwind(__zr_tmp_54); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_54.as_ref()) }))
            },
        }
    };
    println!("{}: {}", (value).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_56: {
                let (result, calledErr) = {
                    let __zr_origin_57 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_59 = crate::zr_rt::Origin::enter(Some(__zr_origin_57));
                        '__zr_blk_60: {
                            let mut __zr_pending_65: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                            enum __zr_flow_66<Value, Exit0> {
                                Value(Value),
                                Exit0(Exit0),
                            }
                            let __zr_once_69 = crate::zr_rt::Once;
                            let mut __zr_result_70 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_66<(), i32> {
                                ::std::mem::drop(__zr_once_69);
                                __zr_flow_66::Value({
                                    let __zr_defer_origin_61 = Some(__zr_origin_57);
                                    __zr_pending_65 = ::std::option::Option::Some((__zr_defer_origin_61,));
                                    outside();
                                    return __zr_flow_66::Exit0(1);
                                })
                            }));
                            let __zr_failed_71 = __zr_result_70.is_err();
                            let mut __zr_cleanup_result_72: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                            if let ::std::option::Option::Some((mut __zr_deferred_62,)) = __zr_pending_65.take() {
                                crate::zr_rt::cleanup(&mut __zr_cleanup_result_72, __zr_failed_71, || {
                                    let mut __zr_deferred_62 = __zr_deferred_62;
                                    let __zr_origin_73 = crate::zr_rt::Origin::enter(__zr_deferred_62);
                                    println!("{}", 1 / 0);
                                });
                            }
                            if let ::std::result::Result::Err(__zr_cleanup_failure_74) = __zr_cleanup_result_72 { __zr_result_70 = ::std::result::Result::Err(__zr_cleanup_failure_74); }
                            match __zr_result_70 {
                                Ok(__zr_flow_66::Value(__zr_tmp_67)) => {
                                    unreachable!()
                                },
                                Ok(__zr_flow_66::Exit0(__zr_tmp_67)) => {
                                    break '__zr_blk_60 __zr_tmp_67;
                                },
                                Err(__zr_tmp_68) => {
                                    ::std::panic::resume_unwind(__zr_tmp_68)
                                },
                            }
                        }
                    })) {
                        Ok(__zr_tmp_75) => {
                            (Some(__zr_tmp_75), None)
                        },
                        Err(__zr_tmp_76) => {
                            if !crate::zr_rt::is_origin(__zr_tmp_76.as_ref(), __zr_origin_57) { ::std::panic::resume_unwind(__zr_tmp_76); }
                            (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_76.as_ref()) }))
                        },
                    }
                };
                println!("no: llamada capturada");
            }
        })) {
            Ok(__zr_tmp_77) => {
                __zr_tmp_77
            },
            Err(__zr_tmp_78) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_78.as_ref()) };
                '__zr_blk_56: {
                    println!("llamada: {}", e);
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_80: {
                println!("{}", recursive(1));
            }
        })) {
            Ok(__zr_tmp_81) => {
                __zr_tmp_81
            },
            Err(__zr_tmp_82) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_82.as_ref()) };
                '__zr_blk_80: {
                    println!("recursión: {}", e);
                }
            },
        }
    };
    let (good, outerErr) = {
        let __zr_origin_83 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_85 = crate::zr_rt::Origin::enter(Some(__zr_origin_83));
            '__zr_blk_86: {
                let (nested, innerErr) = {
                    let __zr_origin_87 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_89 = crate::zr_rt::Origin::enter(Some(__zr_origin_87));
                        '__zr_blk_90: {
                            println!("{}", 1 / 0);
                            break '__zr_blk_90 1;
                        }
                    })) {
                        Ok(__zr_tmp_91) => {
                            (Some(__zr_tmp_91), None)
                        },
                        Err(__zr_tmp_92) => {
                            if !crate::zr_rt::is_origin(__zr_tmp_92.as_ref(), __zr_origin_87) { ::std::panic::resume_unwind(__zr_tmp_92); }
                            (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_92.as_ref()) }))
                        },
                    }
                };
                if (innerErr).is_some() {
                    println!("interior: {}", (innerErr).as_ref().unwrap());
                }
                break '__zr_blk_86 9;
            }
        })) {
            Ok(__zr_tmp_93) => {
                (Some(__zr_tmp_93), None)
            },
            Err(__zr_tmp_94) => {
                if !crate::zr_rt::is_origin(__zr_tmp_94.as_ref(), __zr_origin_83) { ::std::panic::resume_unwind(__zr_tmp_94); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_94.as_ref()) }))
            },
        }
    };
    if !(outerErr).is_some() {
        println!("{}", (good).unwrap() + 1);
    }
}
