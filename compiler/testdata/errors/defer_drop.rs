#![forbid(unsafe_code)]
// Generado por zer desde defer_drop.zr. No editar.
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
    pub(super) struct Failure { pub message: ::std::string::String }
    pub(super) fn fail(message: &str) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string() })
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
        ::std::panic::set_hook(::std::boxed::Box::new(|_| {}));
        if let Err(error) = ::std::panic::catch_unwind(main) {
            eprintln!("limitación: {}", message(error.as_ref()));
            ::std::process::exit(1);
        }
    }
    pub(super) fn message(payload: &(dyn ::std::any::Any + Send)) -> ::std::string::String {
        if let Some(chain) = payload.downcast_ref::<FailureChain>() { return format!("{}\nfallo anterior: {}", message(chain.latest.as_ref()), message(chain.previous.as_ref())); }
        if let Some(e) = payload.downcast_ref::<Failure>() { return e.message.clone(); }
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

#[derive(Clone)]
struct R {
    n: i32,
}

impl R {
    fn __zr_dispose(&self) {
        println!("drop {}", self.n);
    }
}

impl ::std::ops::Drop for R {
    fn drop(&mut self) { self.__zr_dispose(); }
}

fn salir() -> i32 {
    let mut __zr_live_0: crate::zr_rt::Live<R> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_pending_3: ::std::option::Option<()> = ::std::option::Option::None;
    let mut __zr_pending_4: ::std::option::Option<()> = ::std::option::Option::None;
    enum __zr_flow_5<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    let __zr_once_8 = crate::zr_rt::Once;
    let mut __zr_result_9 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_5<(), i32> {
        ::std::mem::drop(__zr_once_8);
        __zr_flow_5::Value({
            __zr_pending_3 = ::std::option::Option::Some(());
            __zr_live_0.0 = ::std::option::Option::Some(R { n: 1 });
            __zr_pending_4 = ::std::option::Option::Some(());
            return __zr_flow_5::Exit0((*__zr_live_0).n);
        })
    }));
    let __zr_failed_10 = __zr_result_9.is_err();
    let mut __zr_cleanup_result_11: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some(()) = __zr_pending_4.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_11, __zr_failed_10, || {
            println!("B {}", (*__zr_live_0).n);
        });
    }
    crate::zr_rt::cleanup(&mut __zr_cleanup_result_11, __zr_failed_10, || ::std::mem::drop(__zr_live_0.0.take()));
    if let ::std::option::Option::Some(()) = __zr_pending_3.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_11, __zr_failed_10, || {
            println!("A");
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_12) = __zr_cleanup_result_11 { crate::zr_rt::cleanup_failed(&mut __zr_result_9, __zr_cleanup_failure_12); }
    match __zr_result_9 {
        Ok(__zr_flow_5::Value(__zr_tmp_6)) => {
            unreachable!()
        },
        Ok(__zr_flow_5::Exit0(__zr_tmp_6)) => {
            return __zr_tmp_6;
        },
        Err(__zr_tmp_7) => {
            ::std::panic::resume_unwind(__zr_tmp_7)
        },
    }
}

fn mover() -> R {
    let mut __zr_live_13: crate::zr_rt::Live<R> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_pending_16: ::std::option::Option<()> = ::std::option::Option::None;
    let mut __zr_pending_17: ::std::option::Option<()> = ::std::option::Option::None;
    enum __zr_flow_18<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    let __zr_once_21 = crate::zr_rt::Once;
    let mut __zr_result_22 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_18<(), R> {
        ::std::mem::drop(__zr_once_21);
        __zr_flow_18::Value({
            __zr_pending_16 = ::std::option::Option::Some(());
            __zr_live_13.0 = ::std::option::Option::Some(R { n: 2 });
            __zr_pending_17 = ::std::option::Option::Some(());
            return __zr_flow_18::Exit0(__zr_live_13.0.take().unwrap());
        })
    }));
    let __zr_failed_23 = __zr_result_22.is_err();
    let mut __zr_cleanup_result_24: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some(()) = __zr_pending_17.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_24, __zr_failed_23, || {
            println!("sale");
        });
    }
    crate::zr_rt::cleanup(&mut __zr_cleanup_result_24, __zr_failed_23, || ::std::mem::drop(__zr_live_13.0.take()));
    if let ::std::option::Option::Some(()) = __zr_pending_16.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_24, __zr_failed_23, || {
            println!("movido");
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_25) = __zr_cleanup_result_24 { crate::zr_rt::cleanup_failed(&mut __zr_result_22, __zr_cleanup_failure_25); }
    match __zr_result_22 {
        Ok(__zr_flow_18::Value(__zr_tmp_19)) => {
            unreachable!()
        },
        Ok(__zr_flow_18::Exit0(__zr_tmp_19)) => {
            return __zr_tmp_19;
        },
        Err(__zr_tmp_20) => {
            ::std::panic::resume_unwind(__zr_tmp_20)
        },
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    {
        '__zr_blk_26: {
            let mut __zr_live_27: crate::zr_rt::Live<R> = crate::zr_rt::Live(::std::option::Option::None);
            let mut __zr_pending_30: ::std::option::Option<()> = ::std::option::Option::None;
            let mut __zr_pending_31: ::std::option::Option<()> = ::std::option::Option::None;
            let __zr_once_35 = crate::zr_rt::Once;
            let mut __zr_result_36 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_35);
                __zr_pending_30 = ::std::option::Option::Some(());
                __zr_live_27.0 = ::std::option::Option::Some(R { n: 0 });
                println!("{}", (*__zr_live_27).n);
                __zr_pending_31 = ::std::option::Option::Some(());
            }));
            let __zr_failed_37 = __zr_result_36.is_err();
            let mut __zr_cleanup_result_38: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some(()) = __zr_pending_31.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_38, __zr_failed_37, || {
                    println!("último");
                });
            }
            crate::zr_rt::cleanup(&mut __zr_cleanup_result_38, __zr_failed_37, || ::std::mem::drop(__zr_live_27.0.take()));
            if let ::std::option::Option::Some(()) = __zr_pending_30.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_38, __zr_failed_37, || {
                    println!("primero");
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_39) = __zr_cleanup_result_38 { crate::zr_rt::cleanup_failed(&mut __zr_result_36, __zr_cleanup_failure_39); }
            match __zr_result_36 {
                Ok(__zr_tmp_33) => {
                    __zr_tmp_33
                },
                Err(__zr_tmp_34) => {
                    ::std::panic::resume_unwind(__zr_tmp_34)
                },
            }
        }
    };
    println!("{}", salir());
    {
        '__zr_blk_40: {
            let y: R = mover();
            println!("{}", y.n);
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_42: {
                let mut __zr_pending_45: ::std::option::Option<()> = ::std::option::Option::None;
                let __zr_once_49 = crate::zr_rt::Once;
                let mut __zr_result_50 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    ::std::mem::drop(__zr_once_49);
                    __zr_pending_45 = ::std::option::Option::Some(());
                    let x: R = R { n: 3 };
                    println!("{}", x.n);
                    crate::zr_rt::fail(&("fallo").to_string());
                }));
                let __zr_failed_51 = __zr_result_50.is_err();
                let mut __zr_cleanup_result_52: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_45.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_52, __zr_failed_51, || {
                        println!("antes");
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_53) = __zr_cleanup_result_52 { crate::zr_rt::cleanup_failed(&mut __zr_result_50, __zr_cleanup_failure_53); }
                match __zr_result_50 {
                    Ok(__zr_tmp_47) => {
                        __zr_tmp_47
                    },
                    Err(__zr_tmp_48) => {
                        ::std::panic::resume_unwind(__zr_tmp_48)
                    },
                }
            }
        })) {
            Ok(__zr_tmp_54) => {
                __zr_tmp_54
            },
            Err(__zr_tmp_55) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_55);
                '__zr_blk_42: {
                    println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
    '__zr_blk_56: for i in (&(vec![4, 5, 6])).iter() {
        let mut __zr_live_57: crate::zr_rt::Live<R> = crate::zr_rt::Live(::std::option::Option::None);
        let mut __zr_pending_60: ::std::option::Option<()> = ::std::option::Option::None;
        let mut __zr_pending_61: ::std::option::Option<()> = ::std::option::Option::None;
        enum __zr_flow_62<Value, Exit0, Exit1> {
            Value(Value),
            Exit0(Exit0),
            Exit1(Exit1),
        }
        let __zr_once_65 = crate::zr_rt::Once;
        let mut __zr_result_66 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_62<(), (), ()> {
            ::std::mem::drop(__zr_once_65);
            __zr_flow_62::Value({
                __zr_pending_60 = ::std::option::Option::Some(());
                __zr_live_57.0 = ::std::option::Option::Some(R { n: (*i) });
                __zr_pending_61 = ::std::option::Option::Some(());
                if (*i) == 4 {
                    return __zr_flow_62::Exit0(());
                }
                return __zr_flow_62::Exit1(());
            })
        }));
        let __zr_failed_67 = __zr_result_66.is_err();
        let mut __zr_cleanup_result_68: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
        if let ::std::option::Option::Some(()) = __zr_pending_61.take() {
            crate::zr_rt::cleanup(&mut __zr_cleanup_result_68, __zr_failed_67, || {
                println!("{}", (*__zr_live_57).n);
            });
        }
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_68, __zr_failed_67, || ::std::mem::drop(__zr_live_57.0.take()));
        if let ::std::option::Option::Some(()) = __zr_pending_60.take() {
            crate::zr_rt::cleanup(&mut __zr_cleanup_result_68, __zr_failed_67, || {
                println!("vuelta");
            });
        }
        if let ::std::result::Result::Err(__zr_cleanup_failure_69) = __zr_cleanup_result_68 { crate::zr_rt::cleanup_failed(&mut __zr_result_66, __zr_cleanup_failure_69); }
        match __zr_result_66 {
            Ok(__zr_flow_62::Value(__zr_tmp_63)) => {
                unreachable!()
            },
            Ok(__zr_flow_62::Exit0(__zr_tmp_63)) => {
                continue '__zr_blk_56;
            },
            Ok(__zr_flow_62::Exit1(__zr_tmp_63)) => {
                break '__zr_blk_56;
            },
            Err(__zr_tmp_64) => {
                ::std::panic::resume_unwind(__zr_tmp_64)
            },
        }
    }
    {
        '__zr_blk_70: {
            let mut __zr_live_72: crate::zr_rt::Live<R> = crate::zr_rt::Live(::std::option::Option::None);
            enum __zr_actions_73<P0, P1, P2> {
                Action0(P0),
                Action1(P1),
                Action2(P2),
            }
            let mut __zr_pending_74: ::std::vec::Vec<__zr_actions_73<(i32,), (), ()>> = ::std::vec::Vec::new();
            let __zr_once_79 = crate::zr_rt::Once;
            let mut __zr_result_80 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_79);
                '__zr_blk_76: for i in (&(vec![7, 8])).iter() {
                    __zr_pending_74.push(__zr_actions_73::Action0(((*i),)));
                }
                __zr_live_72.0 = ::std::option::Option::Some(R { n: 9 });
                __zr_pending_74.push(__zr_actions_73::Action2(()));
                __zr_pending_74.push(__zr_actions_73::Action1(()));
            }));
            let __zr_failed_81 = __zr_result_80.is_err();
            let mut __zr_cleanup_result_82: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            while let ::std::option::Option::Some(__zr_action_83) = __zr_pending_74.pop() {
                match __zr_action_83 {
                    __zr_actions_73::Action0((mut __zr_deferred_71,)) => {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_82, __zr_failed_81, || {
                            let mut __zr_deferred_71 = __zr_deferred_71;
                            println!("{}", __zr_deferred_71);
                        });
                    }
                    __zr_actions_73::Action1(()) => {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_82, __zr_failed_81, || {
                            println!("{}", (*__zr_live_72).n);
                        });
                    }
                    __zr_actions_73::Action2(()) => {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_82, __zr_failed_81, || ::std::mem::drop(__zr_live_72.0.take()));
                    }
                }
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_84) = __zr_cleanup_result_82 { crate::zr_rt::cleanup_failed(&mut __zr_result_80, __zr_cleanup_failure_84); }
            match __zr_result_80 {
                Ok(__zr_tmp_77) => {
                    __zr_tmp_77
                },
                Err(__zr_tmp_78) => {
                    ::std::panic::resume_unwind(__zr_tmp_78)
                },
            }
        }
    };
}
