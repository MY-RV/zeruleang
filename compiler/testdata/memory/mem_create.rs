#![forbid(unsafe_code)]
// Generado por zer desde mem_create.zr. No editar.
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
struct Recurso {
    id: i32,
}

impl Recurso {
    fn __zr_dispose(&self) {
        println!("suelta {}", self.id);
    }
}

impl ::std::ops::Drop for Recurso {
    fn drop(&mut self) { self.__zr_dispose(); }
}

fn pasar<T: ::std::clone::Clone + 'static>(valor: T) -> T {
    return valor;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut __zr_live_0: crate::zr_rt::Live<crate::zr_memory::SystemMem> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_1: crate::zr_rt::Live<::zrrt::owner::Owned<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_2: crate::zr_rt::Live<::zrrt::pointer::Ptr<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_3: crate::zr_rt::Live<::zrrt::owner::Owned<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_4: crate::zr_rt::Live<::zrrt::pointer::Ptr<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_5: crate::zr_rt::Live<::std::boxed::Box<dyn Fn() -> ::zrrt::owner::Owned<String> + '_>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_6: crate::zr_rt::Live<::zrrt::owner::Owned<String>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_7: crate::zr_rt::Live<::zrrt::pointer::Ptr<String>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_8: crate::zr_rt::Live<::zrrt::owner::Owned<Recurso>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_9: crate::zr_rt::Live<::zrrt::owner::Owned<Recurso>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_10: crate::zr_rt::Live<::zrrt::owner::Owned<Recurso>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_pending_13: ::std::option::Option<()> = ::std::option::Option::None;
    let __zr_once_24 = crate::zr_rt::Once;
    let mut __zr_result_25 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
        ::std::mem::drop(__zr_once_24);
        __zr_live_0.0 = ::std::option::Option::Some((::zrrt::System));
        __zr_live_1.0 = ::std::option::Option::Some((*__zr_live_0).create(5));
        __zr_live_2.0 = ::std::option::Option::Some(((*__zr_live_1)).ptr());
        __zr_live_3.0 = ::std::option::Option::Some(__zr_concrete_3(__zr_live_1.0.take().unwrap()));
        __zr_live_4.0 = ::std::option::Option::Some(((*__zr_live_3)).ptr());
        {
            {
                let mut __zr_tmp_16 = ((*__zr_live_2)).clone_ptr();
                let __zr_tmp_15 = 2;
                (*__zr_tmp_16.__zr_mut()) += __zr_tmp_15;
            }
            println!("{}", (*((*__zr_live_4)).__zr_borrow()));
        };
        ::std::mem::drop(__zr_live_3.0.take().unwrap());
        __zr_live_5.0 = ::std::option::Option::Some(::std::boxed::Box::new(|| (::zrrt::System).create(String::from("inferencia"))));
        __zr_live_6.0 = ::std::option::Option::Some(((*__zr_live_5))());
        __zr_live_7.0 = ::std::option::Option::Some(((*__zr_live_6)).ptr());
        {
            println!("{}", (*((*__zr_live_7)).__zr_borrow()));
        };
        ::std::mem::drop(__zr_live_6.0.take().unwrap());
        __zr_live_8.0 = ::std::option::Option::Some((::zrrt::System).create(Recurso { id: 1 }));
        __zr_live_9.0 = ::std::option::Option::Some(__zr_live_8.0.take().unwrap());
        ::std::mem::drop(__zr_live_9.0.take().unwrap());
        {
            '__zr_blk_17: {
                let automatico: ::zrrt::owner::Owned<Recurso> = (::zrrt::System).create(Recurso { id: 2 });
                println!("antes");
            }
        };
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_19: {
                    let enFallo: ::zrrt::owner::Owned<Recurso> = (::zrrt::System).create(Recurso { id: 3 });
                    crate::zr_rt::fail(&("fallo").to_string());
                }
            })) {
                Ok(__zr_tmp_20) => {
                    __zr_tmp_20
                },
                Err(__zr_tmp_21) => {
                    let mut e = crate::zr_rt::caught_error(__zr_tmp_21);
                    '__zr_blk_19: {
                        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                    }
                },
            }
        };
        __zr_live_10.0 = ::std::option::Option::Some((::zrrt::System).create(Recurso { id: 4 }));
        __zr_pending_13 = ::std::option::Option::Some(());
        println!("fin");
    }));
    let __zr_failed_26 = __zr_result_25.is_err();
    let mut __zr_cleanup_result_27: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some(()) = __zr_pending_13.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_27, __zr_failed_26, || {
            ::std::mem::drop(__zr_live_10.0.take().unwrap());
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_28) = __zr_cleanup_result_27 { crate::zr_rt::cleanup_failed(&mut __zr_result_25, __zr_cleanup_failure_28); }
    match __zr_result_25 {
        Ok(__zr_tmp_22) => {
            __zr_tmp_22
        },
        Err(__zr_tmp_23) => {
            ::std::panic::resume_unwind(__zr_tmp_23)
        },
    }
}

pub(crate) fn __zr_concrete_3(valor: ::zrrt::owner::Owned<i32>) -> ::zrrt::owner::Owned<i32> {
    return valor;
}

mod zr_memory {
    pub(crate) use ::zrrt::owner::Memory;
    pub(crate) use ::zrrt::System as SystemMem;
    pub(crate) use ::zrrt::owner::Arena as ArenaMem;
}
