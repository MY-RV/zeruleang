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
            { let __zr_tmp_21 = 2; let __zr_tmp_22 = &mut (*(xs)); __zr_tmp_22.push(__zr_tmp_21);  };
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_23) = __zr_cleanup_result_20 { __zr_result_18 = ::std::result::Result::Err(__zr_cleanup_failure_23); }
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
    let mut __zr_live_24: crate::zr_rt::Live<String> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_25: crate::zr_rt::Live<i32> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_26: crate::zr_rt::Live<String> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_27: crate::zr_rt::Live<String> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_28: crate::zr_rt::Live<String> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_29: crate::zr_rt::Live<String> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_30: crate::zr_rt::Live<Vec<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_31: crate::zr_rt::Live<Counter> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_pending_34: ::std::option::Option<()> = ::std::option::Option::None;
    let mut __zr_pending_35: ::std::option::Option<()> = ::std::option::Option::None;
    let mut __zr_pending_36: ::std::option::Option<()> = ::std::option::Option::None;
    let mut __zr_pending_37: ::std::option::Option<()> = ::std::option::Option::None;
    let __zr_once_153 = crate::zr_rt::Once;
    let mut __zr_result_154 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
        ::std::mem::drop(__zr_once_153);
        let (__zr_tmp_39, __zr_tmp_40) = pair();
        __zr_live_24.0 = ::std::option::Option::Some(__zr_tmp_39);
        __zr_live_25.0 = ::std::option::Option::Some(__zr_tmp_40);
        __zr_pending_34 = ::std::option::Option::Some(());
        __zr_live_26.0 = ::std::option::Option::Some(String::from("grupo"));
        __zr_pending_35 = ::std::option::Option::Some(());
        __zr_live_27.0 = ::std::option::Option::Some(String::from("primero"));
        __zr_pending_36 = ::std::option::Option::Some(());
        __zr_live_28.0 = ::std::option::Option::Some(String::from("segundo"));
        __zr_pending_37 = ::std::option::Option::Some(());
        __zr_live_29.0 = ::std::option::Option::Some(String::from("vivo"));
        {
            '__zr_blk_41: {
                let mut __zr_pending_44: ::std::option::Option<()> = ::std::option::Option::None;
                let __zr_once_48 = crate::zr_rt::Once;
                let mut __zr_result_49 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    ::std::mem::drop(__zr_once_48);
                    __zr_pending_44 = ::std::option::Option::Some(());
                }));
                let __zr_failed_50 = __zr_result_49.is_err();
                let mut __zr_cleanup_result_51: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_44.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_51, __zr_failed_50, || {
                        let taken: String = (*__zr_live_29).clone();
                        println!("{}", taken);
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_52) = __zr_cleanup_result_51 { __zr_result_49 = ::std::result::Result::Err(__zr_cleanup_failure_52); }
                match __zr_result_49 {
                    Ok(__zr_tmp_46) => {
                        __zr_tmp_46
                    },
                    Err(__zr_tmp_47) => {
                        ::std::panic::resume_unwind(__zr_tmp_47)
                    },
                }
            }
        };
        println!("{}", (*__zr_live_29));
        __zr_live_30.0 = ::std::option::Option::Some(vec![1]);
        add(&mut (*__zr_live_30));
        println!("{}", (((*__zr_live_30)).len()));
        __zr_live_31.0 = ::std::option::Option::Some(Counter { value: 0 });
        (*__zr_live_31).finish();
        println!("{}", (*__zr_live_31).value);
        {
            enum __zr_actions_54<P0> {
                Action0(P0),
            }
            let mut __zr_pending_55: ::std::vec::Vec<__zr_actions_54<(i32,)>> = ::std::vec::Vec::new();
            let __zr_once_59 = crate::zr_rt::Once;
            let mut __zr_result_60 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_59);
                'all: for i in 0..3 {
                    __zr_pending_55.push(__zr_actions_54::Action0((i,)));
                }
            }));
            let __zr_failed_61 = __zr_result_60.is_err();
            let mut __zr_cleanup_result_62: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            while let ::std::option::Option::Some(__zr_action_63) = __zr_pending_55.pop() {
                match __zr_action_63 {
                    __zr_actions_54::Action0((mut __zr_deferred_53,)) => {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_62, __zr_failed_61, || {
                            let mut __zr_deferred_53 = __zr_deferred_53;
                            println!("índice {}", __zr_deferred_53);
                        });
                    }
                }
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_64) = __zr_cleanup_result_62 { __zr_result_60 = ::std::result::Result::Err(__zr_cleanup_failure_64); }
            match __zr_result_60 {
                Ok(__zr_tmp_57) => {
                    __zr_tmp_57
                },
                Err(__zr_tmp_58) => {
                    ::std::panic::resume_unwind(__zr_tmp_58)
                },
            }
        }
        {
            enum __zr_actions_66<P0> {
                Action0(P0),
            }
            let mut __zr_pending_67: ::std::vec::Vec<__zr_actions_66<(String,)>> = ::std::vec::Vec::new();
            let __zr_once_71 = crate::zr_rt::Once;
            let mut __zr_result_72 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_71);
                'words: for word in (&(vec![String::from("a"), String::from("b")])).iter() {
                    __zr_pending_67.push(__zr_actions_66::Action0((word.to_string(),)));
                }
            }));
            let __zr_failed_73 = __zr_result_72.is_err();
            let mut __zr_cleanup_result_74: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            while let ::std::option::Option::Some(__zr_action_75) = __zr_pending_67.pop() {
                match __zr_action_75 {
                    __zr_actions_66::Action0((mut __zr_deferred_65,)) => {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_74, __zr_failed_73, || {
                            let mut __zr_deferred_65 = __zr_deferred_65;
                            println!("{}", __zr_deferred_65);
                        });
                    }
                }
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_76) = __zr_cleanup_result_74 { __zr_result_72 = ::std::result::Result::Err(__zr_cleanup_failure_76); }
            match __zr_result_72 {
                Ok(__zr_tmp_69) => {
                    __zr_tmp_69
                },
                Err(__zr_tmp_70) => {
                    ::std::panic::resume_unwind(__zr_tmp_70)
                },
            }
        }
        {
            enum __zr_actions_78<P0> {
                Action0(P0),
            }
            let mut __zr_pending_79: ::std::vec::Vec<__zr_actions_78<(String,)>> = ::std::vec::Vec::new();
            let __zr_once_83 = crate::zr_rt::Once;
            let mut __zr_result_84 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_83);
                'direct: for i in 0..2 {
                    let temp: String = format!("local {}", i);
                    __zr_pending_79.push(__zr_actions_78::Action0((temp,)));
                }
            }));
            let __zr_failed_85 = __zr_result_84.is_err();
            let mut __zr_cleanup_result_86: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            while let ::std::option::Option::Some(__zr_action_87) = __zr_pending_79.pop() {
                match __zr_action_87 {
                    __zr_actions_78::Action0((mut __zr_deferred_77,)) => {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_86, __zr_failed_85, || {
                            let mut __zr_deferred_77 = __zr_deferred_77;
                            println!("{}", __zr_deferred_77);
                        });
                    }
                }
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_88) = __zr_cleanup_result_86 { __zr_result_84 = ::std::result::Result::Err(__zr_cleanup_failure_88); }
            match __zr_result_84 {
                Ok(__zr_tmp_81) => {
                    __zr_tmp_81
                },
                Err(__zr_tmp_82) => {
                    ::std::panic::resume_unwind(__zr_tmp_82)
                },
            }
        }
        {
            '__zr_blk_89: {
                let mut __zr_live_90: crate::zr_rt::Live<String> = crate::zr_rt::Live(::std::option::Option::None);
                let mut __zr_pending_93: ::std::option::Option<()> = ::std::option::Option::None;
                enum __zr_flow_94<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                let __zr_once_97 = crate::zr_rt::Once;
                let mut __zr_result_98 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_94<(), ()> {
                    ::std::mem::drop(__zr_once_97);
                    __zr_flow_94::Value({
                        __zr_live_90.0 = ::std::option::Option::Some(String::from("etiqueta"));
                        __zr_pending_93 = ::std::option::Option::Some(());
                        return __zr_flow_94::Exit0(());
                    })
                }));
                let __zr_failed_99 = __zr_result_98.is_err();
                let mut __zr_cleanup_result_100: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_93.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_100, __zr_failed_99, || {
                        println!("{}", (*__zr_live_90));
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_101) = __zr_cleanup_result_100 { __zr_result_98 = ::std::result::Result::Err(__zr_cleanup_failure_101); }
                match __zr_result_98 {
                    Ok(__zr_flow_94::Value(__zr_tmp_95)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_94::Exit0(__zr_tmp_95)) => {
                        break '__zr_blk_89;
                    },
                    Err(__zr_tmp_96) => {
                        ::std::panic::resume_unwind(__zr_tmp_96)
                    },
                }
            }
        };
        {
            '__zr_blk_102: {
                enum __zr_actions_104<P0> {
                    Action0(P0),
                }
                let mut __zr_pending_105: ::std::vec::Vec<__zr_actions_104<(String,)>> = ::std::vec::Vec::new();
                enum __zr_flow_106<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                let __zr_once_109 = crate::zr_rt::Once;
                let mut __zr_result_110 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_106<(), ()> {
                    ::std::mem::drop(__zr_once_109);
                    __zr_flow_106::Value({
                        if true {
                            let localIf: String = String::from("if");
                            __zr_pending_105.push(__zr_actions_104::Action0((localIf,)));
                            return __zr_flow_106::Exit0(());
                        }
                    })
                }));
                let __zr_failed_111 = __zr_result_110.is_err();
                let mut __zr_cleanup_result_112: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                while let ::std::option::Option::Some(__zr_action_113) = __zr_pending_105.pop() {
                    match __zr_action_113 {
                        __zr_actions_104::Action0((mut __zr_deferred_103,)) => {
                            crate::zr_rt::cleanup(&mut __zr_cleanup_result_112, __zr_failed_111, || {
                                let mut __zr_deferred_103 = __zr_deferred_103;
                                println!("{}", __zr_deferred_103);
                            });
                        }
                    }
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_114) = __zr_cleanup_result_112 { __zr_result_110 = ::std::result::Result::Err(__zr_cleanup_failure_114); }
                match __zr_result_110 {
                    Ok(__zr_flow_106::Value(__zr_tmp_107)) => {
                        __zr_tmp_107
                    },
                    Ok(__zr_flow_106::Exit0(__zr_tmp_107)) => {
                        break '__zr_blk_102;
                    },
                    Err(__zr_tmp_108) => {
                        ::std::panic::resume_unwind(__zr_tmp_108)
                    },
                }
            }
        };
        {
            enum __zr_actions_116<P0> {
                Action0(P0),
            }
            let mut __zr_pending_117: ::std::vec::Vec<__zr_actions_116<(String,)>> = ::std::vec::Vec::new();
            let __zr_once_122 = crate::zr_rt::Once;
            let mut __zr_result_123 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_122);
                '__zr_blk_119: {
                    match 1 {
                        1 => {
                            let localSwitch: String = String::from("switch");
                            __zr_pending_117.push(__zr_actions_116::Action0((localSwitch,)));
                            break '__zr_blk_119;
                        },
                        _ => {
                            println!("no");
                        },
                    }
                }
            }));
            let __zr_failed_124 = __zr_result_123.is_err();
            let mut __zr_cleanup_result_125: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            while let ::std::option::Option::Some(__zr_action_126) = __zr_pending_117.pop() {
                match __zr_action_126 {
                    __zr_actions_116::Action0((mut __zr_deferred_115,)) => {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_125, __zr_failed_124, || {
                            let mut __zr_deferred_115 = __zr_deferred_115;
                            println!("{}", __zr_deferred_115);
                        });
                    }
                }
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_127) = __zr_cleanup_result_125 { __zr_result_123 = ::std::result::Result::Err(__zr_cleanup_failure_127); }
            match __zr_result_123 {
                Ok(__zr_tmp_120) => {
                    __zr_tmp_120
                },
                Err(__zr_tmp_121) => {
                    ::std::panic::resume_unwind(__zr_tmp_121)
                },
            }
        }
        {
            '__zr_blk_128: {
                let mut __zr_pending_131: ::std::option::Option<()> = ::std::option::Option::None;
                let __zr_once_135 = crate::zr_rt::Once;
                let mut __zr_result_136 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    ::std::mem::drop(__zr_once_135);
                    __zr_pending_131 = ::std::option::Option::Some(());
                }));
                let __zr_failed_137 = __zr_result_136.is_err();
                let mut __zr_cleanup_result_138: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_131.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_138, __zr_failed_137, || {
                        let mut __zr_pending_141: ::std::option::Option<()> = ::std::option::Option::None;
                        let __zr_once_145 = crate::zr_rt::Once;
                        let mut __zr_result_146 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                            ::std::mem::drop(__zr_once_145);
                            __zr_pending_141 = ::std::option::Option::Some(());
                            println!("externo");
                        }));
                        let __zr_failed_147 = __zr_result_146.is_err();
                        let mut __zr_cleanup_result_148: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                        if let ::std::option::Option::Some(()) = __zr_pending_141.take() {
                            crate::zr_rt::cleanup(&mut __zr_cleanup_result_148, __zr_failed_147, || {
                                println!("interno");
                            });
                        }
                        if let ::std::result::Result::Err(__zr_cleanup_failure_149) = __zr_cleanup_result_148 { __zr_result_146 = ::std::result::Result::Err(__zr_cleanup_failure_149); }
                        match __zr_result_146 {
                            Ok(__zr_tmp_143) => {
                                __zr_tmp_143
                            },
                            Err(__zr_tmp_144) => {
                                ::std::panic::resume_unwind(__zr_tmp_144)
                            },
                        }
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_150) = __zr_cleanup_result_138 { __zr_result_136 = ::std::result::Result::Err(__zr_cleanup_failure_150); }
                match __zr_result_136 {
                    Ok(__zr_tmp_133) => {
                        __zr_tmp_133
                    },
                    Err(__zr_tmp_134) => {
                        ::std::panic::resume_unwind(__zr_tmp_134)
                    },
                }
            }
        };
        '__zr_label_static: for i in 0..1 {
            break '__zr_label_static;
        }
    }));
    let __zr_failed_155 = __zr_result_154.is_err();
    let mut __zr_cleanup_result_156: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some(()) = __zr_pending_37.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_156, __zr_failed_155, || {
            println!("{}", (*__zr_live_28));
        });
    }
    if let ::std::option::Option::Some(()) = __zr_pending_36.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_156, __zr_failed_155, || {
            println!("{}", (*__zr_live_27));
        });
    }
    if let ::std::option::Option::Some(()) = __zr_pending_35.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_156, __zr_failed_155, || {
            println!("{}", (*__zr_live_26));
        });
    }
    if let ::std::option::Option::Some(()) = __zr_pending_34.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_156, __zr_failed_155, || {
            println!("tupla {} {}", (*__zr_live_24), (*__zr_live_25));
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_157) = __zr_cleanup_result_156 { __zr_result_154 = ::std::result::Result::Err(__zr_cleanup_failure_157); }
    match __zr_result_154 {
        Ok(__zr_tmp_151) => {
            __zr_tmp_151
        },
        Err(__zr_tmp_152) => {
            ::std::panic::resume_unwind(__zr_tmp_152)
        },
    }
}
