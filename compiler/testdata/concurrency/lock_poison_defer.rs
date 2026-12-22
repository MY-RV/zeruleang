#![forbid(unsafe_code)]
// Generado por zer desde lock_poison_defer.zr. No editar.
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

fn fallar() {
    crate::zr_rt::fail(&("defer").to_string());
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let r: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(1);
    let s: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(2);
    let _: Option<ZrError> = ({
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_acquire_1: {
                let __zr_port_3 = &(r);
                let __zr_port_3 = __zr_port_3.__zr_write();
                let __zr_port_6 = &(s);
                let __zr_port_6 = __zr_port_6.__zr_read();
                let __zr_group_7 = ::zrrt::refs::Group::new(::std::vec![__zr_port_3.__zr_target(), __zr_port_6.__zr_target()]);
                let __zr_permit_8 = match __zr_group_7.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_1 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                let __zr_locked_2 = &mut *__zr_port_3.__zr_get_mut(&__zr_permit_8);
                let __zr_locked_5 = &*__zr_port_6.__zr_get(&__zr_permit_8);
                let __zr_permit_8_body = __zr_permit_8.__zr_body();
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_9: {
                        let mut __zr_pending_12: ::std::option::Option<()> = ::std::option::Option::None;
                        let __zr_once_16 = crate::zr_rt::Once;
                        let mut __zr_result_17 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                            ::std::mem::drop(__zr_once_16);
                            __zr_pending_12 = ::std::option::Option::Some(());
                            (*__zr_locked_2) += (*__zr_locked_5);
                        }));
                        let __zr_failed_18 = __zr_result_17.is_err();
                        let mut __zr_cleanup_result_19: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                        if let ::std::option::Option::Some(()) = __zr_pending_12.take() {
                            crate::zr_rt::cleanup(&mut __zr_cleanup_result_19, __zr_failed_18, || {
                                fallar();
                            });
                        }
                        if let ::std::result::Result::Err(__zr_cleanup_failure_20) = __zr_cleanup_result_19 { crate::zr_rt::cleanup_failed(&mut __zr_result_17, __zr_cleanup_failure_20); }
                        match __zr_result_17 {
                            Ok(__zr_tmp_14) => {
                                __zr_tmp_14
                            },
                            Err(__zr_tmp_15) => {
                                ::std::panic::resume_unwind(__zr_tmp_15)
                            },
                        }
                    }
                })
            }
        })) {
            Ok(__zr_tmp_21) => __zr_tmp_21,
            Err(__zr_tmp_22) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_22);
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_9: {
                        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                        let err: Option<ZrError> = ('__zr_acquire_23: {
                            let __zr_port_25 = &(r);
                            let __zr_port_25 = __zr_port_25.__zr_read();
                            let __zr_group_26 = ::zrrt::refs::Group::new(::std::vec![__zr_port_25.__zr_target()]).__zr_options(::zrrt::refs::LockOptions { immediate: false, poisoned_error: true, token: None });
                            let __zr_permit_27 = match __zr_group_26.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_23 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                            let __zr_locked_24 = &*__zr_port_25.__zr_get(&__zr_permit_27);
                            ::std::result::Result::<_, ZrError>::Ok({
                                '__zr_blk_28: {
                                    println!("no entra");
                                }
                            })
                        }).err();
                        println!("{}", (err).is_some());
                        let _: Option<ZrError> = ('__zr_acquire_29: {
                            let __zr_port_32 = &(s);
                            let __zr_port_32 = __zr_port_32.__zr_write();
                            let __zr_group_33 = ::zrrt::refs::Group::new(::std::vec![__zr_port_32.__zr_target()]).__zr_options(::zrrt::refs::LockOptions { immediate: false, poisoned_error: true, token: None });
                            let __zr_permit_34 = match __zr_group_33.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_29 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                            let __zr_locked_31 = &mut *__zr_port_32.__zr_get_mut(&__zr_permit_34);
                            let __zr_permit_34_body = __zr_permit_34.__zr_body();
                            ::std::result::Result::<_, ZrError>::Ok({
                                '__zr_blk_35: {
                                    println!("{}", (*__zr_locked_31));
                                }
                            })
                        }).err();
                    }
                })
            },
        }
    }).err();
    let _: Option<ZrError> = ('__zr_acquire_36: {
        let __zr_port_38 = &(r);
        let __zr_port_38 = __zr_port_38.__zr_read();
        let __zr_permit_39 = match __zr_port_38.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_36 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_37 = &*__zr_permit_39.__zr_get();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_40: {
                println!("{}", (*__zr_locked_37));
            }
        })
    }).err();
    let _: Option<ZrError> = ('__zr_acquire_41: {
        let __zr_port_43 = &(s);
        let __zr_port_43 = __zr_port_43.__zr_write();
        let __zr_permit_44 = match __zr_port_43.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_41 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_42 = &mut *__zr_permit_44.__zr_get_mut();
        let __zr_permit_44_body = __zr_permit_44.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_45: {
                {
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        '__zr_blk_47: {
                            let mut __zr_pending_50: ::std::option::Option<()> = ::std::option::Option::None;
                            let __zr_once_54 = crate::zr_rt::Once;
                            let mut __zr_result_55 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                                ::std::mem::drop(__zr_once_54);
                                __zr_pending_50 = ::std::option::Option::Some(());
                            }));
                            let __zr_failed_56 = __zr_result_55.is_err();
                            let mut __zr_cleanup_result_57: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                            if let ::std::option::Option::Some(()) = __zr_pending_50.take() {
                                crate::zr_rt::cleanup(&mut __zr_cleanup_result_57, __zr_failed_56, || {
                                    fallar();
                                });
                            }
                            if let ::std::result::Result::Err(__zr_cleanup_failure_58) = __zr_cleanup_result_57 { crate::zr_rt::cleanup_failed(&mut __zr_result_55, __zr_cleanup_failure_58); }
                            match __zr_result_55 {
                                Ok(__zr_tmp_52) => {
                                    __zr_tmp_52
                                },
                                Err(__zr_tmp_53) => {
                                    ::std::panic::resume_unwind(__zr_tmp_53)
                                },
                            }
                        }
                    })) {
                        Ok(__zr_tmp_59) => {
                            __zr_tmp_59
                        },
                        Err(__zr_tmp_60) => {
                            let mut e = crate::zr_rt::caught_error(__zr_tmp_60);
                            '__zr_blk_47: {
                                (*__zr_locked_42) += 2;
                            }
                        },
                    }
                };
            }
        })
    }).err();
    let _: Option<ZrError> = ('__zr_acquire_61: {
        let __zr_port_63 = &(s);
        let __zr_port_63 = __zr_port_63.__zr_read();
        let __zr_group_64 = ::zrrt::refs::Group::new(::std::vec![__zr_port_63.__zr_target()]).__zr_options(::zrrt::refs::LockOptions { immediate: false, poisoned_error: true, token: None });
        let __zr_permit_65 = match __zr_group_64.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_61 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_62 = &*__zr_port_63.__zr_get(&__zr_permit_65);
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_66: {
                println!("{}", (*__zr_locked_62));
            }
        })
    }).err();
    let _: Option<ZrError> = ('__zr_acquire_67: {
        let __zr_port_69 = &(r);
        let __zr_port_69 = __zr_port_69.__zr_write();
        let __zr_group_70 = ::zrrt::refs::Group::new(::std::vec![__zr_port_69.__zr_target()]);
        let __zr_permit_71 = match __zr_group_70.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_67 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let key = __zr_permit_71.__zr_key();
        let __zr_locked_68 = &mut *__zr_port_69.__zr_get_mut(&__zr_permit_71);
        let __zr_permit_71_body = __zr_permit_71.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_72: {
                let mut __zr_pending_75: ::std::option::Option<()> = ::std::option::Option::None;
                let __zr_once_79 = crate::zr_rt::Once;
                let mut __zr_result_80 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    ::std::mem::drop(__zr_once_79);
                    __zr_pending_75 = ::std::option::Option::Some(());
                    println!("{}", (key).__zr_any_poisoned());
                }));
                let __zr_failed_81 = __zr_result_80.is_err();
                let mut __zr_cleanup_result_82: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_75.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_82, __zr_failed_81, || {
                        (key).__zr_clear_poison();
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_83) = __zr_cleanup_result_82 { crate::zr_rt::cleanup_failed(&mut __zr_result_80, __zr_cleanup_failure_83); }
                match __zr_result_80 {
                    Ok(__zr_tmp_77) => {
                        __zr_tmp_77
                    },
                    Err(__zr_tmp_78) => {
                        ::std::panic::resume_unwind(__zr_tmp_78)
                    },
                }
            }
        })
    }).err();
    println!("{}", {
        let mut __zr_targets_84 = ::std::vec![];
        let __zr_saved_port_36 = &(r);
        let __zr_saved_port_36 = __zr_saved_port_36.__zr_read();
        __zr_targets_84.push(__zr_saved_port_36.__zr_target());
        ::zrrt::refs::LockKey::__zr_keys(__zr_targets_84).__zr_any_poisoned()
    });
}
