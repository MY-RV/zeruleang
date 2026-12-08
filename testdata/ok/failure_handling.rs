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
    let __zr_origin_0 = crate::zr_rt::Origin::enter(None);
    crate::zr_rt::fail(&(ZrError { msg: ("falló").to_string() }).to_string(), None);
}

fn calleeOverflow() -> i32 {
    let __zr_origin_1 = crate::zr_rt::Origin::enter(None);
    let n: i32 = 2147483647;
    return n + 1;
}

fn rescued() -> i32 {
    let __zr_origin_2 = crate::zr_rt::Origin::enter(None);
    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
        let mut __zr_pending_8: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
        let __zr_once_12 = crate::zr_rt::Once;
        let mut __zr_result_13 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            ::std::mem::drop(__zr_once_12);
            let __zr_defer_origin_4 = None;
            __zr_pending_8 = ::std::option::Option::Some((__zr_defer_origin_4,));
            crate::zr_rt::fail(&("función").to_string(), None);
        }));
        let __zr_failed_14 = __zr_result_13.is_err();
        let mut __zr_cleanup_result_15: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
        if let ::std::option::Option::Some((mut __zr_deferred_5,)) = __zr_pending_8.take() {
            crate::zr_rt::cleanup(&mut __zr_cleanup_result_15, __zr_failed_14, || {
                let mut __zr_deferred_5 = __zr_deferred_5;
                let __zr_origin_16 = crate::zr_rt::Origin::enter(__zr_deferred_5);
                println!("limpieza función");
            });
        }
        if let ::std::result::Result::Err(__zr_cleanup_failure_17) = __zr_cleanup_result_15 { __zr_result_13 = ::std::result::Result::Err(__zr_cleanup_failure_17); }
        match __zr_result_13 {
            Ok(__zr_tmp_10) => {
                unreachable!()
            },
            Err(__zr_tmp_11) => {
                ::std::panic::resume_unwind(__zr_tmp_11)
            },
        }
    })) {
        Ok(__zr_tmp_18) => {
            unreachable!()
        },
        Err(__zr_tmp_19) => {
            let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_19.as_ref()) };
            let mut __zr_pending_24: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
            enum __zr_flow_25<Value, Exit0> {
                Value(Value),
                Exit0(Exit0),
            }
            let __zr_once_28 = crate::zr_rt::Once;
            let mut __zr_result_29 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_25<(), i32> {
                ::std::mem::drop(__zr_once_28);
                __zr_flow_25::Value({
                    let __zr_defer_origin_20 = None;
                    __zr_pending_24 = ::std::option::Option::Some((__zr_defer_origin_20,));
                    return __zr_flow_25::Exit0(6);
                })
            }));
            let __zr_failed_30 = __zr_result_29.is_err();
            let mut __zr_cleanup_result_31: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some((mut __zr_deferred_21,)) = __zr_pending_24.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_31, __zr_failed_30, || {
                    let mut __zr_deferred_21 = __zr_deferred_21;
                    let __zr_origin_32 = crate::zr_rt::Origin::enter(__zr_deferred_21);
                    println!("limpieza handler: {}", e);
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_33) = __zr_cleanup_result_31 { __zr_result_29 = ::std::result::Result::Err(__zr_cleanup_failure_33); }
            match __zr_result_29 {
                Ok(__zr_flow_25::Value(__zr_tmp_26)) => {
                    unreachable!()
                },
                Ok(__zr_flow_25::Exit0(__zr_tmp_26)) => {
                    return __zr_tmp_26;
                },
                Err(__zr_tmp_27) => {
                    ::std::panic::resume_unwind(__zr_tmp_27)
                },
            }
        },
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_origin_34 = crate::zr_rt::Origin::enter(None);
    let mut __zr_live_37: crate::zr_rt::Live<i32> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_38: crate::zr_rt::Live<i32> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_39: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_40: crate::zr_rt::Live<Option<ZrError>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_41: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_42: crate::zr_rt::Live<Option<ZrError>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_43: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_44: crate::zr_rt::Live<Option<ZrError>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_45: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_46: crate::zr_rt::Live<Option<ZrError>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_pending_49: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
    let __zr_once_222 = crate::zr_rt::Once;
    let mut __zr_result_223 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
        ::std::mem::drop(__zr_once_222);
        println!("{}", rescued());
        __zr_live_37.0 = ::std::option::Option::Some(1);
        let __zr_defer_origin_35 = None;
        __zr_pending_49 = ::std::option::Option::Some((__zr_defer_origin_35,));
        __zr_live_37.0 = ::std::option::Option::Some(2);
        __zr_live_38.0 = ::std::option::Option::Some({
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_52: {
                    let mut __zr_pending_57: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                    enum __zr_flow_58<Value, Exit0> {
                        Value(Value),
                        Exit0(Exit0),
                    }
                    let __zr_once_61 = crate::zr_rt::Once;
                    let mut __zr_result_62 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_58<(), i32> {
                        ::std::mem::drop(__zr_once_61);
                        __zr_flow_58::Value({
                            let __zr_defer_origin_53 = None;
                            __zr_pending_57 = ::std::option::Option::Some((__zr_defer_origin_53,));
                            return __zr_flow_58::Exit0(risky());
                        })
                    }));
                    let __zr_failed_63 = __zr_result_62.is_err();
                    let mut __zr_cleanup_result_64: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                    if let ::std::option::Option::Some((mut __zr_deferred_54,)) = __zr_pending_57.take() {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_64, __zr_failed_63, || {
                            let mut __zr_deferred_54 = __zr_deferred_54;
                            let __zr_origin_65 = crate::zr_rt::Origin::enter(__zr_deferred_54);
                            println!("limpiar");
                        });
                    }
                    if let ::std::result::Result::Err(__zr_cleanup_failure_66) = __zr_cleanup_result_64 { __zr_result_62 = ::std::result::Result::Err(__zr_cleanup_failure_66); }
                    match __zr_result_62 {
                        Ok(__zr_flow_58::Value(__zr_tmp_59)) => {
                            unreachable!()
                        },
                        Ok(__zr_flow_58::Exit0(__zr_tmp_59)) => {
                            break '__zr_blk_52 __zr_tmp_59;
                        },
                        Err(__zr_tmp_60) => {
                            ::std::panic::resume_unwind(__zr_tmp_60)
                        },
                    }
                }
            })) {
                Ok(__zr_tmp_67) => {
                    __zr_tmp_67
                },
                Err(__zr_tmp_68) => {
                    let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_68.as_ref()) };
                    '__zr_blk_52: {
                        println!("{}", e);
                        break '__zr_blk_52 5;
                    }
                },
            }
        });
        println!("{}", (*__zr_live_38));
        let (__zr_tmp_69, __zr_tmp_70) = {
            let __zr_origin_71 = crate::zr_rt::origin();
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                let __zr_origin_73 = crate::zr_rt::Origin::enter(Some(__zr_origin_71));
                '__zr_blk_74: {
                    break '__zr_blk_74 3 * 4;
                }
            })) {
                Ok(__zr_tmp_75) => {
                    (Some(__zr_tmp_75), None)
                },
                Err(__zr_tmp_76) => {
                    if !crate::zr_rt::is_origin(__zr_tmp_76.as_ref(), __zr_origin_71) { ::std::panic::resume_unwind(__zr_tmp_76); }
                    (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_76.as_ref()) }))
                },
            }
        };
        __zr_live_39.0 = ::std::option::Option::Some(__zr_tmp_69);
        __zr_live_40.0 = ::std::option::Option::Some(__zr_tmp_70);
        if !((*__zr_live_40)).is_some() {
            println!("{}", ((*__zr_live_39)).unwrap() + 1);
        }
        let (__zr_tmp_77, __zr_tmp_78) = {
            let __zr_origin_79 = crate::zr_rt::origin();
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                let __zr_origin_81 = crate::zr_rt::Origin::enter(Some(__zr_origin_79));
                '__zr_blk_82: {
                    let max: i32 = 2147483647;
                    break '__zr_blk_82 max + 1;
                }
            })) {
                Ok(__zr_tmp_83) => {
                    (Some(__zr_tmp_83), None)
                },
                Err(__zr_tmp_84) => {
                    if !crate::zr_rt::is_origin(__zr_tmp_84.as_ref(), __zr_origin_79) { ::std::panic::resume_unwind(__zr_tmp_84); }
                    (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_84.as_ref()) }))
                },
            }
        };
        __zr_live_41.0 = ::std::option::Option::Some(__zr_tmp_77);
        __zr_live_42.0 = ::std::option::Option::Some(__zr_tmp_78);
        println!("{}: {}", ((*__zr_live_41)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), ((*__zr_live_42)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        let (__zr_tmp_85, __zr_tmp_86) = {
            let __zr_origin_87 = crate::zr_rt::origin();
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                let __zr_origin_89 = crate::zr_rt::Origin::enter(Some(__zr_origin_87));
                '__zr_blk_90: {
                    let zero: i32 = 0;
                    break '__zr_blk_90 10 / zero;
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
        __zr_live_43.0 = ::std::option::Option::Some(__zr_tmp_85);
        __zr_live_44.0 = ::std::option::Option::Some(__zr_tmp_86);
        println!("{}: {}", ((*__zr_live_43)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), ((*__zr_live_44)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        let (__zr_tmp_93, __zr_tmp_94) = {
            let __zr_origin_95 = crate::zr_rt::origin();
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                let __zr_origin_97 = crate::zr_rt::Origin::enter(Some(__zr_origin_95));
                '__zr_blk_98: {
                    crate::zr_rt::fail(&("explícito").to_string(), Some(__zr_origin_95));
                    break '__zr_blk_98 1;
                }
            })) {
                Ok(__zr_tmp_99) => {
                    (Some(__zr_tmp_99), None)
                },
                Err(__zr_tmp_100) => {
                    if !crate::zr_rt::is_origin(__zr_tmp_100.as_ref(), __zr_origin_95) { ::std::panic::resume_unwind(__zr_tmp_100); }
                    (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_100.as_ref()) }))
                },
            }
        };
        __zr_live_45.0 = ::std::option::Option::Some(__zr_tmp_93);
        __zr_live_46.0 = ::std::option::Option::Some(__zr_tmp_94);
        println!("{}: {}", ((*__zr_live_45)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), ((*__zr_live_46)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_102: {
                    let (ignored, err5) = {
                        let __zr_origin_103 = crate::zr_rt::origin();
                        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                            let __zr_origin_105 = crate::zr_rt::Origin::enter(Some(__zr_origin_103));
                            '__zr_blk_106: {
                                break '__zr_blk_106 calleeOverflow();
                            }
                        })) {
                            Ok(__zr_tmp_107) => {
                                (Some(__zr_tmp_107), None)
                            },
                            Err(__zr_tmp_108) => {
                                if !crate::zr_rt::is_origin(__zr_tmp_108.as_ref(), __zr_origin_103) { ::std::panic::resume_unwind(__zr_tmp_108); }
                                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_108.as_ref()) }))
                            },
                        }
                    };
                    println!("no");
                }
            })) {
                Ok(__zr_tmp_109) => {
                    __zr_tmp_109
                },
                Err(__zr_tmp_110) => {
                    let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_110.as_ref()) };
                    '__zr_blk_102: {
                        println!("afuera: {}", e);
                    }
                },
            }
        };
        '__zr_blk_111: for i in 0..2 {
            let mut __zr_pending_116: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
            let __zr_once_120 = crate::zr_rt::Once;
            let mut __zr_result_121 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_120);
                let __zr_defer_origin_112 = None;
                __zr_pending_116 = ::std::option::Option::Some((__zr_defer_origin_112,));
                println!("cuerpo {}", i);
            }));
            let __zr_failed_122 = __zr_result_121.is_err();
            let mut __zr_cleanup_result_123: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some((mut __zr_deferred_113,)) = __zr_pending_116.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_123, __zr_failed_122, || {
                    let mut __zr_deferred_113 = __zr_deferred_113;
                    let __zr_origin_124 = crate::zr_rt::Origin::enter(__zr_deferred_113);
                    println!("vuelta {}", i);
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_125) = __zr_cleanup_result_123 { __zr_result_121 = ::std::result::Result::Err(__zr_cleanup_failure_125); }
            match __zr_result_121 {
                Ok(__zr_tmp_118) => {
                    __zr_tmp_118
                },
                Err(__zr_tmp_119) => {
                    ::std::panic::resume_unwind(__zr_tmp_119)
                },
            }
        }
        {
            enum __zr_actions_129<P0> {
                Action0(P0),
            }
            let mut __zr_pending_130: ::std::vec::Vec<__zr_actions_129<(Option<u64>, String)>> = ::std::vec::Vec::new();
            let __zr_once_135 = crate::zr_rt::Once;
            let mut __zr_result_136 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_135);
                'files: for i in 0..2 {
                    '__zr_blk_132: for j in 0..2 {
                        let name: String = format!("{}{}", i, j);
                        let __zr_defer_origin_126 = None;
                        __zr_pending_130.push(__zr_actions_129::Action0((__zr_defer_origin_126, name)));
                    }
                }
            }));
            let __zr_failed_137 = __zr_result_136.is_err();
            let mut __zr_cleanup_result_138: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            while let ::std::option::Option::Some(__zr_action_139) = __zr_pending_130.pop() {
                match __zr_action_139 {
                    __zr_actions_129::Action0((mut __zr_deferred_127, mut __zr_deferred_128)) => {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_138, __zr_failed_137, || {
                            let mut __zr_deferred_127 = __zr_deferred_127;
                            let mut __zr_deferred_128 = __zr_deferred_128;
                            let __zr_origin_140 = crate::zr_rt::Origin::enter(__zr_deferred_127);
                            println!("{}", __zr_deferred_128);
                        });
                    }
                }
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_141) = __zr_cleanup_result_138 { __zr_result_136 = ::std::result::Result::Err(__zr_cleanup_failure_141); }
            match __zr_result_136 {
                Ok(__zr_tmp_133) => {
                    __zr_tmp_133
                },
                Err(__zr_tmp_134) => {
                    ::std::panic::resume_unwind(__zr_tmp_134)
                },
            }
        }
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_143: {
                    crate::zr_rt::fail(&("primero").to_string(), None);
                }
            })) {
                Ok(__zr_tmp_144) => {
                    __zr_tmp_144
                },
                Err(__zr_tmp_145) => {
                    let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_145.as_ref()) };
                    '__zr_blk_143: {
                        {
                            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                                '__zr_blk_147: {
                                    crate::zr_rt::fail(&(e).to_string(), None);
                                }
                            })) {
                                Ok(__zr_tmp_148) => {
                                    __zr_tmp_148
                                },
                                Err(__zr_tmp_149) => {
                                    let mut other = ZrError { msg: crate::zr_rt::message(__zr_tmp_149.as_ref()) };
                                    '__zr_blk_147: {
                                        println!("redisparo: {}", other);
                                    }
                                },
                            }
                        };
                    }
                },
            }
        };
        '__zr_blk_150: for i in 0..2 {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                if i == 0 {
                    crate::zr_rt::fail(&("vuelta fallida").to_string(), None);
                }
                println!("sigue {}", i);
            })) {
                Ok(__zr_tmp_152) => {
                    __zr_tmp_152
                },
                Err(__zr_tmp_153) => {
                    let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_153.as_ref()) };
                    println!("{}", e);
                },
            }
        }
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_155: {
                    let mut __zr_live_158: crate::zr_rt::Live<String> = crate::zr_rt::Live(::std::option::Option::None);
                    let mut __zr_pending_161: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                    let __zr_once_165 = crate::zr_rt::Once;
                    let mut __zr_result_166 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        ::std::mem::drop(__zr_once_165);
                        __zr_live_158.0 = ::std::option::Option::Some(String::from("recurso"));
                        let __zr_defer_origin_156 = None;
                        __zr_pending_161 = ::std::option::Option::Some((__zr_defer_origin_156,));
                        crate::zr_rt::fail(&("local").to_string(), None);
                    }));
                    let __zr_failed_167 = __zr_result_166.is_err();
                    let mut __zr_cleanup_result_168: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                    if let ::std::option::Option::Some((mut __zr_deferred_157,)) = __zr_pending_161.take() {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_168, __zr_failed_167, || {
                            let mut __zr_deferred_157 = __zr_deferred_157;
                            let __zr_origin_169 = crate::zr_rt::Origin::enter(__zr_deferred_157);
                            println!("{}", (*__zr_live_158));
                        });
                    }
                    if let ::std::result::Result::Err(__zr_cleanup_failure_170) = __zr_cleanup_result_168 { __zr_result_166 = ::std::result::Result::Err(__zr_cleanup_failure_170); }
                    match __zr_result_166 {
                        Ok(__zr_tmp_163) => {
                            __zr_tmp_163
                        },
                        Err(__zr_tmp_164) => {
                            ::std::panic::resume_unwind(__zr_tmp_164)
                        },
                    }
                }
            })) {
                Ok(__zr_tmp_171) => {
                    __zr_tmp_171
                },
                Err(__zr_tmp_172) => {
                    let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_172.as_ref()) };
                    '__zr_blk_155: {
                        println!("{}", e);
                    }
                },
            }
        };
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_174: {
                    let mut __zr_pending_181: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                    let mut __zr_pending_182: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                    let __zr_once_186 = crate::zr_rt::Once;
                    let mut __zr_result_187 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        ::std::mem::drop(__zr_once_186);
                        let __zr_defer_origin_175 = None;
                        __zr_pending_181 = ::std::option::Option::Some((__zr_defer_origin_175,));
                        let __zr_defer_origin_177 = None;
                        __zr_pending_182 = ::std::option::Option::Some((__zr_defer_origin_177,));
                    }));
                    let __zr_failed_188 = __zr_result_187.is_err();
                    let mut __zr_cleanup_result_189: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                    if let ::std::option::Option::Some((mut __zr_deferred_178,)) = __zr_pending_182.take() {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_189, __zr_failed_188, || {
                            let mut __zr_deferred_178 = __zr_deferred_178;
                            let __zr_origin_190 = crate::zr_rt::Origin::enter(__zr_deferred_178);
                            println!("segundo defer");
                            crate::zr_rt::fail(&("primero").to_string(), __zr_deferred_178);
                        });
                    }
                    if let ::std::option::Option::Some((mut __zr_deferred_176,)) = __zr_pending_181.take() {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_189, __zr_failed_188, || {
                            let mut __zr_deferred_176 = __zr_deferred_176;
                            let __zr_origin_191 = crate::zr_rt::Origin::enter(__zr_deferred_176);
                            crate::zr_rt::fail(&("último").to_string(), __zr_deferred_176);
                        });
                    }
                    if let ::std::result::Result::Err(__zr_cleanup_failure_192) = __zr_cleanup_result_189 { __zr_result_187 = ::std::result::Result::Err(__zr_cleanup_failure_192); }
                    match __zr_result_187 {
                        Ok(__zr_tmp_184) => {
                            __zr_tmp_184
                        },
                        Err(__zr_tmp_185) => {
                            ::std::panic::resume_unwind(__zr_tmp_185)
                        },
                    }
                }
            })) {
                Ok(__zr_tmp_193) => {
                    __zr_tmp_193
                },
                Err(__zr_tmp_194) => {
                    let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_194.as_ref()) };
                    '__zr_blk_174: {
                        println!("{}", e);
                    }
                },
            }
        };
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_196: {
                    let mut __zr_pending_201: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                    let __zr_once_205 = crate::zr_rt::Once;
                    let mut __zr_result_206 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        ::std::mem::drop(__zr_once_205);
                        let __zr_defer_origin_197 = None;
                        __zr_pending_201 = ::std::option::Option::Some((__zr_defer_origin_197,));
                        crate::zr_rt::fail(&("original").to_string(), None);
                    }));
                    let __zr_failed_207 = __zr_result_206.is_err();
                    let mut __zr_cleanup_result_208: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                    if let ::std::option::Option::Some((mut __zr_deferred_198,)) = __zr_pending_201.take() {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_208, __zr_failed_207, || {
                            let mut __zr_deferred_198 = __zr_deferred_198;
                            let __zr_origin_209 = crate::zr_rt::Origin::enter(__zr_deferred_198);
                            crate::zr_rt::fail(&("secundario").to_string(), __zr_deferred_198);
                        });
                    }
                    if let ::std::result::Result::Err(__zr_cleanup_failure_210) = __zr_cleanup_result_208 { __zr_result_206 = ::std::result::Result::Err(__zr_cleanup_failure_210); }
                    match __zr_result_206 {
                        Ok(__zr_tmp_203) => {
                            __zr_tmp_203
                        },
                        Err(__zr_tmp_204) => {
                            ::std::panic::resume_unwind(__zr_tmp_204)
                        },
                    }
                }
            })) {
                Ok(__zr_tmp_211) => {
                    __zr_tmp_211
                },
                Err(__zr_tmp_212) => {
                    let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_212.as_ref()) };
                    '__zr_blk_196: {
                        println!("{}", e);
                    }
                },
            }
        };
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                if true {
                    crate::zr_rt::fail(&("rama").to_string(), None);
                }
            })) {
                Ok(__zr_tmp_214) => {
                    __zr_tmp_214
                },
                Err(__zr_tmp_215) => {
                    let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_215.as_ref()) };
                    println!("{}", e);
                },
            }
        }
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            match 1 {
                1 => {
                    crate::zr_rt::fail(&("switch").to_string(), None);
                },
                _ => {
                    println!("no");
                },
            }
        })) {
            Ok(__zr_tmp_217) => __zr_tmp_217,
            Err(__zr_tmp_218) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_218.as_ref()) };
                '__zr_blk_219: {
                    println!("{}", e);
                }
            },
        }
    }));
    let __zr_failed_224 = __zr_result_223.is_err();
    let mut __zr_cleanup_result_225: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some((mut __zr_deferred_36,)) = __zr_pending_49.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_225, __zr_failed_224, || {
            let mut __zr_deferred_36 = __zr_deferred_36;
            let __zr_origin_226 = crate::zr_rt::Origin::enter(__zr_deferred_36);
            println!("final {}", (*__zr_live_37));
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_227) = __zr_cleanup_result_225 { __zr_result_223 = ::std::result::Result::Err(__zr_cleanup_failure_227); }
    match __zr_result_223 {
        Ok(__zr_tmp_220) => {
            __zr_tmp_220
        },
        Err(__zr_tmp_221) => {
            ::std::panic::resume_unwind(__zr_tmp_221)
        },
    }
}
