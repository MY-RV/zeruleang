#![forbid(unsafe_code)]
// Generado por zer desde active_release.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

pub(crate) trait ZrErrorTrait: 'static + Send {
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
    pub(super) fn raise(error: super::ZrError) -> ! { ::std::panic::panic_any(error) }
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
        let payload = match payload.downcast::<super::ZrError>() { Ok(error) => return *error, Err(payload) => payload };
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
        if let Some(e) = payload.downcast_ref::<super::ZrError>() { return e.as_ref().__zr_report(); }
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

fn restar(r: &::zrrt::refs::Ref<i32>, t: &::zrrt::refs::LockToken) {
    let _: Option<ZrError> = ('__zr_acquire_0: {
        let __zr_port_2 = &(r);
        let __zr_port_2 = __zr_port_2.__zr_write();
        let __zr_group_3 = ::zrrt::refs::Group::new(::std::vec![__zr_port_2.__zr_target()]).__zr_options(::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: Some(t) });
        let __zr_permit_4 = match __zr_group_3.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_0 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_1 = &mut *__zr_port_2.__zr_get_mut(&__zr_permit_4);
        let __zr_permit_4_body = __zr_permit_4.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_5: {
                (*__zr_locked_1) -= 1;
            }
        })
    }).err();
}

fn cambiar(r: &::zrrt::refs::Ref<i32>) {
    let mut __zr_live_6: crate::zr_rt::Live<Option<::zrrt::refs::ActiveLock<'_>>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_7: crate::zr_rt::Live<Option<ZrError>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_pending_10: ::std::option::Option<()> = ::std::option::Option::None;
    enum __zr_flow_11<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    let __zr_once_22 = crate::zr_rt::Once;
    let mut __zr_result_23 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_11<(), ()> {
        ::std::mem::drop(__zr_once_22);
        __zr_flow_11::Value({
            let mut __zr_targets_14 = ::std::vec![];
            let __zr_saved_port_7 = &(r);
            let __zr_saved_port_7 = __zr_saved_port_7.__zr_write();
            __zr_targets_14.push(__zr_saved_port_7.__zr_target());
            let (__zr_tmp_12, __zr_tmp_13) = (match (::zrrt::refs::LockKey::__zr_keys(__zr_targets_14)).__zr_manual(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: false, poisoned_error: true, token: None }, None), |_| true).map_err(|msg| ZrError::from(String::from(msg))) { ::std::result::Result::Ok(__zr_value_15) => (Some(__zr_value_15), None), ::std::result::Result::Err(__zr_error_16) => (None, Some(__zr_error_16)) });
            __zr_live_6.0 = ::std::option::Option::Some(__zr_tmp_12);
            __zr_live_7.0 = ::std::option::Option::Some(__zr_tmp_13);
            if {
                let __zr_test_17 = ((*__zr_live_7)).is_some();
                __zr_test_17
            } {
                return __zr_flow_11::Exit0(());
            }
            __zr_pending_10 = ::std::option::Option::Some(());
            restar(r, (((*__zr_live_6)).as_ref().unwrap()).__zr_token());
            let __zr_permit_18 = ((*__zr_live_6)).as_ref().unwrap().__zr_permit();
            let mut __zr_loan_19 = __zr_saved_port_7.__zr_get_mut(&__zr_permit_18);
            (*__zr_loan_19) += 3;
            ::std::mem::drop(__zr_loan_19);
            ::std::mem::drop(__zr_permit_18);
        })
    }));
    let __zr_failed_24 = __zr_result_23.is_err();
    let mut __zr_cleanup_result_25: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some(()) = __zr_pending_10.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_25, __zr_failed_24, || {
            (((*__zr_live_6)).as_mut().unwrap()).__zr_release();
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_26) = __zr_cleanup_result_25 { crate::zr_rt::cleanup_failed(&mut __zr_result_23, __zr_cleanup_failure_26); }
    match __zr_result_23 {
        Ok(__zr_flow_11::Value(__zr_tmp_20)) => {
            __zr_tmp_20
        },
        Ok(__zr_flow_11::Exit0(__zr_tmp_20)) => {
            return;
        },
        Err(__zr_tmp_21) => {
            ::std::panic::resume_unwind(__zr_tmp_21)
        },
    }
}

fn soltar(a: &mut ::zrrt::refs::ActiveLock<'_>) {
    (a).__zr_release();
}

fn dos(accion: &mut impl FnMut() -> ()) {
    (accion)();
    (accion)();
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let r: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(3);
    cambiar(&r);
    let mut __zr_targets_27 = ::std::vec![];
    let __zr_saved_port_15 = &(r);
    let __zr_saved_port_15 = __zr_saved_port_15.__zr_read();
    __zr_targets_27.push(__zr_saved_port_15.__zr_target());
    let (mut activo, err) = (match (::zrrt::refs::LockKey::__zr_keys(__zr_targets_27)).__zr_manual(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: None }, None), |_| true).map_err(|msg| ZrError::from(String::from(msg))) { ::std::result::Result::Ok(__zr_value_28) => (Some(__zr_value_28), None), ::std::result::Result::Err(__zr_error_29) => (None, Some(__zr_error_29)) });
    if {
        let __zr_test_30 = (err).is_some();
        __zr_test_30
    } {
        return;
    }
    dos(&mut (::std::boxed::Box::new(|| {
        ((activo).as_mut().unwrap()).__zr_release();
    })));
    let mut __zr_targets_31 = ::std::vec![];
    let __zr_saved_port_18 = &(r);
    let __zr_saved_port_18 = __zr_saved_port_18.__zr_write();
    __zr_targets_31.push(__zr_saved_port_18.__zr_target());
    let (mut otro, fallo) = (match (::zrrt::refs::LockKey::__zr_keys(__zr_targets_31)).__zr_manual(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: None }, None), |_| true).map_err(|msg| ZrError::from(String::from(msg))) { ::std::result::Result::Ok(__zr_value_32) => (Some(__zr_value_32), None), ::std::result::Result::Err(__zr_error_33) => (None, Some(__zr_error_33)) });
    if {
        let __zr_test_34 = (fallo).is_some();
        __zr_test_34
    } {
        crate::zr_rt::raise((*((fallo).as_ref().unwrap())).clone());
    }
    soltar((otro).as_mut().unwrap());
    let _: Option<ZrError> = ('__zr_acquire_35: {
        let __zr_port_37 = &(r);
        let __zr_port_37 = __zr_port_37.__zr_write();
        let __zr_group_38 = ::zrrt::refs::Group::new(::std::vec![__zr_port_37.__zr_target()]);
        let __zr_permit_39 = match __zr_group_38.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_35 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let mut guardia = __zr_permit_39.__zr_active();
        let __zr_locked_36 = &mut *__zr_port_37.__zr_get_mut(&__zr_permit_39);
        let __zr_permit_39_body = __zr_permit_39.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_40: {
                soltar(&mut guardia);
                (guardia).__zr_release();
                let intento: Option<ZrError> = ('__zr_acquire_41: {
                    let __zr_port_43 = &(r);
                    let __zr_port_43 = __zr_port_43.__zr_read();
                    let __zr_permit_44 = match __zr_port_43.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_41 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                    let __zr_locked_42 = &*__zr_permit_44.__zr_get();
                    ::std::result::Result::<_, ZrError>::Ok({
                        '__zr_blk_45: {
                            println!("no entra");
                        }
                    })
                }).err();
                println!("{}", (intento).is_some());
                println!("{}", (*__zr_locked_36));
            }
        })
    }).err();
}
