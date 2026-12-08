#![forbid(unsafe_code)]
// Generado por zer desde defer_scopes.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

mod zr_rt {
    pub(super) fn run(main: fn()) {
        ::std::panic::set_hook(::std::boxed::Box::new(|_| {}));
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
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(action)) {
            Err(error) if !original_failure => *result = Err(error),
            _ => {}
        }
    }
}

#[derive(Clone, Copy)]
struct Counter {
    value: i32,
}

impl Counter {
    fn finish(&mut self) {
        let mut __zr_pending_2: ::std::option::Option<()> = ::std::option::Option::None;
        let __zr_once_6 = crate::zr_rt::Once;
        let mut __zr_result_7 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            ::std::mem::drop(__zr_once_6);
            __zr_pending_2 = ::std::option::Option::Some(());
        }));
        let __zr_failed_8 = __zr_result_7.is_err();
        let mut __zr_cleanup_result_9: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
        if let ::std::option::Option::Some(()) = __zr_pending_2.take() {
            crate::zr_rt::cleanup(&mut __zr_cleanup_result_9, __zr_failed_8, || {
                self.value += 1;
            });
        }
        if let ::std::result::Result::Err(__zr_cleanup_failure_10) = __zr_cleanup_result_9 { __zr_result_7 = ::std::result::Result::Err(__zr_cleanup_failure_10); }
        match __zr_result_7 {
            Ok(__zr_tmp_4) => {
                __zr_tmp_4
            },
            Err(__zr_tmp_5) => {
                ::std::panic::resume_unwind(__zr_tmp_5)
            },
        }
    }
}

fn add(xs: &mut Vec<i32>) {
    let mut __zr_pending_13: ::std::option::Option<()> = ::std::option::Option::None;
    let __zr_once_17 = crate::zr_rt::Once;
    let mut __zr_result_18 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
        ::std::mem::drop(__zr_once_17);
        __zr_pending_13 = ::std::option::Option::Some(());
    }));
    let __zr_failed_19 = __zr_result_18.is_err();
    let mut __zr_cleanup_result_20: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some(()) = __zr_pending_13.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_20, __zr_failed_19, || {
            { let __zr_tmp_21 = 2; (xs).push(__zr_tmp_21); };
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_22) = __zr_cleanup_result_20 { __zr_result_18 = ::std::result::Result::Err(__zr_cleanup_failure_22); }
    match __zr_result_18 {
        Ok(__zr_tmp_15) => {
            __zr_tmp_15
        },
        Err(__zr_tmp_16) => {
            ::std::panic::resume_unwind(__zr_tmp_16)
        },
    }
}

fn pair() -> (String, i32) {
    return (String::from("hola"), 3);
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut __zr_live_23: crate::zr_rt::Live<String> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_24: crate::zr_rt::Live<i32> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_25: crate::zr_rt::Live<String> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_26: crate::zr_rt::Live<String> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_27: crate::zr_rt::Live<String> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_28: crate::zr_rt::Live<String> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_29: crate::zr_rt::Live<Vec<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_30: crate::zr_rt::Live<Counter> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_pending_33: ::std::option::Option<()> = ::std::option::Option::None;
    let mut __zr_pending_34: ::std::option::Option<()> = ::std::option::Option::None;
    let mut __zr_pending_35: ::std::option::Option<()> = ::std::option::Option::None;
    let mut __zr_pending_36: ::std::option::Option<()> = ::std::option::Option::None;
    let __zr_once_152 = crate::zr_rt::Once;
    let mut __zr_result_153 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
        ::std::mem::drop(__zr_once_152);
        let (__zr_tmp_38, __zr_tmp_39) = pair();
        __zr_live_23.0 = ::std::option::Option::Some(__zr_tmp_38);
        __zr_live_24.0 = ::std::option::Option::Some(__zr_tmp_39);
        __zr_pending_33 = ::std::option::Option::Some(());
        __zr_live_25.0 = ::std::option::Option::Some(String::from("grupo"));
        __zr_pending_34 = ::std::option::Option::Some(());
        __zr_live_26.0 = ::std::option::Option::Some(String::from("primero"));
        __zr_pending_35 = ::std::option::Option::Some(());
        __zr_live_27.0 = ::std::option::Option::Some(String::from("segundo"));
        __zr_pending_36 = ::std::option::Option::Some(());
        __zr_live_28.0 = ::std::option::Option::Some(String::from("vivo"));
        {
            '__zr_blk_40: {
                let mut __zr_pending_43: ::std::option::Option<()> = ::std::option::Option::None;
                let __zr_once_47 = crate::zr_rt::Once;
                let mut __zr_result_48 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    ::std::mem::drop(__zr_once_47);
                    __zr_pending_43 = ::std::option::Option::Some(());
                }));
                let __zr_failed_49 = __zr_result_48.is_err();
                let mut __zr_cleanup_result_50: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_43.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_50, __zr_failed_49, || {
                        let taken: String = (*__zr_live_28).clone();
                        println!("{}", taken);
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_51) = __zr_cleanup_result_50 { __zr_result_48 = ::std::result::Result::Err(__zr_cleanup_failure_51); }
                match __zr_result_48 {
                    Ok(__zr_tmp_45) => {
                        __zr_tmp_45
                    },
                    Err(__zr_tmp_46) => {
                        ::std::panic::resume_unwind(__zr_tmp_46)
                    },
                }
            }
        };
        println!("{}", (*__zr_live_28));
        __zr_live_29.0 = ::std::option::Option::Some(vec![1]);
        add(&mut (*__zr_live_29));
        println!("{}", (((*__zr_live_29)).len() as i32));
        __zr_live_30.0 = ::std::option::Option::Some(Counter { value: 0 });
        (*__zr_live_30).finish();
        println!("{}", (*__zr_live_30).value);
        {
            enum __zr_actions_53<P0> {
                Action0(P0),
            }
            let mut __zr_pending_54: ::std::vec::Vec<__zr_actions_53<(i32,)>> = ::std::vec::Vec::new();
            let __zr_once_58 = crate::zr_rt::Once;
            let mut __zr_result_59 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_58);
                'all: for i in 0..3 {
                    __zr_pending_54.push(__zr_actions_53::Action0((i,)));
                }
            }));
            let __zr_failed_60 = __zr_result_59.is_err();
            let mut __zr_cleanup_result_61: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            while let ::std::option::Option::Some(__zr_action_62) = __zr_pending_54.pop() {
                match __zr_action_62 {
                    __zr_actions_53::Action0((mut __zr_deferred_52,)) => {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_61, __zr_failed_60, || {
                            let mut __zr_deferred_52 = __zr_deferred_52;
                            println!("índice {}", __zr_deferred_52);
                        });
                    }
                }
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_63) = __zr_cleanup_result_61 { __zr_result_59 = ::std::result::Result::Err(__zr_cleanup_failure_63); }
            match __zr_result_59 {
                Ok(__zr_tmp_56) => {
                    __zr_tmp_56
                },
                Err(__zr_tmp_57) => {
                    ::std::panic::resume_unwind(__zr_tmp_57)
                },
            }
        }
        {
            enum __zr_actions_65<P0> {
                Action0(P0),
            }
            let mut __zr_pending_66: ::std::vec::Vec<__zr_actions_65<(String,)>> = ::std::vec::Vec::new();
            let __zr_once_70 = crate::zr_rt::Once;
            let mut __zr_result_71 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_70);
                'words: for word in (&(vec![String::from("a"), String::from("b")])).iter() {
                    __zr_pending_66.push(__zr_actions_65::Action0((word.to_string(),)));
                }
            }));
            let __zr_failed_72 = __zr_result_71.is_err();
            let mut __zr_cleanup_result_73: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            while let ::std::option::Option::Some(__zr_action_74) = __zr_pending_66.pop() {
                match __zr_action_74 {
                    __zr_actions_65::Action0((mut __zr_deferred_64,)) => {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_73, __zr_failed_72, || {
                            let mut __zr_deferred_64 = __zr_deferred_64;
                            println!("{}", __zr_deferred_64);
                        });
                    }
                }
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_75) = __zr_cleanup_result_73 { __zr_result_71 = ::std::result::Result::Err(__zr_cleanup_failure_75); }
            match __zr_result_71 {
                Ok(__zr_tmp_68) => {
                    __zr_tmp_68
                },
                Err(__zr_tmp_69) => {
                    ::std::panic::resume_unwind(__zr_tmp_69)
                },
            }
        }
        {
            enum __zr_actions_77<P0> {
                Action0(P0),
            }
            let mut __zr_pending_78: ::std::vec::Vec<__zr_actions_77<(String,)>> = ::std::vec::Vec::new();
            let __zr_once_82 = crate::zr_rt::Once;
            let mut __zr_result_83 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_82);
                'direct: for i in 0..2 {
                    let temp: String = format!("local {}", i);
                    __zr_pending_78.push(__zr_actions_77::Action0((temp,)));
                }
            }));
            let __zr_failed_84 = __zr_result_83.is_err();
            let mut __zr_cleanup_result_85: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            while let ::std::option::Option::Some(__zr_action_86) = __zr_pending_78.pop() {
                match __zr_action_86 {
                    __zr_actions_77::Action0((mut __zr_deferred_76,)) => {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_85, __zr_failed_84, || {
                            let mut __zr_deferred_76 = __zr_deferred_76;
                            println!("{}", __zr_deferred_76);
                        });
                    }
                }
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_87) = __zr_cleanup_result_85 { __zr_result_83 = ::std::result::Result::Err(__zr_cleanup_failure_87); }
            match __zr_result_83 {
                Ok(__zr_tmp_80) => {
                    __zr_tmp_80
                },
                Err(__zr_tmp_81) => {
                    ::std::panic::resume_unwind(__zr_tmp_81)
                },
            }
        }
        {
            '__zr_blk_88: {
                let mut __zr_live_89: crate::zr_rt::Live<String> = crate::zr_rt::Live(::std::option::Option::None);
                let mut __zr_pending_92: ::std::option::Option<()> = ::std::option::Option::None;
                enum __zr_flow_93<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                let __zr_once_96 = crate::zr_rt::Once;
                let mut __zr_result_97 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_93<(), ()> {
                    ::std::mem::drop(__zr_once_96);
                    __zr_flow_93::Value({
                        __zr_live_89.0 = ::std::option::Option::Some(String::from("etiqueta"));
                        __zr_pending_92 = ::std::option::Option::Some(());
                        return __zr_flow_93::Exit0(());
                    })
                }));
                let __zr_failed_98 = __zr_result_97.is_err();
                let mut __zr_cleanup_result_99: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_92.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_99, __zr_failed_98, || {
                        println!("{}", (*__zr_live_89));
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_100) = __zr_cleanup_result_99 { __zr_result_97 = ::std::result::Result::Err(__zr_cleanup_failure_100); }
                match __zr_result_97 {
                    Ok(__zr_flow_93::Value(__zr_tmp_94)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_93::Exit0(__zr_tmp_94)) => {
                        break '__zr_blk_88;
                    },
                    Err(__zr_tmp_95) => {
                        ::std::panic::resume_unwind(__zr_tmp_95)
                    },
                }
            }
        };
        {
            '__zr_blk_101: {
                enum __zr_actions_103<P0> {
                    Action0(P0),
                }
                let mut __zr_pending_104: ::std::vec::Vec<__zr_actions_103<(String,)>> = ::std::vec::Vec::new();
                enum __zr_flow_105<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                let __zr_once_108 = crate::zr_rt::Once;
                let mut __zr_result_109 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_105<(), ()> {
                    ::std::mem::drop(__zr_once_108);
                    __zr_flow_105::Value({
                        if true {
                            let localIf: String = String::from("if");
                            __zr_pending_104.push(__zr_actions_103::Action0((localIf,)));
                            return __zr_flow_105::Exit0(());
                        }
                    })
                }));
                let __zr_failed_110 = __zr_result_109.is_err();
                let mut __zr_cleanup_result_111: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                while let ::std::option::Option::Some(__zr_action_112) = __zr_pending_104.pop() {
                    match __zr_action_112 {
                        __zr_actions_103::Action0((mut __zr_deferred_102,)) => {
                            crate::zr_rt::cleanup(&mut __zr_cleanup_result_111, __zr_failed_110, || {
                                let mut __zr_deferred_102 = __zr_deferred_102;
                                println!("{}", __zr_deferred_102);
                            });
                        }
                    }
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_113) = __zr_cleanup_result_111 { __zr_result_109 = ::std::result::Result::Err(__zr_cleanup_failure_113); }
                match __zr_result_109 {
                    Ok(__zr_flow_105::Value(__zr_tmp_106)) => {
                        __zr_tmp_106
                    },
                    Ok(__zr_flow_105::Exit0(__zr_tmp_106)) => {
                        break '__zr_blk_101;
                    },
                    Err(__zr_tmp_107) => {
                        ::std::panic::resume_unwind(__zr_tmp_107)
                    },
                }
            }
        };
        {
            enum __zr_actions_115<P0> {
                Action0(P0),
            }
            let mut __zr_pending_116: ::std::vec::Vec<__zr_actions_115<(String,)>> = ::std::vec::Vec::new();
            let __zr_once_121 = crate::zr_rt::Once;
            let mut __zr_result_122 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_121);
                '__zr_blk_118: {
                    match 1 {
                        1 => {
                            let localSwitch: String = String::from("switch");
                            __zr_pending_116.push(__zr_actions_115::Action0((localSwitch,)));
                            break '__zr_blk_118;
                        },
                        _ => {
                            println!("no");
                        },
                    }
                }
            }));
            let __zr_failed_123 = __zr_result_122.is_err();
            let mut __zr_cleanup_result_124: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            while let ::std::option::Option::Some(__zr_action_125) = __zr_pending_116.pop() {
                match __zr_action_125 {
                    __zr_actions_115::Action0((mut __zr_deferred_114,)) => {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_124, __zr_failed_123, || {
                            let mut __zr_deferred_114 = __zr_deferred_114;
                            println!("{}", __zr_deferred_114);
                        });
                    }
                }
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_126) = __zr_cleanup_result_124 { __zr_result_122 = ::std::result::Result::Err(__zr_cleanup_failure_126); }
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
            '__zr_blk_127: {
                let mut __zr_pending_130: ::std::option::Option<()> = ::std::option::Option::None;
                let __zr_once_134 = crate::zr_rt::Once;
                let mut __zr_result_135 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    ::std::mem::drop(__zr_once_134);
                    __zr_pending_130 = ::std::option::Option::Some(());
                }));
                let __zr_failed_136 = __zr_result_135.is_err();
                let mut __zr_cleanup_result_137: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_130.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_137, __zr_failed_136, || {
                        let mut __zr_pending_140: ::std::option::Option<()> = ::std::option::Option::None;
                        let __zr_once_144 = crate::zr_rt::Once;
                        let mut __zr_result_145 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                            ::std::mem::drop(__zr_once_144);
                            __zr_pending_140 = ::std::option::Option::Some(());
                            println!("externo");
                        }));
                        let __zr_failed_146 = __zr_result_145.is_err();
                        let mut __zr_cleanup_result_147: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                        if let ::std::option::Option::Some(()) = __zr_pending_140.take() {
                            crate::zr_rt::cleanup(&mut __zr_cleanup_result_147, __zr_failed_146, || {
                                println!("interno");
                            });
                        }
                        if let ::std::result::Result::Err(__zr_cleanup_failure_148) = __zr_cleanup_result_147 { __zr_result_145 = ::std::result::Result::Err(__zr_cleanup_failure_148); }
                        match __zr_result_145 {
                            Ok(__zr_tmp_142) => {
                                __zr_tmp_142
                            },
                            Err(__zr_tmp_143) => {
                                ::std::panic::resume_unwind(__zr_tmp_143)
                            },
                        }
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_149) = __zr_cleanup_result_137 { __zr_result_135 = ::std::result::Result::Err(__zr_cleanup_failure_149); }
                match __zr_result_135 {
                    Ok(__zr_tmp_132) => {
                        __zr_tmp_132
                    },
                    Err(__zr_tmp_133) => {
                        ::std::panic::resume_unwind(__zr_tmp_133)
                    },
                }
            }
        };
        '__zr_label_static: for i in 0..1 {
            break '__zr_label_static;
        }
    }));
    let __zr_failed_154 = __zr_result_153.is_err();
    let mut __zr_cleanup_result_155: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some(()) = __zr_pending_36.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_155, __zr_failed_154, || {
            println!("{}", (*__zr_live_27));
        });
    }
    if let ::std::option::Option::Some(()) = __zr_pending_35.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_155, __zr_failed_154, || {
            println!("{}", (*__zr_live_26));
        });
    }
    if let ::std::option::Option::Some(()) = __zr_pending_34.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_155, __zr_failed_154, || {
            println!("{}", (*__zr_live_25));
        });
    }
    if let ::std::option::Option::Some(()) = __zr_pending_33.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_155, __zr_failed_154, || {
            println!("tupla {} {}", (*__zr_live_23), (*__zr_live_24));
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_156) = __zr_cleanup_result_155 { __zr_result_153 = ::std::result::Result::Err(__zr_cleanup_failure_156); }
    match __zr_result_153 {
        Ok(__zr_tmp_150) => {
            __zr_tmp_150
        },
        Err(__zr_tmp_151) => {
            ::std::panic::resume_unwind(__zr_tmp_151)
        },
    }
}
