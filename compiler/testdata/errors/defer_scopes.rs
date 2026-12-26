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
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(action)) {
            Err(error) => cleanup_failed(result, error),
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
        if let ::std::result::Result::Err(__zr_cleanup_failure_10) = __zr_cleanup_result_9 { crate::zr_rt::cleanup_failed(&mut __zr_result_7, __zr_cleanup_failure_10); }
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
    if let ::std::result::Result::Err(__zr_cleanup_failure_23) = __zr_cleanup_result_20 { crate::zr_rt::cleanup_failed(&mut __zr_result_18, __zr_cleanup_failure_23); }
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
    let mut __zr_pending_31: ::std::option::Option<()> = ::std::option::Option::None;
    let mut __zr_pending_32: ::std::option::Option<()> = ::std::option::Option::None;
    let mut __zr_pending_33: ::std::option::Option<()> = ::std::option::Option::None;
    let mut __zr_pending_34: ::std::option::Option<()> = ::std::option::Option::None;
    let __zr_once_150 = crate::zr_rt::Once;
    let mut __zr_result_151 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
        ::std::mem::drop(__zr_once_150);
        let (__zr_tmp_36, __zr_tmp_37) = pair();
        __zr_live_24.0 = ::std::option::Option::Some(__zr_tmp_36);
        __zr_live_25.0 = ::std::option::Option::Some(__zr_tmp_37);
        __zr_pending_31 = ::std::option::Option::Some(());
        __zr_live_26.0 = ::std::option::Option::Some(String::from("grupo"));
        __zr_pending_32 = ::std::option::Option::Some(());
        __zr_live_27.0 = ::std::option::Option::Some(String::from("primero"));
        __zr_pending_33 = ::std::option::Option::Some(());
        __zr_live_28.0 = ::std::option::Option::Some(String::from("segundo"));
        __zr_pending_34 = ::std::option::Option::Some(());
        let source: String = String::from("vivo");
        {
            '__zr_blk_38: {
                let mut __zr_pending_41: ::std::option::Option<()> = ::std::option::Option::None;
                let __zr_once_45 = crate::zr_rt::Once;
                let mut __zr_result_46 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    ::std::mem::drop(__zr_once_45);
                    __zr_pending_41 = ::std::option::Option::Some(());
                }));
                let __zr_failed_47 = __zr_result_46.is_err();
                let mut __zr_cleanup_result_48: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_41.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_48, __zr_failed_47, || {
                        let original: String = source.clone();
                        let taken: String = original;
                        println!("{}", taken);
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_49) = __zr_cleanup_result_48 { crate::zr_rt::cleanup_failed(&mut __zr_result_46, __zr_cleanup_failure_49); }
                match __zr_result_46 {
                    Ok(__zr_tmp_43) => {
                        __zr_tmp_43
                    },
                    Err(__zr_tmp_44) => {
                        ::std::panic::resume_unwind(__zr_tmp_44)
                    },
                }
            }
        };
        println!("{}", source);
        let mut xs: Vec<i32> = vec![1];
        add(&mut xs);
        println!("{}", ((xs).len()));
        let mut counter: Counter = Counter { value: 0 };
        counter.finish();
        println!("{}", counter.value);
        {
            enum __zr_actions_51<P0> {
                Action0(P0),
            }
            let mut __zr_pending_52: ::std::vec::Vec<__zr_actions_51<(i32,)>> = ::std::vec::Vec::new();
            let __zr_once_56 = crate::zr_rt::Once;
            let mut __zr_result_57 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_56);
                'all: for i in 0..3 {
                    __zr_pending_52.push(__zr_actions_51::Action0((i,)));
                }
            }));
            let __zr_failed_58 = __zr_result_57.is_err();
            let mut __zr_cleanup_result_59: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            while let ::std::option::Option::Some(__zr_action_60) = __zr_pending_52.pop() {
                match __zr_action_60 {
                    __zr_actions_51::Action0((mut __zr_deferred_50,)) => {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_59, __zr_failed_58, || {
                            let mut __zr_deferred_50 = __zr_deferred_50;
                            println!("índice {}", __zr_deferred_50);
                        });
                    }
                }
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_61) = __zr_cleanup_result_59 { crate::zr_rt::cleanup_failed(&mut __zr_result_57, __zr_cleanup_failure_61); }
            match __zr_result_57 {
                Ok(__zr_tmp_54) => {
                    __zr_tmp_54
                },
                Err(__zr_tmp_55) => {
                    ::std::panic::resume_unwind(__zr_tmp_55)
                },
            }
        }
        {
            enum __zr_actions_63<P0> {
                Action0(P0),
            }
            let mut __zr_pending_64: ::std::vec::Vec<__zr_actions_63<(String,)>> = ::std::vec::Vec::new();
            let __zr_once_68 = crate::zr_rt::Once;
            let mut __zr_result_69 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_68);
                'words: for word in (&(vec![String::from("a"), String::from("b")])).iter() {
                    let saved: String = word.to_string();
                    __zr_pending_64.push(__zr_actions_63::Action0((saved,)));
                }
            }));
            let __zr_failed_70 = __zr_result_69.is_err();
            let mut __zr_cleanup_result_71: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            while let ::std::option::Option::Some(__zr_action_72) = __zr_pending_64.pop() {
                match __zr_action_72 {
                    __zr_actions_63::Action0((mut __zr_deferred_62,)) => {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_71, __zr_failed_70, || {
                            let mut __zr_deferred_62 = __zr_deferred_62;
                            println!("{}", __zr_deferred_62);
                        });
                    }
                }
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_73) = __zr_cleanup_result_71 { crate::zr_rt::cleanup_failed(&mut __zr_result_69, __zr_cleanup_failure_73); }
            match __zr_result_69 {
                Ok(__zr_tmp_66) => {
                    __zr_tmp_66
                },
                Err(__zr_tmp_67) => {
                    ::std::panic::resume_unwind(__zr_tmp_67)
                },
            }
        }
        {
            enum __zr_actions_75<P0> {
                Action0(P0),
            }
            let mut __zr_pending_76: ::std::vec::Vec<__zr_actions_75<(String,)>> = ::std::vec::Vec::new();
            let __zr_once_80 = crate::zr_rt::Once;
            let mut __zr_result_81 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_80);
                'direct: for i in 0..2 {
                    let temp: String = format!("local {}", i);
                    __zr_pending_76.push(__zr_actions_75::Action0((temp,)));
                }
            }));
            let __zr_failed_82 = __zr_result_81.is_err();
            let mut __zr_cleanup_result_83: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            while let ::std::option::Option::Some(__zr_action_84) = __zr_pending_76.pop() {
                match __zr_action_84 {
                    __zr_actions_75::Action0((mut __zr_deferred_74,)) => {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_83, __zr_failed_82, || {
                            let mut __zr_deferred_74 = __zr_deferred_74;
                            println!("{}", __zr_deferred_74);
                        });
                    }
                }
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_85) = __zr_cleanup_result_83 { crate::zr_rt::cleanup_failed(&mut __zr_result_81, __zr_cleanup_failure_85); }
            match __zr_result_81 {
                Ok(__zr_tmp_78) => {
                    __zr_tmp_78
                },
                Err(__zr_tmp_79) => {
                    ::std::panic::resume_unwind(__zr_tmp_79)
                },
            }
        }
        {
            '__zr_blk_86: {
                let mut __zr_live_87: crate::zr_rt::Live<String> = crate::zr_rt::Live(::std::option::Option::None);
                let mut __zr_pending_90: ::std::option::Option<()> = ::std::option::Option::None;
                enum __zr_flow_91<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                let __zr_once_94 = crate::zr_rt::Once;
                let mut __zr_result_95 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_91<(), ()> {
                    ::std::mem::drop(__zr_once_94);
                    __zr_flow_91::Value({
                        __zr_live_87.0 = ::std::option::Option::Some(String::from("etiqueta"));
                        __zr_pending_90 = ::std::option::Option::Some(());
                        return __zr_flow_91::Exit0(());
                    })
                }));
                let __zr_failed_96 = __zr_result_95.is_err();
                let mut __zr_cleanup_result_97: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_90.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_97, __zr_failed_96, || {
                        println!("{}", (*__zr_live_87));
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_98) = __zr_cleanup_result_97 { crate::zr_rt::cleanup_failed(&mut __zr_result_95, __zr_cleanup_failure_98); }
                match __zr_result_95 {
                    Ok(__zr_flow_91::Value(__zr_tmp_92)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_91::Exit0(__zr_tmp_92)) => {
                        break '__zr_blk_86;
                    },
                    Err(__zr_tmp_93) => {
                        ::std::panic::resume_unwind(__zr_tmp_93)
                    },
                }
            }
        };
        {
            '__zr_blk_99: {
                enum __zr_actions_101<P0> {
                    Action0(P0),
                }
                let mut __zr_pending_102: ::std::vec::Vec<__zr_actions_101<(String,)>> = ::std::vec::Vec::new();
                enum __zr_flow_103<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                let __zr_once_106 = crate::zr_rt::Once;
                let mut __zr_result_107 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_103<(), ()> {
                    ::std::mem::drop(__zr_once_106);
                    __zr_flow_103::Value({
                        if true {
                            let localIf: String = String::from("if");
                            __zr_pending_102.push(__zr_actions_101::Action0((localIf,)));
                            return __zr_flow_103::Exit0(());
                        }
                    })
                }));
                let __zr_failed_108 = __zr_result_107.is_err();
                let mut __zr_cleanup_result_109: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                while let ::std::option::Option::Some(__zr_action_110) = __zr_pending_102.pop() {
                    match __zr_action_110 {
                        __zr_actions_101::Action0((mut __zr_deferred_100,)) => {
                            crate::zr_rt::cleanup(&mut __zr_cleanup_result_109, __zr_failed_108, || {
                                let mut __zr_deferred_100 = __zr_deferred_100;
                                println!("{}", __zr_deferred_100);
                            });
                        }
                    }
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_111) = __zr_cleanup_result_109 { crate::zr_rt::cleanup_failed(&mut __zr_result_107, __zr_cleanup_failure_111); }
                match __zr_result_107 {
                    Ok(__zr_flow_103::Value(__zr_tmp_104)) => {
                        __zr_tmp_104
                    },
                    Ok(__zr_flow_103::Exit0(__zr_tmp_104)) => {
                        break '__zr_blk_99;
                    },
                    Err(__zr_tmp_105) => {
                        ::std::panic::resume_unwind(__zr_tmp_105)
                    },
                }
            }
        };
        {
            enum __zr_actions_113<P0> {
                Action0(P0),
            }
            let mut __zr_pending_114: ::std::vec::Vec<__zr_actions_113<(String,)>> = ::std::vec::Vec::new();
            let __zr_once_119 = crate::zr_rt::Once;
            let mut __zr_result_120 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_119);
                '__zr_blk_116: {
                    match 1 {
                        1 => {
                            let localSwitch: String = String::from("switch");
                            __zr_pending_114.push(__zr_actions_113::Action0((localSwitch,)));
                            break '__zr_blk_116;
                        },
                        _ => {
                            println!("no");
                        },
                    }
                }
            }));
            let __zr_failed_121 = __zr_result_120.is_err();
            let mut __zr_cleanup_result_122: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            while let ::std::option::Option::Some(__zr_action_123) = __zr_pending_114.pop() {
                match __zr_action_123 {
                    __zr_actions_113::Action0((mut __zr_deferred_112,)) => {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_122, __zr_failed_121, || {
                            let mut __zr_deferred_112 = __zr_deferred_112;
                            println!("{}", __zr_deferred_112);
                        });
                    }
                }
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_124) = __zr_cleanup_result_122 { crate::zr_rt::cleanup_failed(&mut __zr_result_120, __zr_cleanup_failure_124); }
            match __zr_result_120 {
                Ok(__zr_tmp_117) => {
                    __zr_tmp_117
                },
                Err(__zr_tmp_118) => {
                    ::std::panic::resume_unwind(__zr_tmp_118)
                },
            }
        }
        {
            '__zr_blk_125: {
                let mut __zr_pending_128: ::std::option::Option<()> = ::std::option::Option::None;
                let __zr_once_132 = crate::zr_rt::Once;
                let mut __zr_result_133 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    ::std::mem::drop(__zr_once_132);
                    __zr_pending_128 = ::std::option::Option::Some(());
                }));
                let __zr_failed_134 = __zr_result_133.is_err();
                let mut __zr_cleanup_result_135: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_128.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_135, __zr_failed_134, || {
                        let mut __zr_pending_138: ::std::option::Option<()> = ::std::option::Option::None;
                        let __zr_once_142 = crate::zr_rt::Once;
                        let mut __zr_result_143 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                            ::std::mem::drop(__zr_once_142);
                            __zr_pending_138 = ::std::option::Option::Some(());
                            println!("externo");
                        }));
                        let __zr_failed_144 = __zr_result_143.is_err();
                        let mut __zr_cleanup_result_145: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                        if let ::std::option::Option::Some(()) = __zr_pending_138.take() {
                            crate::zr_rt::cleanup(&mut __zr_cleanup_result_145, __zr_failed_144, || {
                                println!("interno");
                            });
                        }
                        if let ::std::result::Result::Err(__zr_cleanup_failure_146) = __zr_cleanup_result_145 { crate::zr_rt::cleanup_failed(&mut __zr_result_143, __zr_cleanup_failure_146); }
                        match __zr_result_143 {
                            Ok(__zr_tmp_140) => {
                                __zr_tmp_140
                            },
                            Err(__zr_tmp_141) => {
                                ::std::panic::resume_unwind(__zr_tmp_141)
                            },
                        }
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_147) = __zr_cleanup_result_135 { crate::zr_rt::cleanup_failed(&mut __zr_result_133, __zr_cleanup_failure_147); }
                match __zr_result_133 {
                    Ok(__zr_tmp_130) => {
                        __zr_tmp_130
                    },
                    Err(__zr_tmp_131) => {
                        ::std::panic::resume_unwind(__zr_tmp_131)
                    },
                }
            }
        };
        '__zr_label_static: for i in 0..1 {
            break '__zr_label_static;
        }
    }));
    let __zr_failed_152 = __zr_result_151.is_err();
    let mut __zr_cleanup_result_153: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some(()) = __zr_pending_34.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_153, __zr_failed_152, || {
            println!("{}", (*__zr_live_28));
        });
    }
    crate::zr_rt::cleanup(&mut __zr_cleanup_result_153, __zr_failed_152, || ::std::mem::drop(__zr_live_28.0.take()));
    if let ::std::option::Option::Some(()) = __zr_pending_33.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_153, __zr_failed_152, || {
            println!("{}", (*__zr_live_27));
        });
    }
    crate::zr_rt::cleanup(&mut __zr_cleanup_result_153, __zr_failed_152, || ::std::mem::drop(__zr_live_27.0.take()));
    if let ::std::option::Option::Some(()) = __zr_pending_32.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_153, __zr_failed_152, || {
            println!("{}", (*__zr_live_26));
        });
    }
    crate::zr_rt::cleanup(&mut __zr_cleanup_result_153, __zr_failed_152, || ::std::mem::drop(__zr_live_26.0.take()));
    if let ::std::option::Option::Some(()) = __zr_pending_31.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_153, __zr_failed_152, || {
            println!("tupla {} {}", (*__zr_live_24), (*__zr_live_25));
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_154) = __zr_cleanup_result_153 { crate::zr_rt::cleanup_failed(&mut __zr_result_151, __zr_cleanup_failure_154); }
    match __zr_result_151 {
        Ok(__zr_tmp_148) => {
            __zr_tmp_148
        },
        Err(__zr_tmp_149) => {
            ::std::panic::resume_unwind(__zr_tmp_149)
        },
    }
}
