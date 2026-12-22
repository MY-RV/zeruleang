#![forbid(unsafe_code)]
// Generado por zer desde exits_generic_protocols.zr. No editar.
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

pub(crate) trait Named: 'static {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named>;
    fn __zr_tmp_1(&self) -> &dyn Named;
    fn __zr_tmp_2(&mut self) -> &mut dyn Named;
    fn name<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String>;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Named> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}
impl Named for ::std::boxed::Box<dyn Named> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named> { Named::__zr_tmp_0(&**self) }
    fn __zr_tmp_1(&self) -> &dyn Named { &**self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Named { &mut **self }
    fn name<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { Named::name(&**self) }
}

pub(crate) trait Ready: 'static {
    fn __zr_tmp_3(&self) -> ::std::boxed::Box<dyn Ready>;
    fn __zr_tmp_4(&self) -> &dyn Ready;
    fn __zr_tmp_5(&mut self) -> &mut dyn Ready;
    fn ready(&self) -> bool;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Ready> {
    fn clone(&self) -> Self { self.__zr_tmp_3() }
}
impl Ready for ::std::boxed::Box<dyn Ready> {
    fn __zr_tmp_3(&self) -> ::std::boxed::Box<dyn Ready> { Ready::__zr_tmp_3(&**self) }
    fn __zr_tmp_4(&self) -> &dyn Ready { &**self }
    fn __zr_tmp_5(&mut self) -> &mut dyn Ready { &mut **self }
    fn ready(&self) -> bool { Ready::ready(&**self) }
}

pub(crate) trait Duplicate: 'static {
    fn __zr_tmp_6(&self) -> ::std::boxed::Box<dyn Duplicate>;
    fn __zr_tmp_7(&self) -> &dyn Duplicate;
    fn __zr_tmp_8(&mut self) -> &mut dyn Duplicate;
    fn duplicate<'zr>(&'zr self) -> ::std::result::Result<&'zr Tag, Tag>;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Duplicate> {
    fn clone(&self) -> Self { self.__zr_tmp_6() }
}
impl Duplicate for ::std::boxed::Box<dyn Duplicate> {
    fn __zr_tmp_6(&self) -> ::std::boxed::Box<dyn Duplicate> { Duplicate::__zr_tmp_6(&**self) }
    fn __zr_tmp_7(&self) -> &dyn Duplicate { &**self }
    fn __zr_tmp_8(&mut self) -> &mut dyn Duplicate { &mut **self }
    fn duplicate<'zr>(&'zr self) -> ::std::result::Result<&'zr Tag, Tag> { Duplicate::duplicate(&**self) }
}

#[derive(Clone)]
struct Tag {
    text: String,
}

#[derive(Clone, Copy)]
struct Caja<T: ::std::clone::Clone + 'static + Named> {
    value: T,
}

#[derive(Clone)]
struct Lease<T: ::std::clone::Clone + 'static + ::std::fmt::Display> {
    id: i32,
    value: T,
}

#[derive(Clone)]
struct Pair {
    first: Lease<String>,
    second: Lease<String>,
}

#[derive(Clone, Copy)]
struct Reader<T: ::std::clone::Clone + 'static> {
    value: T,
}

impl Tag {
    fn name(&self) -> String {
        return self.text.clone();
    }

    fn ready(&self) -> bool {
        return true;
    }

    fn duplicate(&self) -> Tag {
        return {
            '__zr_blk_9: {
                if true {
                    break '__zr_blk_9 (*self).clone();
                } else {
                    crate::zr_rt::fail(&("Self").to_string());
                }
            }
        };
    }
}

impl<T: ::std::clone::Clone + 'static + Named> Caja<T> {
    fn get<'zr>(&'zr self, ok: bool) -> &'zr T {
        enum __zr_flow_10<Value, Exit0> {
            Value(Value),
            Exit0(Exit0),
        }
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_10<(), &'zr T> {
            __zr_flow_10::Value({
                let mut __zr_pending_13: ::std::option::Option<()> = ::std::option::Option::None;
                enum __zr_flow_14<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                let __zr_once_18 = crate::zr_rt::Once;
                let mut __zr_result_19 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_14<(), &'zr T> {
                    ::std::mem::drop(__zr_once_18);
                    __zr_flow_14::Value({
                        __zr_pending_13 = ::std::option::Option::Some(());
                        return __zr_flow_14::Exit0({
                            '__zr_blk_15: {
                                if ok {
                                    break '__zr_blk_15 &(self.value);
                                } else {
                                    crate::zr_rt::fail(&("get").to_string());
                                }
                            }
                        });
                    })
                }));
                let __zr_failed_20 = __zr_result_19.is_err();
                let mut __zr_cleanup_result_21: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_13.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_21, __zr_failed_20, || {
                        println!("get defer");
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_22) = __zr_cleanup_result_21 { crate::zr_rt::cleanup_failed(&mut __zr_result_19, __zr_cleanup_failure_22); }
                match __zr_result_19 {
                    Ok(__zr_flow_14::Value(__zr_tmp_16)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_14::Exit0(__zr_tmp_16)) => {
                        return __zr_flow_10::Exit0(__zr_tmp_16);
                    },
                    Err(__zr_tmp_17) => {
                        ::std::panic::resume_unwind(__zr_tmp_17)
                    },
                }
            })
        })) {
            Ok(__zr_flow_10::Value(__zr_tmp_23)) => {
                unreachable!()
            },
            Ok(__zr_flow_10::Exit0(__zr_tmp_23)) => {
                return __zr_tmp_23;
            },
            Err(__zr_tmp_24) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_24);
                let mut __zr_pending_27: ::std::option::Option<()> = ::std::option::Option::None;
                enum __zr_flow_28<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                let __zr_once_31 = crate::zr_rt::Once;
                let mut __zr_result_32 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_28<(), &'zr T> {
                    ::std::mem::drop(__zr_once_31);
                    __zr_flow_28::Value({
                        __zr_pending_27 = ::std::option::Option::Some(());
                        return __zr_flow_28::Exit0(&(self.value));
                    })
                }));
                let __zr_failed_33 = __zr_result_32.is_err();
                let mut __zr_cleanup_result_34: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_27.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_34, __zr_failed_33, || {
                        println!("get rescue defer");
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_35) = __zr_cleanup_result_34 { crate::zr_rt::cleanup_failed(&mut __zr_result_32, __zr_cleanup_failure_35); }
                match __zr_result_32 {
                    Ok(__zr_flow_28::Value(__zr_tmp_29)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_28::Exit0(__zr_tmp_29)) => {
                        return __zr_tmp_29;
                    },
                    Err(__zr_tmp_30) => {
                        ::std::panic::resume_unwind(__zr_tmp_30)
                    },
                }
            },
        }
    }
}

impl<T: ::std::clone::Clone + 'static + ::std::fmt::Display> Lease<T> {
    fn __zr_dispose(&self) {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let mut __zr_pending_39: ::std::option::Option<()> = ::std::option::Option::None;
            let __zr_once_43 = crate::zr_rt::Once;
            let mut __zr_result_44 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_43);
                __zr_pending_39 = ::std::option::Option::Some(());
                println!("dispose {}:{}", self.id, self.value);
                if self.id == 4 {
                    crate::zr_rt::fail(&("dispose").to_string());
                }
            }));
            let __zr_failed_45 = __zr_result_44.is_err();
            let mut __zr_cleanup_result_46: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some(()) = __zr_pending_39.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_46, __zr_failed_45, || {
                    println!("dispose defer {}", self.id);
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_47) = __zr_cleanup_result_46 { crate::zr_rt::cleanup_failed(&mut __zr_result_44, __zr_cleanup_failure_47); }
            match __zr_result_44 {
                Ok(__zr_tmp_41) => {
                    __zr_tmp_41
                },
                Err(__zr_tmp_42) => {
                    ::std::panic::resume_unwind(__zr_tmp_42)
                },
            }
        })) {
            Ok(__zr_tmp_48) => {
                __zr_tmp_48
            },
            Err(__zr_tmp_49) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_49);
                let mut __zr_pending_52: ::std::option::Option<()> = ::std::option::Option::None;
                let __zr_once_56 = crate::zr_rt::Once;
                let mut __zr_result_57 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    ::std::mem::drop(__zr_once_56);
                    __zr_pending_52 = ::std::option::Option::Some(());
                    println!("dispose rescue: {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }));
                let __zr_failed_58 = __zr_result_57.is_err();
                let mut __zr_cleanup_result_59: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_52.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_59, __zr_failed_58, || {
                        println!("dispose rescue defer");
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_60) = __zr_cleanup_result_59 { crate::zr_rt::cleanup_failed(&mut __zr_result_57, __zr_cleanup_failure_60); }
                match __zr_result_57 {
                    Ok(__zr_tmp_54) => {
                        __zr_tmp_54
                    },
                    Err(__zr_tmp_55) => {
                        ::std::panic::resume_unwind(__zr_tmp_55)
                    },
                }
            },
        }
    }
}

impl Pair {
    fn __zr_dispose2(&self) {
        let mut __zr_pending_63: ::std::option::Option<()> = ::std::option::Option::None;
        let __zr_once_67 = crate::zr_rt::Once;
        let mut __zr_result_68 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            ::std::mem::drop(__zr_once_67);
            __zr_pending_63 = ::std::option::Option::Some(());
            println!("pair dispose");
        }));
        let __zr_failed_69 = __zr_result_68.is_err();
        let mut __zr_cleanup_result_70: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
        if let ::std::option::Option::Some(()) = __zr_pending_63.take() {
            crate::zr_rt::cleanup(&mut __zr_cleanup_result_70, __zr_failed_69, || {
                println!("pair dispose defer");
            });
        }
        if let ::std::result::Result::Err(__zr_cleanup_failure_71) = __zr_cleanup_result_70 { crate::zr_rt::cleanup_failed(&mut __zr_result_68, __zr_cleanup_failure_71); }
        match __zr_result_68 {
            Ok(__zr_tmp_65) => {
                __zr_tmp_65
            },
            Err(__zr_tmp_66) => {
                ::std::panic::resume_unwind(__zr_tmp_66)
            },
        }
    }
}

impl<T: ::std::clone::Clone + 'static> Reader<T> {
    fn __zr_call<'zr>(&'zr self, ok: bool) -> &'zr T {
        enum __zr_flow_72<Value, Exit0> {
            Value(Value),
            Exit0(Exit0),
        }
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_72<(), &'zr T> {
            __zr_flow_72::Value({
                let mut __zr_pending_75: ::std::option::Option<()> = ::std::option::Option::None;
                enum __zr_flow_76<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                let __zr_once_80 = crate::zr_rt::Once;
                let mut __zr_result_81 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_76<(), &'zr T> {
                    ::std::mem::drop(__zr_once_80);
                    __zr_flow_76::Value({
                        __zr_pending_75 = ::std::option::Option::Some(());
                        return __zr_flow_76::Exit0({
                            '__zr_blk_77: {
                                if ok {
                                    break '__zr_blk_77 &(self.value);
                                } else {
                                    crate::zr_rt::fail(&("call").to_string());
                                }
                            }
                        });
                    })
                }));
                let __zr_failed_82 = __zr_result_81.is_err();
                let mut __zr_cleanup_result_83: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_75.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_83, __zr_failed_82, || {
                        println!("call defer");
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_84) = __zr_cleanup_result_83 { crate::zr_rt::cleanup_failed(&mut __zr_result_81, __zr_cleanup_failure_84); }
                match __zr_result_81 {
                    Ok(__zr_flow_76::Value(__zr_tmp_78)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_76::Exit0(__zr_tmp_78)) => {
                        return __zr_flow_72::Exit0(__zr_tmp_78);
                    },
                    Err(__zr_tmp_79) => {
                        ::std::panic::resume_unwind(__zr_tmp_79)
                    },
                }
            })
        })) {
            Ok(__zr_flow_72::Value(__zr_tmp_85)) => {
                unreachable!()
            },
            Ok(__zr_flow_72::Exit0(__zr_tmp_85)) => {
                return __zr_tmp_85;
            },
            Err(__zr_tmp_86) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_86);
                return &(self.value);
            },
        }
    }
}

impl Named for Tag {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> &dyn Named { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Named { self }
    fn name<'zr>(&'zr self) -> ::std::result::Result<&'zr str, String> { ::std::result::Result::Err(Tag::name(self)) }
}

impl Ready for Tag {
    fn __zr_tmp_3(&self) -> ::std::boxed::Box<dyn Ready> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_4(&self) -> &dyn Ready { self }
    fn __zr_tmp_5(&mut self) -> &mut dyn Ready { self }
    fn ready(&self) -> bool { Tag::ready(self) }
}

impl Duplicate for Tag {
    fn __zr_tmp_6(&self) -> ::std::boxed::Box<dyn Duplicate> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_7(&self) -> &dyn Duplicate { self }
    fn __zr_tmp_8(&mut self) -> &mut dyn Duplicate { self }
    fn duplicate<'zr>(&'zr self) -> ::std::result::Result<&'zr Tag, Tag> { ::std::result::Result::Err(Tag::duplicate(self)) }
}

impl<T: ::std::clone::Clone + 'static + ::std::fmt::Display> ::std::ops::Drop for Lease<T> {
    fn drop(&mut self) { self.__zr_dispose(); }
}

impl ::std::ops::Drop for Pair {
    fn drop(&mut self) { self.__zr_dispose2(); }
}

fn pick<'zr, T: ::std::clone::Clone + 'static>(x: &'zr T, ok: bool) -> &'zr T {
    enum __zr_flow_87<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_87<(), &'zr T> {
        __zr_flow_87::Value({
            let mut __zr_pending_90: ::std::option::Option<()> = ::std::option::Option::None;
            enum __zr_flow_91<Value, Exit0> {
                Value(Value),
                Exit0(Exit0),
            }
            let __zr_once_95 = crate::zr_rt::Once;
            let mut __zr_result_96 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_91<(), &'zr T> {
                ::std::mem::drop(__zr_once_95);
                __zr_flow_91::Value({
                    __zr_pending_90 = ::std::option::Option::Some(());
                    return __zr_flow_91::Exit0({
                        '__zr_blk_92: {
                            if ok {
                                break '__zr_blk_92 x;
                            } else {
                                crate::zr_rt::fail(&("pick").to_string());
                            }
                        }
                    });
                })
            }));
            let __zr_failed_97 = __zr_result_96.is_err();
            let mut __zr_cleanup_result_98: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some(()) = __zr_pending_90.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_98, __zr_failed_97, || {
                    println!("pick defer");
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_99) = __zr_cleanup_result_98 { crate::zr_rt::cleanup_failed(&mut __zr_result_96, __zr_cleanup_failure_99); }
            match __zr_result_96 {
                Ok(__zr_flow_91::Value(__zr_tmp_93)) => {
                    unreachable!()
                },
                Ok(__zr_flow_91::Exit0(__zr_tmp_93)) => {
                    return __zr_flow_87::Exit0(__zr_tmp_93);
                },
                Err(__zr_tmp_94) => {
                    ::std::panic::resume_unwind(__zr_tmp_94)
                },
            }
        })
    })) {
        Ok(__zr_flow_87::Value(__zr_tmp_100)) => {
            unreachable!()
        },
        Ok(__zr_flow_87::Exit0(__zr_tmp_100)) => {
            return __zr_tmp_100;
        },
        Err(__zr_tmp_101) => {
            let mut e = crate::zr_rt::caught_error(__zr_tmp_101);
            return x;
        },
    }
}

fn render<'zr, T: ::std::clone::Clone + 'static + Named>(x: &'zr T, ok: bool) -> ::std::result::Result<&'zr str, String> {
    enum __zr_flow_102<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_102<(), ::std::result::Result<&'zr str, String>> {
        __zr_flow_102::Value({
            return __zr_flow_102::Exit0({
                '__zr_blk_103: {
                    if ok {
                        break '__zr_blk_103 Named::name(x);
                    } else {
                        crate::zr_rt::fail(&("constraint").to_string());
                    }
                }
            });
        })
    })) {
        Ok(__zr_flow_102::Value(__zr_tmp_104)) => {
            unreachable!()
        },
        Ok(__zr_flow_102::Exit0(__zr_tmp_104)) => {
            return __zr_tmp_104;
        },
        Err(__zr_tmp_105) => {
            let mut e = crate::zr_rt::caught_error(__zr_tmp_105);
            return ::std::result::Result::Err(String::from("recuperado"));
        },
    }
}

fn make(ok: bool) -> ::std::boxed::Box<dyn Named> {
    return {
        '__zr_blk_106: {
            if ok {
                break '__zr_blk_106 ::std::boxed::Box::new(Tag { text: String::from("interface") });
            } else {
                crate::zr_rt::fail(&("interface").to_string());
            }
        }
    };
}

fn ready(ok: bool) -> ::std::boxed::Box<dyn Ready> {
    return {
        '__zr_blk_107: {
            if ok {
                break '__zr_blk_107 ::std::boxed::Box::new(Tag { text: String::from("ready") });
            } else {
                crate::zr_rt::fail(&("explicit").to_string());
            }
        }
    };
}

fn fail<T: ::std::clone::Clone + 'static>() -> T {
    crate::zr_rt::fail(&("never interface").to_string());
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let r#box: Caja<Tag> = Caja::<Tag> { value: Tag { text: String::from("box") } };
    let tag = r#box.get(false);
    println!("{}", tag.name());
    println!("{}", __zr_concrete_27("genérico", false));
    println!("{}", (match &(render::<Tag>(tag, false)) { Ok(__zr_view_108) => *__zr_view_108, Err(__zr_owned_109) => &**__zr_owned_109 }));
    let named: ::std::boxed::Box<dyn Named> = make(true);
    println!("{}", (match &(Named::name(::std::convert::AsRef::<dyn Named>::as_ref(&named))) { Ok(__zr_view_110) => *__zr_view_110, Err(__zr_owned_111) => &**__zr_owned_111 }));
    let status: ::std::boxed::Box<dyn Ready> = ready(true);
    println!("{}", Ready::ready(::std::convert::AsRef::<dyn Ready>::as_ref(&status)));
    let copy: Tag = tag.duplicate();
    println!("{}", copy.name());
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_113: {
                let missing: ::std::boxed::Box<dyn Named> = fail::<::std::boxed::Box<dyn Named>>();
                println!("{}", (match &(Named::name(::std::convert::AsRef::<dyn Named>::as_ref(&missing))) { Ok(__zr_view_114) => *__zr_view_114, Err(__zr_owned_115) => &**__zr_owned_115 }));
            }
        })) {
            Ok(__zr_tmp_116) => {
                __zr_tmp_116
            },
            Err(__zr_tmp_117) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_117);
                '__zr_blk_113: {
                    println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_119: {
                println!("{}", { let __zr_tmp_120: String = crate::zr_rt::fail(&("argumento").to_string()); __zr_tmp_120 });
            }
        })) {
            Ok(__zr_tmp_121) => {
                __zr_tmp_121
            },
            Err(__zr_tmp_122) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_122);
                '__zr_blk_119: {
                    println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
    let reader: Reader<String> = Reader::<String> { value: String::from("protocolo") };
    println!("{}", (reader.__zr_call(false)).as_str());
    {
        '__zr_blk_123: {
            let mut __zr_live_124: crate::zr_rt::Live<Lease<String>> = crate::zr_rt::Live(::std::option::Option::None);
            let mut __zr_live_125: crate::zr_rt::Live<Lease<String>> = crate::zr_rt::Live(::std::option::Option::None);
            let mut __zr_pending_128: ::std::option::Option<()> = ::std::option::Option::None;
            let mut __zr_pending_129: ::std::option::Option<()> = ::std::option::Option::None;
            let __zr_once_133 = crate::zr_rt::Once;
            let mut __zr_result_134 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_133);
                __zr_live_124.0 = ::std::option::Option::Some(Lease::<String> { id: 1, value: String::from("uno") });
                __zr_live_125.0 = ::std::option::Option::Some(Lease::<String> { id: 2, value: String::from("dos") });
                __zr_pending_128 = ::std::option::Option::Some(());
                __zr_pending_129 = ::std::option::Option::Some(());
            }));
            let __zr_failed_135 = __zr_result_134.is_err();
            let mut __zr_cleanup_result_136: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some(()) = __zr_pending_129.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_136, __zr_failed_135, || {
                    println!("defer B");
                });
            }
            if let ::std::option::Option::Some(()) = __zr_pending_128.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_136, __zr_failed_135, || {
                    println!("defer A");
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_137) = __zr_cleanup_result_136 { crate::zr_rt::cleanup_failed(&mut __zr_result_134, __zr_cleanup_failure_137); }
            match __zr_result_134 {
                Ok(__zr_tmp_131) => {
                    __zr_tmp_131
                },
                Err(__zr_tmp_132) => {
                    ::std::panic::resume_unwind(__zr_tmp_132)
                },
            }
        }
    };
    {
        '__zr_blk_138: {
            enum __zr_actions_140<P0> {
                Action0(P0),
            }
            let mut __zr_pending_141: ::std::vec::Vec<__zr_actions_140<(Lease<String>,)>> = ::std::vec::Vec::new();
            let __zr_once_146 = crate::zr_rt::Once;
            let mut __zr_result_147 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_146);
                {
                    '__zr_blk_143: {
                        let moved: Lease<String> = Lease::<String> { id: 5, value: String::from("cinco") };
                        __zr_pending_141.push(__zr_actions_140::Action0((moved,)));
                    }
                };
                println!("antes de captura");
            }));
            let __zr_failed_148 = __zr_result_147.is_err();
            let mut __zr_cleanup_result_149: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            while let ::std::option::Option::Some(__zr_action_150) = __zr_pending_141.pop() {
                match __zr_action_150 {
                    __zr_actions_140::Action0((mut __zr_deferred_139,)) => {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_149, __zr_failed_148, || {
                            let mut __zr_deferred_139 = __zr_deferred_139;
                            println!("captura {}", __zr_deferred_139.value);
                        });
                    }
                }
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_151) = __zr_cleanup_result_149 { crate::zr_rt::cleanup_failed(&mut __zr_result_147, __zr_cleanup_failure_151); }
            match __zr_result_147 {
                Ok(__zr_tmp_144) => {
                    __zr_tmp_144
                },
                Err(__zr_tmp_145) => {
                    ::std::panic::resume_unwind(__zr_tmp_145)
                },
            }
        }
    };
    {
        '__zr_blk_152: {
            let mut __zr_live_153: crate::zr_rt::Live<Pair> = crate::zr_rt::Live(::std::option::Option::None);
            let mut __zr_pending_156: ::std::option::Option<()> = ::std::option::Option::None;
            let __zr_once_160 = crate::zr_rt::Once;
            let mut __zr_result_161 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_160);
                __zr_live_153.0 = ::std::option::Option::Some(Pair { first: Lease::<String> { id: 6, value: String::from("seis") }, second: Lease::<String> { id: 7, value: String::from("siete") } });
                __zr_pending_156 = ::std::option::Option::Some(());
            }));
            let __zr_failed_162 = __zr_result_161.is_err();
            let mut __zr_cleanup_result_163: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some(()) = __zr_pending_156.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_163, __zr_failed_162, || {
                    println!("pair scope defer");
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_164) = __zr_cleanup_result_163 { crate::zr_rt::cleanup_failed(&mut __zr_result_161, __zr_cleanup_failure_164); }
            match __zr_result_161 {
                Ok(__zr_tmp_158) => {
                    __zr_tmp_158
                },
                Err(__zr_tmp_159) => {
                    ::std::panic::resume_unwind(__zr_tmp_159)
                },
            }
        }
    };
    {
        '__zr_blk_165: {
            let fourth: Lease<String> = Lease::<String> { id: 4, value: String::from("cuatro") };
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_167: {
                let mut __zr_live_168: crate::zr_rt::Live<Lease<String>> = crate::zr_rt::Live(::std::option::Option::None);
                let mut __zr_pending_171: ::std::option::Option<()> = ::std::option::Option::None;
                let __zr_once_175 = crate::zr_rt::Once;
                let mut __zr_result_176 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    ::std::mem::drop(__zr_once_175);
                    __zr_live_168.0 = ::std::option::Option::Some(Lease::<String> { id: 3, value: String::from("tres") });
                    __zr_pending_171 = ::std::option::Option::Some(());
                    crate::zr_rt::fail(&("fallo").to_string());
                }));
                let __zr_failed_177 = __zr_result_176.is_err();
                let mut __zr_cleanup_result_178: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_171.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_178, __zr_failed_177, || {
                        println!("defer fallo");
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_179) = __zr_cleanup_result_178 { crate::zr_rt::cleanup_failed(&mut __zr_result_176, __zr_cleanup_failure_179); }
                match __zr_result_176 {
                    Ok(__zr_tmp_173) => {
                        __zr_tmp_173
                    },
                    Err(__zr_tmp_174) => {
                        ::std::panic::resume_unwind(__zr_tmp_174)
                    },
                }
            }
        })) {
            Ok(__zr_tmp_180) => {
                __zr_tmp_180
            },
            Err(__zr_tmp_181) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_181);
                '__zr_blk_167: {
                    println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
}

pub(crate) fn __zr_concrete_27<'zr>(x: &'zr str, ok: bool) -> &'zr str {
    enum __zr_flow_182<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_182<(), &'zr str> {
        __zr_flow_182::Value({
            let mut __zr_pending_185: ::std::option::Option<()> = ::std::option::Option::None;
            enum __zr_flow_186<Value, Exit0> {
                Value(Value),
                Exit0(Exit0),
            }
            let __zr_once_190 = crate::zr_rt::Once;
            let mut __zr_result_191 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_186<(), &'zr str> {
                ::std::mem::drop(__zr_once_190);
                __zr_flow_186::Value({
                    __zr_pending_185 = ::std::option::Option::Some(());
                    return __zr_flow_186::Exit0({
                        '__zr_blk_187: {
                            if ok {
                                break '__zr_blk_187 x;
                            } else {
                                crate::zr_rt::fail(&("pick").to_string());
                            }
                        }
                    });
                })
            }));
            let __zr_failed_192 = __zr_result_191.is_err();
            let mut __zr_cleanup_result_193: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some(()) = __zr_pending_185.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_193, __zr_failed_192, || {
                    println!("pick defer");
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_194) = __zr_cleanup_result_193 { crate::zr_rt::cleanup_failed(&mut __zr_result_191, __zr_cleanup_failure_194); }
            match __zr_result_191 {
                Ok(__zr_flow_186::Value(__zr_tmp_188)) => {
                    unreachable!()
                },
                Ok(__zr_flow_186::Exit0(__zr_tmp_188)) => {
                    return __zr_flow_182::Exit0(__zr_tmp_188);
                },
                Err(__zr_tmp_189) => {
                    ::std::panic::resume_unwind(__zr_tmp_189)
                },
            }
        })
    })) {
        Ok(__zr_flow_182::Value(__zr_tmp_195)) => {
            unreachable!()
        },
        Ok(__zr_flow_182::Exit0(__zr_tmp_195)) => {
            return __zr_tmp_195;
        },
        Err(__zr_tmp_196) => {
            let mut e = crate::zr_rt::caught_error(__zr_tmp_196);
            return x;
        },
    }
}
