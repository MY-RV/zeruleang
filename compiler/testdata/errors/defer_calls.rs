#![forbid(unsafe_code)]
// Generado por zer desde defer_calls.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

pub(crate) trait ZrErrorTrait: 'static {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait>;
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait;
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait;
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
    pub(super) fn caught_error(payload: ::std::boxed::Box<dyn ::std::any::Any + Send>) -> super::ZrError {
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
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(action)) {
            Err(error) if !original_failure => *result = Err(error),
            _ => {}
        }
    }
}

#[derive(Clone, Copy)]
struct Counter {
    n: i32,
}

impl Counter {
    fn bump(&mut self) {
        self.n += 1;
    }
}

fn input(n: i32) -> i32 {
    println!("input {}", n);
    return n;
}

fn finish(n: i32) -> i32 {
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
            println!("finish {}", n);
            return __zr_flow_3::Exit0(n);
        })
    }));
    let __zr_failed_8 = __zr_result_7.is_err();
    let mut __zr_cleanup_result_9: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some(()) = __zr_pending_2.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_9, __zr_failed_8, || {
            println!("callee defer {}", n);
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_10) = __zr_cleanup_result_9 { __zr_result_7 = ::std::result::Result::Err(__zr_cleanup_failure_10); }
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

fn failure() {
    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
        crate::zr_rt::fail(&("rescued cleanup").to_string());
    })) {
        Ok(__zr_tmp_12) => {
            __zr_tmp_12
        },
        Err(__zr_tmp_13) => {
            let mut e = crate::zr_rt::caught_error(__zr_tmp_13);
            println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
        },
    }
}

fn update(value: &mut Counter) {
    value.bump();
}

fn borrowed(value: &mut Counter) {
    let mut __zr_pending_16: ::std::option::Option<()> = ::std::option::Option::None;
    let __zr_once_20 = crate::zr_rt::Once;
    let mut __zr_result_21 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
        ::std::mem::drop(__zr_once_20);
        __zr_pending_16 = ::std::option::Option::Some(());
    }));
    let __zr_failed_22 = __zr_result_21.is_err();
    let mut __zr_cleanup_result_23: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some(()) = __zr_pending_16.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_23, __zr_failed_22, || {
            value.bump();
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_24) = __zr_cleanup_result_23 { __zr_result_21 = ::std::result::Result::Err(__zr_cleanup_failure_24); }
    match __zr_result_21 {
        Ok(__zr_tmp_18) => {
            __zr_tmp_18
        },
        Err(__zr_tmp_19) => {
            ::std::panic::resume_unwind(__zr_tmp_19)
        },
    }
}

fn mutable() {
    let mut __zr_live_25: crate::zr_rt::Live<Counter> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_pending_28: ::std::option::Option<()> = ::std::option::Option::None;
    let mut __zr_pending_29: ::std::option::Option<()> = ::std::option::Option::None;
    let mut __zr_pending_30: ::std::option::Option<()> = ::std::option::Option::None;
    let __zr_once_34 = crate::zr_rt::Once;
    let mut __zr_result_35 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
        ::std::mem::drop(__zr_once_34);
        __zr_live_25.0 = ::std::option::Option::Some(Counter { n: 0 });
        borrowed(&mut (*__zr_live_25));
        __zr_pending_28 = ::std::option::Option::Some(());
        __zr_pending_29 = ::std::option::Option::Some(());
        __zr_pending_30 = ::std::option::Option::Some(());
    }));
    let __zr_failed_36 = __zr_result_35.is_err();
    let mut __zr_cleanup_result_37: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some(()) = __zr_pending_30.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_37, __zr_failed_36, || {
            update(&mut (*__zr_live_25));
        });
    }
    if let ::std::option::Option::Some(()) = __zr_pending_29.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_37, __zr_failed_36, || {
            (*__zr_live_25).bump();
        });
    }
    if let ::std::option::Option::Some(()) = __zr_pending_28.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_37, __zr_failed_36, || {
            println!("counter {}", (*__zr_live_25).n);
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_38) = __zr_cleanup_result_37 { __zr_result_35 = ::std::result::Result::Err(__zr_cleanup_failure_38); }
    match __zr_result_35 {
        Ok(__zr_tmp_32) => {
            __zr_tmp_32
        },
        Err(__zr_tmp_33) => {
            ::std::panic::resume_unwind(__zr_tmp_33)
        },
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut __zr_live_45: crate::zr_rt::Live<::std::boxed::Box<dyn Fn(i32) -> () + '_>> = crate::zr_rt::Live(::std::option::Option::None);
    enum __zr_actions_46<P0, P1, P2, P3, P4, P5> {
        Action0(P0),
        Action1(P1),
        Action2(P2),
        Action3(P3),
        Action4(P4),
        Action5(P5),
    }
    let mut __zr_pending_47: ::std::vec::Vec<__zr_actions_46<(i32,), (i32,), (), (String,), (::std::boxed::Box<dyn Fn(i32) -> () + '_>, i32), (String,)>> = ::std::vec::Vec::new();
    let __zr_once_64 = crate::zr_rt::Once;
    let mut __zr_result_65 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
        ::std::mem::drop(__zr_once_64);
        mutable();
        let mut __zr_task_arg_19 = input(1);
        __zr_pending_47.push(__zr_actions_46::Action0((__zr_task_arg_19,)));
        let mut __zr_task_arg_22 = input(2);
        __zr_pending_47.push(__zr_actions_46::Action1((__zr_task_arg_22,)));
        __zr_pending_47.push(__zr_actions_46::Action2(()));
        {
            '__zr_blk_49: {
                let mut __zr_pending_53: ::std::option::Option<(String,)> = ::std::option::Option::None;
                let __zr_once_57 = crate::zr_rt::Once;
                let mut __zr_result_58 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    ::std::mem::drop(__zr_once_57);
                    let mut __zr_task_arg_29 = String::from("scope cleanup");
                    __zr_pending_53 = ::std::option::Option::Some((__zr_task_arg_29,));
                    let mut __zr_task_arg_32 = String::from("main cleanup");
                    __zr_pending_47.push(__zr_actions_46::Action3((__zr_task_arg_32,)));
                    println!("scope");
                }));
                let __zr_failed_59 = __zr_result_58.is_err();
                let mut __zr_cleanup_result_60: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some((mut __zr_deferred_50,)) = __zr_pending_53.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_60, __zr_failed_59, || {
                        let mut __zr_deferred_50 = __zr_deferred_50;
                        println!("{}", __zr_deferred_50);
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_61) = __zr_cleanup_result_60 { __zr_result_58 = ::std::result::Result::Err(__zr_cleanup_failure_61); }
                match __zr_result_58 {
                    Ok(__zr_tmp_55) => {
                        __zr_tmp_55
                    },
                    Err(__zr_tmp_56) => {
                        ::std::panic::resume_unwind(__zr_tmp_56)
                    },
                }
            }
        };
        __zr_live_45.0 = ::std::option::Option::Some(::std::boxed::Box::new(move |x: i32| {
            println!("{}", x);
        }));
        let mut __zr_task_arg_35 = __zr_live_45.0.take().unwrap();
        let mut __zr_task_arg_36 = input(3);
        __zr_pending_47.push(__zr_actions_46::Action4((__zr_task_arg_35, __zr_task_arg_36)));
        let mut __zr_task_arg_39 = String::from("last");
        __zr_pending_47.push(__zr_actions_46::Action5((__zr_task_arg_39,)));
        println!("body");
    }));
    let __zr_failed_66 = __zr_result_65.is_err();
    let mut __zr_cleanup_result_67: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    while let ::std::option::Option::Some(__zr_action_68) = __zr_pending_47.pop() {
        match __zr_action_68 {
            __zr_actions_46::Action0((mut __zr_deferred_39,)) => {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_67, __zr_failed_66, || {
                    let mut __zr_deferred_39 = __zr_deferred_39;
                    finish(__zr_deferred_39);
                });
            }
            __zr_actions_46::Action1((mut __zr_deferred_40,)) => {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_67, __zr_failed_66, || {
                    let mut __zr_deferred_40 = __zr_deferred_40;
                    finish(__zr_deferred_40);
                });
            }
            __zr_actions_46::Action2(()) => {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_67, __zr_failed_66, || {
                    failure();
                });
            }
            __zr_actions_46::Action3((mut __zr_deferred_41,)) => {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_67, __zr_failed_66, || {
                    let mut __zr_deferred_41 = __zr_deferred_41;
                    println!("{}", __zr_deferred_41);
                });
            }
            __zr_actions_46::Action4((mut __zr_deferred_42, mut __zr_deferred_43)) => {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_67, __zr_failed_66, || {
                    let mut __zr_deferred_42 = __zr_deferred_42;
                    let mut __zr_deferred_43 = __zr_deferred_43;
                    (__zr_deferred_42)(__zr_deferred_43);
                });
            }
            __zr_actions_46::Action5((mut __zr_deferred_44,)) => {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_67, __zr_failed_66, || {
                    let mut __zr_deferred_44 = __zr_deferred_44;
                    println!("{}", __zr_deferred_44);
                });
            }
        }
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_69) = __zr_cleanup_result_67 { __zr_result_65 = ::std::result::Result::Err(__zr_cleanup_failure_69); }
    match __zr_result_65 {
        Ok(__zr_tmp_62) => {
            __zr_tmp_62
        },
        Err(__zr_tmp_63) => {
            ::std::panic::resume_unwind(__zr_tmp_63)
        },
    }
}
