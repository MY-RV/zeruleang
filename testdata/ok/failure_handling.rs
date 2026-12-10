#![forbid(unsafe_code)]
// Generado por zer desde failure_handling.zr. No editar.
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

fn risky() -> i32 {
    let __zr_call_origin_0 = crate::zr_rt::arrow_origin();
    let __zr_origin_1 = crate::zr_rt::Origin::enter(__zr_call_origin_0);
    crate::zr_rt::fail(&(ZrError { msg: ("falló").to_string() }).to_string(), __zr_call_origin_0);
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
            crate::zr_rt::fail(&("función").to_string(), __zr_call_origin_4);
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
        if let ::std::result::Result::Err(__zr_cleanup_failure_20) = __zr_cleanup_result_18 { __zr_result_16 = ::std::result::Result::Err(__zr_cleanup_failure_20); }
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
            let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_22.as_ref()) };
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
                    println!("limpieza handler: {}", e);
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_36) = __zr_cleanup_result_34 { __zr_result_32 = ::std::result::Result::Err(__zr_cleanup_failure_36); }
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
    let mut __zr_live_42: crate::zr_rt::Live<i32> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_43: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_44: crate::zr_rt::Live<Option<ZrError>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_45: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_46: crate::zr_rt::Live<Option<ZrError>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_47: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_48: crate::zr_rt::Live<Option<ZrError>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_49: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_50: crate::zr_rt::Live<Option<ZrError>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_pending_53: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
    let __zr_once_228 = crate::zr_rt::Once;
    let mut __zr_result_229 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
        ::std::mem::drop(__zr_once_228);
        println!("{}", rescued());
        __zr_live_41.0 = ::std::option::Option::Some(1);
        let __zr_defer_origin_39 = __zr_call_origin_37;
        __zr_pending_53 = ::std::option::Option::Some((__zr_defer_origin_39,));
        __zr_live_41.0 = ::std::option::Option::Some(2);
        __zr_live_42.0 = ::std::option::Option::Some({
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_56: {
                    let mut __zr_pending_61: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                    enum __zr_flow_62<Value, Exit0> {
                        Value(Value),
                        Exit0(Exit0),
                    }
                    let __zr_once_65 = crate::zr_rt::Once;
                    let mut __zr_result_66 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_62<(), i32> {
                        ::std::mem::drop(__zr_once_65);
                        __zr_flow_62::Value({
                            let __zr_defer_origin_57 = __zr_call_origin_37;
                            __zr_pending_61 = ::std::option::Option::Some((__zr_defer_origin_57,));
                            return __zr_flow_62::Exit0(risky());
                        })
                    }));
                    let __zr_failed_67 = __zr_result_66.is_err();
                    let mut __zr_cleanup_result_68: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                    if let ::std::option::Option::Some((mut __zr_deferred_58,)) = __zr_pending_61.take() {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_68, __zr_failed_67, || {
                            let mut __zr_deferred_58 = __zr_deferred_58;
                            let __zr_origin_69 = crate::zr_rt::Origin::enter(__zr_deferred_58);
                            println!("limpiar");
                        });
                    }
                    if let ::std::result::Result::Err(__zr_cleanup_failure_70) = __zr_cleanup_result_68 { __zr_result_66 = ::std::result::Result::Err(__zr_cleanup_failure_70); }
                    match __zr_result_66 {
                        Ok(__zr_flow_62::Value(__zr_tmp_63)) => {
                            unreachable!()
                        },
                        Ok(__zr_flow_62::Exit0(__zr_tmp_63)) => {
                            break '__zr_blk_56 __zr_tmp_63;
                        },
                        Err(__zr_tmp_64) => {
                            ::std::panic::resume_unwind(__zr_tmp_64)
                        },
                    }
                }
            })) {
                Ok(__zr_tmp_71) => {
                    __zr_tmp_71
                },
                Err(__zr_tmp_72) => {
                    let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_72.as_ref()) };
                    '__zr_blk_56: {
                        println!("{}", e);
                        break '__zr_blk_56 5;
                    }
                },
            }
        });
        println!("{}", (*__zr_live_42));
        let (__zr_tmp_73, __zr_tmp_74) = {
            let __zr_origin_75 = crate::zr_rt::origin();
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                let __zr_origin_77 = crate::zr_rt::Origin::enter(Some(__zr_origin_75));
                '__zr_blk_78: {
                    break '__zr_blk_78 3 * 4;
                }
            })) {
                Ok(__zr_tmp_79) => {
                    (Some(__zr_tmp_79), None)
                },
                Err(__zr_tmp_80) => {
                    if !crate::zr_rt::is_origin(__zr_tmp_80.as_ref(), __zr_origin_75) { ::std::panic::resume_unwind(__zr_tmp_80); }
                    (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_80.as_ref()) }))
                },
            }
        };
        __zr_live_43.0 = ::std::option::Option::Some(__zr_tmp_73);
        __zr_live_44.0 = ::std::option::Option::Some(__zr_tmp_74);
        if !((*__zr_live_44)).is_some() {
            println!("{}", ((*__zr_live_43)).unwrap() + 1);
        }
        let (__zr_tmp_81, __zr_tmp_82) = {
            let __zr_origin_83 = crate::zr_rt::origin();
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                let __zr_origin_85 = crate::zr_rt::Origin::enter(Some(__zr_origin_83));
                '__zr_blk_86: {
                    let max: i32 = 2147483647;
                    break '__zr_blk_86 max + 1;
                }
            })) {
                Ok(__zr_tmp_87) => {
                    (Some(__zr_tmp_87), None)
                },
                Err(__zr_tmp_88) => {
                    if !crate::zr_rt::is_origin(__zr_tmp_88.as_ref(), __zr_origin_83) { ::std::panic::resume_unwind(__zr_tmp_88); }
                    (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_88.as_ref()) }))
                },
            }
        };
        __zr_live_45.0 = ::std::option::Option::Some(__zr_tmp_81);
        __zr_live_46.0 = ::std::option::Option::Some(__zr_tmp_82);
        println!("{}: {}", ((*__zr_live_45)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), ((*__zr_live_46)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        let (__zr_tmp_89, __zr_tmp_90) = {
            let __zr_origin_91 = crate::zr_rt::origin();
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                let __zr_origin_93 = crate::zr_rt::Origin::enter(Some(__zr_origin_91));
                '__zr_blk_94: {
                    let zero: i32 = 0;
                    break '__zr_blk_94 10 / zero;
                }
            })) {
                Ok(__zr_tmp_95) => {
                    (Some(__zr_tmp_95), None)
                },
                Err(__zr_tmp_96) => {
                    if !crate::zr_rt::is_origin(__zr_tmp_96.as_ref(), __zr_origin_91) { ::std::panic::resume_unwind(__zr_tmp_96); }
                    (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_96.as_ref()) }))
                },
            }
        };
        __zr_live_47.0 = ::std::option::Option::Some(__zr_tmp_89);
        __zr_live_48.0 = ::std::option::Option::Some(__zr_tmp_90);
        println!("{}: {}", ((*__zr_live_47)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), ((*__zr_live_48)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        let (__zr_tmp_97, __zr_tmp_98) = {
            let __zr_origin_99 = crate::zr_rt::origin();
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                let __zr_origin_101 = crate::zr_rt::Origin::enter(Some(__zr_origin_99));
                '__zr_blk_102: {
                    crate::zr_rt::fail(&("explícito").to_string(), Some(__zr_origin_99));
                    break '__zr_blk_102 1;
                }
            })) {
                Ok(__zr_tmp_103) => {
                    (Some(__zr_tmp_103), None)
                },
                Err(__zr_tmp_104) => {
                    if !crate::zr_rt::is_origin(__zr_tmp_104.as_ref(), __zr_origin_99) { ::std::panic::resume_unwind(__zr_tmp_104); }
                    (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_104.as_ref()) }))
                },
            }
        };
        __zr_live_49.0 = ::std::option::Option::Some(__zr_tmp_97);
        __zr_live_50.0 = ::std::option::Option::Some(__zr_tmp_98);
        println!("{}: {}", ((*__zr_live_49)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), ((*__zr_live_50)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_106: {
                    let (ignored, err5) = {
                        let __zr_origin_107 = crate::zr_rt::origin();
                        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                            let __zr_origin_109 = crate::zr_rt::Origin::enter(Some(__zr_origin_107));
                            '__zr_blk_110: {
                                break '__zr_blk_110 calleeOverflow();
                            }
                        })) {
                            Ok(__zr_tmp_111) => {
                                (Some(__zr_tmp_111), None)
                            },
                            Err(__zr_tmp_112) => {
                                if !crate::zr_rt::is_origin(__zr_tmp_112.as_ref(), __zr_origin_107) { ::std::panic::resume_unwind(__zr_tmp_112); }
                                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_112.as_ref()) }))
                            },
                        }
                    };
                    println!("no");
                }
            })) {
                Ok(__zr_tmp_113) => {
                    __zr_tmp_113
                },
                Err(__zr_tmp_114) => {
                    let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_114.as_ref()) };
                    '__zr_blk_106: {
                        println!("afuera: {}", e);
                    }
                },
            }
        };
        '__zr_blk_115: for i in 0..2 {
            let mut __zr_pending_120: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
            let __zr_once_124 = crate::zr_rt::Once;
            let mut __zr_result_125 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_124);
                let __zr_defer_origin_116 = __zr_call_origin_37;
                __zr_pending_120 = ::std::option::Option::Some((__zr_defer_origin_116,));
                println!("cuerpo {}", i);
            }));
            let __zr_failed_126 = __zr_result_125.is_err();
            let mut __zr_cleanup_result_127: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some((mut __zr_deferred_117,)) = __zr_pending_120.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_127, __zr_failed_126, || {
                    let mut __zr_deferred_117 = __zr_deferred_117;
                    let __zr_origin_128 = crate::zr_rt::Origin::enter(__zr_deferred_117);
                    println!("vuelta {}", i);
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_129) = __zr_cleanup_result_127 { __zr_result_125 = ::std::result::Result::Err(__zr_cleanup_failure_129); }
            match __zr_result_125 {
                Ok(__zr_tmp_122) => {
                    __zr_tmp_122
                },
                Err(__zr_tmp_123) => {
                    ::std::panic::resume_unwind(__zr_tmp_123)
                },
            }
        }
        {
            enum __zr_actions_133<P0> {
                Action0(P0),
            }
            let mut __zr_pending_134: ::std::vec::Vec<__zr_actions_133<(Option<u64>, String)>> = ::std::vec::Vec::new();
            let __zr_once_139 = crate::zr_rt::Once;
            let mut __zr_result_140 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_139);
                'files: for i in 0..2 {
                    '__zr_blk_136: for j in 0..2 {
                        let name: String = format!("{}{}", i, j);
                        let __zr_defer_origin_130 = __zr_call_origin_37;
                        __zr_pending_134.push(__zr_actions_133::Action0((__zr_defer_origin_130, name)));
                    }
                }
            }));
            let __zr_failed_141 = __zr_result_140.is_err();
            let mut __zr_cleanup_result_142: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            while let ::std::option::Option::Some(__zr_action_143) = __zr_pending_134.pop() {
                match __zr_action_143 {
                    __zr_actions_133::Action0((mut __zr_deferred_131, mut __zr_deferred_132)) => {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_142, __zr_failed_141, || {
                            let mut __zr_deferred_131 = __zr_deferred_131;
                            let mut __zr_deferred_132 = __zr_deferred_132;
                            let __zr_origin_144 = crate::zr_rt::Origin::enter(__zr_deferred_131);
                            println!("{}", __zr_deferred_132);
                        });
                    }
                }
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_145) = __zr_cleanup_result_142 { __zr_result_140 = ::std::result::Result::Err(__zr_cleanup_failure_145); }
            match __zr_result_140 {
                Ok(__zr_tmp_137) => {
                    __zr_tmp_137
                },
                Err(__zr_tmp_138) => {
                    ::std::panic::resume_unwind(__zr_tmp_138)
                },
            }
        }
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_147: {
                    crate::zr_rt::fail(&("primero").to_string(), __zr_call_origin_37);
                }
            })) {
                Ok(__zr_tmp_148) => {
                    __zr_tmp_148
                },
                Err(__zr_tmp_149) => {
                    let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_149.as_ref()) };
                    '__zr_blk_147: {
                        {
                            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                                '__zr_blk_151: {
                                    crate::zr_rt::fail(&(e).to_string(), __zr_call_origin_37);
                                }
                            })) {
                                Ok(__zr_tmp_152) => {
                                    __zr_tmp_152
                                },
                                Err(__zr_tmp_153) => {
                                    let mut other = ZrError { msg: crate::zr_rt::message(__zr_tmp_153.as_ref()) };
                                    '__zr_blk_151: {
                                        println!("redisparo: {}", other);
                                    }
                                },
                            }
                        };
                    }
                },
            }
        };
        '__zr_blk_154: for i in 0..2 {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                if i == 0 {
                    crate::zr_rt::fail(&("vuelta fallida").to_string(), __zr_call_origin_37);
                }
                println!("sigue {}", i);
            })) {
                Ok(__zr_tmp_156) => {
                    __zr_tmp_156
                },
                Err(__zr_tmp_157) => {
                    let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_157.as_ref()) };
                    println!("{}", e);
                },
            }
        }
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_159: {
                    let mut __zr_live_162: crate::zr_rt::Live<String> = crate::zr_rt::Live(::std::option::Option::None);
                    let mut __zr_pending_165: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                    let __zr_once_169 = crate::zr_rt::Once;
                    let mut __zr_result_170 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        ::std::mem::drop(__zr_once_169);
                        __zr_live_162.0 = ::std::option::Option::Some(String::from("recurso"));
                        let __zr_defer_origin_160 = __zr_call_origin_37;
                        __zr_pending_165 = ::std::option::Option::Some((__zr_defer_origin_160,));
                        crate::zr_rt::fail(&("local").to_string(), __zr_call_origin_37);
                    }));
                    let __zr_failed_171 = __zr_result_170.is_err();
                    let mut __zr_cleanup_result_172: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                    if let ::std::option::Option::Some((mut __zr_deferred_161,)) = __zr_pending_165.take() {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_172, __zr_failed_171, || {
                            let mut __zr_deferred_161 = __zr_deferred_161;
                            let __zr_origin_173 = crate::zr_rt::Origin::enter(__zr_deferred_161);
                            println!("{}", (*__zr_live_162));
                        });
                    }
                    if let ::std::result::Result::Err(__zr_cleanup_failure_174) = __zr_cleanup_result_172 { __zr_result_170 = ::std::result::Result::Err(__zr_cleanup_failure_174); }
                    match __zr_result_170 {
                        Ok(__zr_tmp_167) => {
                            __zr_tmp_167
                        },
                        Err(__zr_tmp_168) => {
                            ::std::panic::resume_unwind(__zr_tmp_168)
                        },
                    }
                }
            })) {
                Ok(__zr_tmp_175) => {
                    __zr_tmp_175
                },
                Err(__zr_tmp_176) => {
                    let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_176.as_ref()) };
                    '__zr_blk_159: {
                        println!("{}", e);
                    }
                },
            }
        };
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_178: {
                    let mut __zr_pending_185: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                    let mut __zr_pending_186: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                    let __zr_once_190 = crate::zr_rt::Once;
                    let mut __zr_result_191 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        ::std::mem::drop(__zr_once_190);
                        let __zr_defer_origin_179 = __zr_call_origin_37;
                        __zr_pending_185 = ::std::option::Option::Some((__zr_defer_origin_179,));
                        let __zr_defer_origin_181 = __zr_call_origin_37;
                        __zr_pending_186 = ::std::option::Option::Some((__zr_defer_origin_181,));
                    }));
                    let __zr_failed_192 = __zr_result_191.is_err();
                    let mut __zr_cleanup_result_193: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                    if let ::std::option::Option::Some((mut __zr_deferred_182,)) = __zr_pending_186.take() {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_193, __zr_failed_192, || {
                            let mut __zr_deferred_182 = __zr_deferred_182;
                            let __zr_origin_194 = crate::zr_rt::Origin::enter(__zr_deferred_182);
                            println!("segundo defer");
                            crate::zr_rt::fail(&("primero").to_string(), __zr_deferred_182);
                        });
                    }
                    if let ::std::option::Option::Some((mut __zr_deferred_180,)) = __zr_pending_185.take() {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_193, __zr_failed_192, || {
                            let mut __zr_deferred_180 = __zr_deferred_180;
                            let __zr_origin_195 = crate::zr_rt::Origin::enter(__zr_deferred_180);
                            crate::zr_rt::fail(&("último").to_string(), __zr_deferred_180);
                        });
                    }
                    if let ::std::result::Result::Err(__zr_cleanup_failure_196) = __zr_cleanup_result_193 { __zr_result_191 = ::std::result::Result::Err(__zr_cleanup_failure_196); }
                    match __zr_result_191 {
                        Ok(__zr_tmp_188) => {
                            __zr_tmp_188
                        },
                        Err(__zr_tmp_189) => {
                            ::std::panic::resume_unwind(__zr_tmp_189)
                        },
                    }
                }
            })) {
                Ok(__zr_tmp_197) => {
                    __zr_tmp_197
                },
                Err(__zr_tmp_198) => {
                    let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_198.as_ref()) };
                    '__zr_blk_178: {
                        println!("{}", e);
                    }
                },
            }
        };
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_200: {
                    let mut __zr_pending_205: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                    let __zr_once_209 = crate::zr_rt::Once;
                    let mut __zr_result_210 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        ::std::mem::drop(__zr_once_209);
                        let __zr_defer_origin_201 = __zr_call_origin_37;
                        __zr_pending_205 = ::std::option::Option::Some((__zr_defer_origin_201,));
                        crate::zr_rt::fail(&("original").to_string(), __zr_call_origin_37);
                    }));
                    let __zr_failed_211 = __zr_result_210.is_err();
                    let mut __zr_cleanup_result_212: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                    if let ::std::option::Option::Some((mut __zr_deferred_202,)) = __zr_pending_205.take() {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_212, __zr_failed_211, || {
                            let mut __zr_deferred_202 = __zr_deferred_202;
                            let __zr_origin_213 = crate::zr_rt::Origin::enter(__zr_deferred_202);
                            crate::zr_rt::fail(&("secundario").to_string(), __zr_deferred_202);
                        });
                    }
                    if let ::std::result::Result::Err(__zr_cleanup_failure_214) = __zr_cleanup_result_212 { __zr_result_210 = ::std::result::Result::Err(__zr_cleanup_failure_214); }
                    match __zr_result_210 {
                        Ok(__zr_tmp_207) => {
                            __zr_tmp_207
                        },
                        Err(__zr_tmp_208) => {
                            ::std::panic::resume_unwind(__zr_tmp_208)
                        },
                    }
                }
            })) {
                Ok(__zr_tmp_215) => {
                    __zr_tmp_215
                },
                Err(__zr_tmp_216) => {
                    let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_216.as_ref()) };
                    '__zr_blk_200: {
                        println!("{}", e);
                    }
                },
            }
        };
        if true {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                crate::zr_rt::fail(&("rama").to_string(), __zr_call_origin_37);
            })) {
                Ok(__zr_tmp_218) => {
                    __zr_tmp_218
                },
                Err(__zr_tmp_219) => {
                    let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_219.as_ref()) };
                    println!("{}", e);
                },
            }
        }
        match 1 {
            1 => {
                match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    {
                        crate::zr_rt::fail(&("switch").to_string(), __zr_call_origin_37);
                    }
                })) {
                    Ok(__zr_tmp_221) => {
                        __zr_tmp_221
                    },
                    Err(__zr_tmp_222) => {
                        let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_222.as_ref()) };
                        println!("{}", e);
                    },
                }
            },
            _ => {
                match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    {
                        println!("no");
                    }
                })) {
                    Ok(__zr_tmp_224) => {
                        __zr_tmp_224
                    },
                    Err(__zr_tmp_225) => {
                        let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_225.as_ref()) };
                        println!("{}", e);
                    },
                }
            },
        }
    }));
    let __zr_failed_230 = __zr_result_229.is_err();
    let mut __zr_cleanup_result_231: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some((mut __zr_deferred_40,)) = __zr_pending_53.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_231, __zr_failed_230, || {
            let mut __zr_deferred_40 = __zr_deferred_40;
            let __zr_origin_232 = crate::zr_rt::Origin::enter(__zr_deferred_40);
            println!("final {}", (*__zr_live_41));
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_233) = __zr_cleanup_result_231 { __zr_result_229 = ::std::result::Result::Err(__zr_cleanup_failure_233); }
    match __zr_result_229 {
        Ok(__zr_tmp_226) => {
            __zr_tmp_226
        },
        Err(__zr_tmp_227) => {
            ::std::panic::resume_unwind(__zr_tmp_227)
        },
    }
}
