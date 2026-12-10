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
    println!("{}", 1 / 0);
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
                    println!("{}", 1 / 0);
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
                let mut __zr_pending_40: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                let mut __zr_pending_41: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                enum __zr_flow_42<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                let __zr_once_45 = crate::zr_rt::Once;
                let mut __zr_result_46 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_42<(), i32> {
                    ::std::mem::drop(__zr_once_45);
                    __zr_flow_42::Value({
                        let __zr_defer_origin_34 = Some(__zr_origin_30);
                        __zr_pending_40 = ::std::option::Option::Some((__zr_defer_origin_34,));
                        let __zr_defer_origin_36 = Some(__zr_origin_30);
                        __zr_pending_41 = ::std::option::Option::Some((__zr_defer_origin_36,));
                        return __zr_flow_42::Exit0(7);
                    })
                }));
                let __zr_failed_47 = __zr_result_46.is_err();
                let mut __zr_cleanup_result_48: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some((mut __zr_deferred_37,)) = __zr_pending_41.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_48, __zr_failed_47, || {
                        let mut __zr_deferred_37 = __zr_deferred_37;
                        let __zr_origin_49 = crate::zr_rt::Origin::enter(__zr_deferred_37);
                        println!("{}", 1 / 0);
                    });
                }
                if let ::std::option::Option::Some((mut __zr_deferred_35,)) = __zr_pending_40.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_48, __zr_failed_47, || {
                        let mut __zr_deferred_35 = __zr_deferred_35;
                        let __zr_origin_50 = crate::zr_rt::Origin::enter(__zr_deferred_35);
                        {
                            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                                '__zr_blk_52: {
                                    outside();
                                }
                            })) {
                                Ok(__zr_tmp_53) => {
                                    __zr_tmp_53
                                },
                                Err(__zr_tmp_54) => {
                                    let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_54.as_ref()) };
                                    '__zr_blk_52: {
                                        println!("rescate secundario");
                                    }
                                },
                            }
                        };
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_55) = __zr_cleanup_result_48 { __zr_result_46 = ::std::result::Result::Err(__zr_cleanup_failure_55); }
                match __zr_result_46 {
                    Ok(__zr_flow_42::Value(__zr_tmp_43)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_42::Exit0(__zr_tmp_43)) => {
                        break '__zr_blk_33 __zr_tmp_43;
                    },
                    Err(__zr_tmp_44) => {
                        ::std::panic::resume_unwind(__zr_tmp_44)
                    },
                }
            }
        })) {
            Ok(__zr_tmp_56) => {
                (Some(__zr_tmp_56), None)
            },
            Err(__zr_tmp_57) => {
                if !crate::zr_rt::is_origin(__zr_tmp_57.as_ref(), __zr_origin_30) { ::std::panic::resume_unwind(__zr_tmp_57); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_57.as_ref()) }))
            },
        }
    };
    println!("{}: {}", (value).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_59: {
                let (result, calledErr) = {
                    let __zr_origin_60 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_62 = crate::zr_rt::Origin::enter(Some(__zr_origin_60));
                        '__zr_blk_63: {
                            let mut __zr_pending_68: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                            enum __zr_flow_69<Value, Exit0> {
                                Value(Value),
                                Exit0(Exit0),
                            }
                            let __zr_once_72 = crate::zr_rt::Once;
                            let mut __zr_result_73 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_69<(), i32> {
                                ::std::mem::drop(__zr_once_72);
                                __zr_flow_69::Value({
                                    let __zr_defer_origin_64 = Some(__zr_origin_60);
                                    __zr_pending_68 = ::std::option::Option::Some((__zr_defer_origin_64,));
                                    outside();
                                    return __zr_flow_69::Exit0(1);
                                })
                            }));
                            let __zr_failed_74 = __zr_result_73.is_err();
                            let mut __zr_cleanup_result_75: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                            if let ::std::option::Option::Some((mut __zr_deferred_65,)) = __zr_pending_68.take() {
                                crate::zr_rt::cleanup(&mut __zr_cleanup_result_75, __zr_failed_74, || {
                                    let mut __zr_deferred_65 = __zr_deferred_65;
                                    let __zr_origin_76 = crate::zr_rt::Origin::enter(__zr_deferred_65);
                                    println!("{}", 1 / 0);
                                });
                            }
                            if let ::std::result::Result::Err(__zr_cleanup_failure_77) = __zr_cleanup_result_75 { __zr_result_73 = ::std::result::Result::Err(__zr_cleanup_failure_77); }
                            match __zr_result_73 {
                                Ok(__zr_flow_69::Value(__zr_tmp_70)) => {
                                    unreachable!()
                                },
                                Ok(__zr_flow_69::Exit0(__zr_tmp_70)) => {
                                    break '__zr_blk_63 __zr_tmp_70;
                                },
                                Err(__zr_tmp_71) => {
                                    ::std::panic::resume_unwind(__zr_tmp_71)
                                },
                            }
                        }
                    })) {
                        Ok(__zr_tmp_78) => {
                            (Some(__zr_tmp_78), None)
                        },
                        Err(__zr_tmp_79) => {
                            if !crate::zr_rt::is_origin(__zr_tmp_79.as_ref(), __zr_origin_60) { ::std::panic::resume_unwind(__zr_tmp_79); }
                            (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_79.as_ref()) }))
                        },
                    }
                };
                println!("no: llamada capturada");
            }
        })) {
            Ok(__zr_tmp_80) => {
                __zr_tmp_80
            },
            Err(__zr_tmp_81) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_81.as_ref()) };
                '__zr_blk_59: {
                    println!("llamada: {}", e);
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_83: {
                println!("{}", recursive(1));
            }
        })) {
            Ok(__zr_tmp_84) => {
                __zr_tmp_84
            },
            Err(__zr_tmp_85) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_85.as_ref()) };
                '__zr_blk_83: {
                    println!("recursión: {}", e);
                }
            },
        }
    };
    let (good, outerErr) = {
        let __zr_origin_86 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_88 = crate::zr_rt::Origin::enter(Some(__zr_origin_86));
            '__zr_blk_89: {
                let (nested, innerErr) = {
                    let __zr_origin_90 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_92 = crate::zr_rt::Origin::enter(Some(__zr_origin_90));
                        '__zr_blk_93: {
                            println!("{}", 1 / 0);
                            break '__zr_blk_93 1;
                        }
                    })) {
                        Ok(__zr_tmp_94) => {
                            (Some(__zr_tmp_94), None)
                        },
                        Err(__zr_tmp_95) => {
                            if !crate::zr_rt::is_origin(__zr_tmp_95.as_ref(), __zr_origin_90) { ::std::panic::resume_unwind(__zr_tmp_95); }
                            (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_95.as_ref()) }))
                        },
                    }
                };
                if (innerErr).is_some() {
                    println!("interior: {}", (innerErr).as_ref().unwrap());
                }
                break '__zr_blk_89 9;
            }
        })) {
            Ok(__zr_tmp_96) => {
                (Some(__zr_tmp_96), None)
            },
            Err(__zr_tmp_97) => {
                if !crate::zr_rt::is_origin(__zr_tmp_97.as_ref(), __zr_origin_86) { ::std::panic::resume_unwind(__zr_tmp_97); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_97.as_ref()) }))
            },
        }
    };
    if !(outerErr).is_some() {
        println!("{}", (good).unwrap() + 1);
    }
}
