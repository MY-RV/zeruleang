#![forbid(unsafe_code)]
// Generado por zer desde defer_safe.zr. No editar.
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

#[derive(Clone, Copy)]
struct Counter {
    n: i32,
}

fn finish(value: &mut Counter) -> i32 {
    let mut __zr_pending_2: ::std::option::Option<()> = ::std::option::Option::None;
    enum __zr_flow_3<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    let __zr_once_6 = crate::zr_rt::Once;
    let mut __zr_result_7 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_3<(), i32> {
        ::std::mem::drop(__zr_once_6);
        __zr_flow_3::Value({
            __zr_pending_2 = ::std::option::Option::Some(());
            return __zr_flow_3::Exit0(value.n);
        })
    }));
    let __zr_failed_8 = __zr_result_7.is_err();
    let mut __zr_cleanup_result_9: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some(()) = __zr_pending_2.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_9, __zr_failed_8, || {
            value.n += 10;
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_10) = __zr_cleanup_result_9 { crate::zr_rt::cleanup_failed(&mut __zr_result_7, __zr_cleanup_failure_10); }
    match __zr_result_7 {
        Ok(__zr_flow_3::Value(__zr_tmp_4)) => {
            unreachable!()
        },
        Ok(__zr_flow_3::Exit0(__zr_tmp_4)) => {
            return __zr_tmp_4;
        },
        Err(__zr_tmp_5) => {
            ::std::panic::resume_unwind(__zr_tmp_5)
        },
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut __zr_live_11: crate::zr_rt::Live<i32> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_pending_14: ::std::option::Option<()> = ::std::option::Option::None;
    let __zr_once_59 = crate::zr_rt::Once;
    let mut __zr_result_60 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
        ::std::mem::drop(__zr_once_59);
        __zr_live_11.0 = ::std::option::Option::Some(1);
        __zr_pending_14 = ::std::option::Option::Some(());
        (*__zr_live_11) += (*__zr_live_11);
        '__zr_blk_16: for i in 0..3 {
            let mut __zr_pending_19: ::std::option::Option<()> = ::std::option::Option::None;
            enum __zr_flow_20<Value, Exit0, Exit1> {
                Value(Value),
                Exit0(Exit0),
                Exit1(Exit1),
            }
            let __zr_once_23 = crate::zr_rt::Once;
            let mut __zr_result_24 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_20<(), (), ()> {
                ::std::mem::drop(__zr_once_23);
                __zr_flow_20::Value({
                    __zr_pending_19 = ::std::option::Option::Some(());
                    if i == 0 {
                        return __zr_flow_20::Exit0(());
                    }
                    if i == 2 {
                        return __zr_flow_20::Exit1(());
                    }
                    (*__zr_live_11) += 10;
                })
            }));
            let __zr_failed_25 = __zr_result_24.is_err();
            let mut __zr_cleanup_result_26: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some(()) = __zr_pending_19.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_26, __zr_failed_25, || {
                    (*__zr_live_11) += 1;
                    println!("iteration {} {}", i, (*__zr_live_11));
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_27) = __zr_cleanup_result_26 { crate::zr_rt::cleanup_failed(&mut __zr_result_24, __zr_cleanup_failure_27); }
            match __zr_result_24 {
                Ok(__zr_flow_20::Value(__zr_tmp_21)) => {
                    __zr_tmp_21
                },
                Ok(__zr_flow_20::Exit0(__zr_tmp_21)) => {
                    continue '__zr_blk_16;
                },
                Ok(__zr_flow_20::Exit1(__zr_tmp_21)) => {
                    break '__zr_blk_16;
                },
                Err(__zr_tmp_22) => {
                    ::std::panic::resume_unwind(__zr_tmp_22)
                },
            }
        }
        {
            '__zr_blk_28: {
                enum __zr_actions_30<P0> {
                    Action0(P0),
                }
                let mut __zr_pending_31: ::std::vec::Vec<__zr_actions_30<(i32,)>> = ::std::vec::Vec::new();
                let __zr_once_36 = crate::zr_rt::Once;
                let mut __zr_result_37 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    ::std::mem::drop(__zr_once_36);
                    '__zr_blk_33: for i in 0..3 {
                        __zr_pending_31.push(__zr_actions_30::Action0((i,)));
                    }
                    __zr_live_11.0 = ::std::option::Option::Some(20);
                }));
                let __zr_failed_38 = __zr_result_37.is_err();
                let mut __zr_cleanup_result_39: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                while let ::std::option::Option::Some(__zr_action_40) = __zr_pending_31.pop() {
                    match __zr_action_40 {
                        __zr_actions_30::Action0((mut __zr_deferred_29,)) => {
                            crate::zr_rt::cleanup(&mut __zr_cleanup_result_39, __zr_failed_38, || {
                                let mut __zr_deferred_29 = __zr_deferred_29;
                                println!("queued {} {}", __zr_deferred_29, (*__zr_live_11));
                                (*__zr_live_11) += 1;
                            });
                        }
                    }
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_41) = __zr_cleanup_result_39 { crate::zr_rt::cleanup_failed(&mut __zr_result_37, __zr_cleanup_failure_41); }
                match __zr_result_37 {
                    Ok(__zr_tmp_34) => {
                        __zr_tmp_34
                    },
                    Err(__zr_tmp_35) => {
                        ::std::panic::resume_unwind(__zr_tmp_35)
                    },
                }
            }
        };
        let mut value: Counter = Counter { n: 5 };
        println!("{}", finish(&mut value));
        println!("{}", value.n);
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_43: {
                    let mut __zr_pending_46: ::std::option::Option<()> = ::std::option::Option::None;
                    let __zr_once_50 = crate::zr_rt::Once;
                    let mut __zr_result_51 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        ::std::mem::drop(__zr_once_50);
                        __zr_pending_46 = ::std::option::Option::Some(());
                        __zr_live_11.0 = ::std::option::Option::Some(30);
                        crate::zr_rt::fail(&("body").to_string());
                    }));
                    let __zr_failed_52 = __zr_result_51.is_err();
                    let mut __zr_cleanup_result_53: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                    if let ::std::option::Option::Some(()) = __zr_pending_46.take() {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_53, __zr_failed_52, || {
                            (*__zr_live_11) += 1;
                            println!("panic {}", (*__zr_live_11));
                        });
                    }
                    if let ::std::result::Result::Err(__zr_cleanup_failure_54) = __zr_cleanup_result_53 { crate::zr_rt::cleanup_failed(&mut __zr_result_51, __zr_cleanup_failure_54); }
                    match __zr_result_51 {
                        Ok(__zr_tmp_48) => {
                            __zr_tmp_48
                        },
                        Err(__zr_tmp_49) => {
                            ::std::panic::resume_unwind(__zr_tmp_49)
                        },
                    }
                }
            })) {
                Ok(__zr_tmp_55) => {
                    __zr_tmp_55
                },
                Err(__zr_tmp_56) => {
                    let mut e = crate::zr_rt::caught_error(__zr_tmp_56);
                    '__zr_blk_43: {
                        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                    }
                },
            }
        };
    }));
    let __zr_failed_61 = __zr_result_60.is_err();
    let mut __zr_cleanup_result_62: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some(()) = __zr_pending_14.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_62, __zr_failed_61, || {
            println!("main {}", (*__zr_live_11));
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_63) = __zr_cleanup_result_62 { crate::zr_rt::cleanup_failed(&mut __zr_result_60, __zr_cleanup_failure_63); }
    match __zr_result_60 {
        Ok(__zr_tmp_57) => {
            __zr_tmp_57
        },
        Err(__zr_tmp_58) => {
            ::std::panic::resume_unwind(__zr_tmp_58)
        },
    }
}
