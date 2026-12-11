#![forbid(unsafe_code)]
// Generado por zer desde exits_generic_protocols.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

#[derive(Clone, Debug)]
struct ZrError { msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

mod zr_rt {
    pub(super) struct Failure { pub message: ::std::string::String, pub origin: Option<u64> }
    pub(super) fn fail(message: &str, origin: Option<u64>) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string(), origin })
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

pub(crate) trait Named: 'static {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named>;
    fn __zr_tmp_1(&self) -> Self where Self: Sized;
    fn __zr_tmp_2(&self) -> &dyn Named;
    fn __zr_tmp_3(&mut self) -> &mut dyn Named;
    fn name(&self) -> String;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Named> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}
impl Named for ::std::boxed::Box<dyn Named> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named> { Named::__zr_tmp_0(&**self) }
    fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_2(&self) -> &dyn Named { &**self }
    fn __zr_tmp_3(&mut self) -> &mut dyn Named { &mut **self }
    fn name(&self) -> String { Named::name(&**self) }
}

pub(crate) trait Ready: 'static {
    fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn Ready>;
    fn __zr_tmp_5(&self) -> Self where Self: Sized;
    fn __zr_tmp_6(&self) -> &dyn Ready;
    fn __zr_tmp_7(&mut self) -> &mut dyn Ready;
    fn ready(&self) -> bool;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Ready> {
    fn clone(&self) -> Self { self.__zr_tmp_4() }
}
impl Ready for ::std::boxed::Box<dyn Ready> {
    fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn Ready> { Ready::__zr_tmp_4(&**self) }
    fn __zr_tmp_5(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_6(&self) -> &dyn Ready { &**self }
    fn __zr_tmp_7(&mut self) -> &mut dyn Ready { &mut **self }
    fn ready(&self) -> bool { Ready::ready(&**self) }
}

pub(crate) trait Duplicate: 'static {
    fn __zr_tmp_8(&self) -> ::std::boxed::Box<dyn Duplicate>;
    fn __zr_tmp_9(&self) -> Self where Self: Sized;
    fn __zr_tmp_10(&self) -> &dyn Duplicate;
    fn __zr_tmp_11(&mut self) -> &mut dyn Duplicate;
    fn duplicate(&self) -> Self where Self: Sized;
    fn __zr_self_result(&self) -> ::std::boxed::Box<dyn Duplicate>;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Duplicate> {
    fn clone(&self) -> Self { self.__zr_tmp_8() }
}

#[derive(Clone)]
struct Tag {
    text: String,
}

#[derive(Clone, Copy)]
struct Box<T: ::std::clone::Clone + 'static + Named> {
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
            '__zr_blk_12: {
                if true {
                    break '__zr_blk_12 (*self).clone();
                } else {
                    crate::zr_rt::fail(&("Self").to_string(), None);
                }
            }
        };
    }
}

impl<T: ::std::clone::Clone + 'static + Named> Box<T> {
    fn get(&self, ok: bool) -> T {
        enum __zr_flow_13<Value, Exit0> {
            Value(Value),
            Exit0(Exit0),
        }
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_13<(), T> {
            __zr_flow_13::Value({
                let mut __zr_pending_16: ::std::option::Option<()> = ::std::option::Option::None;
                enum __zr_flow_17<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                let __zr_once_21 = crate::zr_rt::Once;
                let mut __zr_result_22 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_17<(), T> {
                    ::std::mem::drop(__zr_once_21);
                    __zr_flow_17::Value({
                        __zr_pending_16 = ::std::option::Option::Some(());
                        return __zr_flow_17::Exit0({
                            '__zr_blk_18: {
                                if ok {
                                    break '__zr_blk_18 (self.value).clone();
                                } else {
                                    crate::zr_rt::fail(&("get").to_string(), None);
                                }
                            }
                        });
                    })
                }));
                let __zr_failed_23 = __zr_result_22.is_err();
                let mut __zr_cleanup_result_24: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_16.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_24, __zr_failed_23, || {
                        println!("get defer");
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_25) = __zr_cleanup_result_24 { __zr_result_22 = ::std::result::Result::Err(__zr_cleanup_failure_25); }
                match __zr_result_22 {
                    Ok(__zr_flow_17::Value(__zr_tmp_19)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_17::Exit0(__zr_tmp_19)) => {
                        return __zr_flow_13::Exit0(__zr_tmp_19);
                    },
                    Err(__zr_tmp_20) => {
                        ::std::panic::resume_unwind(__zr_tmp_20)
                    },
                }
            })
        })) {
            Ok(__zr_flow_13::Value(__zr_tmp_26)) => {
                unreachable!()
            },
            Ok(__zr_flow_13::Exit0(__zr_tmp_26)) => {
                return __zr_tmp_26;
            },
            Err(__zr_tmp_27) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_27.as_ref()) };
                let mut __zr_pending_30: ::std::option::Option<()> = ::std::option::Option::None;
                enum __zr_flow_31<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                let __zr_once_34 = crate::zr_rt::Once;
                let mut __zr_result_35 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_31<(), T> {
                    ::std::mem::drop(__zr_once_34);
                    __zr_flow_31::Value({
                        __zr_pending_30 = ::std::option::Option::Some(());
                        return __zr_flow_31::Exit0((self.value).clone());
                    })
                }));
                let __zr_failed_36 = __zr_result_35.is_err();
                let mut __zr_cleanup_result_37: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_30.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_37, __zr_failed_36, || {
                        println!("get rescue defer");
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_38) = __zr_cleanup_result_37 { __zr_result_35 = ::std::result::Result::Err(__zr_cleanup_failure_38); }
                match __zr_result_35 {
                    Ok(__zr_flow_31::Value(__zr_tmp_32)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_31::Exit0(__zr_tmp_32)) => {
                        return __zr_tmp_32;
                    },
                    Err(__zr_tmp_33) => {
                        ::std::panic::resume_unwind(__zr_tmp_33)
                    },
                }
            },
        }
    }
}

impl<T: ::std::clone::Clone + 'static + ::std::fmt::Display> Lease<T> {
    fn __zr_dispose(&self) {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let mut __zr_pending_42: ::std::option::Option<()> = ::std::option::Option::None;
            let __zr_once_46 = crate::zr_rt::Once;
            let mut __zr_result_47 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_46);
                __zr_pending_42 = ::std::option::Option::Some(());
                println!("dispose {}:{}", self.id, self.value);
                if self.id == 4 {
                    crate::zr_rt::fail(&("dispose").to_string(), None);
                }
            }));
            let __zr_failed_48 = __zr_result_47.is_err();
            let mut __zr_cleanup_result_49: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some(()) = __zr_pending_42.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_49, __zr_failed_48, || {
                    println!("dispose defer {}", self.id);
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_50) = __zr_cleanup_result_49 { __zr_result_47 = ::std::result::Result::Err(__zr_cleanup_failure_50); }
            match __zr_result_47 {
                Ok(__zr_tmp_44) => {
                    __zr_tmp_44
                },
                Err(__zr_tmp_45) => {
                    ::std::panic::resume_unwind(__zr_tmp_45)
                },
            }
        })) {
            Ok(__zr_tmp_51) => {
                __zr_tmp_51
            },
            Err(__zr_tmp_52) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_52.as_ref()) };
                let mut __zr_pending_55: ::std::option::Option<()> = ::std::option::Option::None;
                let __zr_once_59 = crate::zr_rt::Once;
                let mut __zr_result_60 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    ::std::mem::drop(__zr_once_59);
                    __zr_pending_55 = ::std::option::Option::Some(());
                    println!("dispose rescue: {}", e);
                }));
                let __zr_failed_61 = __zr_result_60.is_err();
                let mut __zr_cleanup_result_62: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_55.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_62, __zr_failed_61, || {
                        println!("dispose rescue defer");
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_63) = __zr_cleanup_result_62 { __zr_result_60 = ::std::result::Result::Err(__zr_cleanup_failure_63); }
                match __zr_result_60 {
                    Ok(__zr_tmp_57) => {
                        __zr_tmp_57
                    },
                    Err(__zr_tmp_58) => {
                        ::std::panic::resume_unwind(__zr_tmp_58)
                    },
                }
            },
        }
    }
}

impl Pair {
    fn __zr_dispose2(&self) {
        let mut __zr_pending_66: ::std::option::Option<()> = ::std::option::Option::None;
        let __zr_once_70 = crate::zr_rt::Once;
        let mut __zr_result_71 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            ::std::mem::drop(__zr_once_70);
            __zr_pending_66 = ::std::option::Option::Some(());
            println!("pair dispose");
        }));
        let __zr_failed_72 = __zr_result_71.is_err();
        let mut __zr_cleanup_result_73: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
        if let ::std::option::Option::Some(()) = __zr_pending_66.take() {
            crate::zr_rt::cleanup(&mut __zr_cleanup_result_73, __zr_failed_72, || {
                println!("pair dispose defer");
            });
        }
        if let ::std::result::Result::Err(__zr_cleanup_failure_74) = __zr_cleanup_result_73 { __zr_result_71 = ::std::result::Result::Err(__zr_cleanup_failure_74); }
        match __zr_result_71 {
            Ok(__zr_tmp_68) => {
                __zr_tmp_68
            },
            Err(__zr_tmp_69) => {
                ::std::panic::resume_unwind(__zr_tmp_69)
            },
        }
    }
}

impl<T: ::std::clone::Clone + 'static> Reader<T> {
    fn __zr_call(&self, ok: bool) -> T {
        enum __zr_flow_75<Value, Exit0> {
            Value(Value),
            Exit0(Exit0),
        }
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_75<(), T> {
            __zr_flow_75::Value({
                let mut __zr_pending_78: ::std::option::Option<()> = ::std::option::Option::None;
                enum __zr_flow_79<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                let __zr_once_83 = crate::zr_rt::Once;
                let mut __zr_result_84 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_79<(), T> {
                    ::std::mem::drop(__zr_once_83);
                    __zr_flow_79::Value({
                        __zr_pending_78 = ::std::option::Option::Some(());
                        return __zr_flow_79::Exit0({
                            '__zr_blk_80: {
                                if ok {
                                    break '__zr_blk_80 (self.value).clone();
                                } else {
                                    crate::zr_rt::fail(&("call").to_string(), None);
                                }
                            }
                        });
                    })
                }));
                let __zr_failed_85 = __zr_result_84.is_err();
                let mut __zr_cleanup_result_86: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_78.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_86, __zr_failed_85, || {
                        println!("call defer");
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_87) = __zr_cleanup_result_86 { __zr_result_84 = ::std::result::Result::Err(__zr_cleanup_failure_87); }
                match __zr_result_84 {
                    Ok(__zr_flow_79::Value(__zr_tmp_81)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_79::Exit0(__zr_tmp_81)) => {
                        return __zr_flow_75::Exit0(__zr_tmp_81);
                    },
                    Err(__zr_tmp_82) => {
                        ::std::panic::resume_unwind(__zr_tmp_82)
                    },
                }
            })
        })) {
            Ok(__zr_flow_75::Value(__zr_tmp_88)) => {
                unreachable!()
            },
            Ok(__zr_flow_75::Exit0(__zr_tmp_88)) => {
                return __zr_tmp_88;
            },
            Err(__zr_tmp_89) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_89.as_ref()) };
                return (self.value).clone();
            },
        }
    }
}

impl Named for Tag {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_2(&self) -> &dyn Named { self }
    fn __zr_tmp_3(&mut self) -> &mut dyn Named { self }
    fn name(&self) -> String { Tag::name(self) }
}

impl Ready for Tag {
    fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn Ready> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_5(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_6(&self) -> &dyn Ready { self }
    fn __zr_tmp_7(&mut self) -> &mut dyn Ready { self }
    fn ready(&self) -> bool { Tag::ready(self) }
}

impl Duplicate for Tag {
    fn __zr_tmp_8(&self) -> ::std::boxed::Box<dyn Duplicate> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_9(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_10(&self) -> &dyn Duplicate { self }
    fn __zr_tmp_11(&mut self) -> &mut dyn Duplicate { self }
    fn duplicate(&self) -> Tag { Tag::duplicate(self) }
    fn __zr_self_result(&self) -> ::std::boxed::Box<dyn Duplicate> { (::std::boxed::Box::new(Tag::duplicate(self)) as ::std::boxed::Box<dyn Duplicate>) }
}

impl<T: ::std::clone::Clone + 'static + ::std::fmt::Display> ::std::ops::Drop for Lease<T> {
    fn drop(&mut self) { self.__zr_dispose(); }
}

impl ::std::ops::Drop for Pair {
    fn drop(&mut self) { self.__zr_dispose2(); }
}

fn pick<T: ::std::clone::Clone + 'static>(x: &T, ok: bool) -> T {
    enum __zr_flow_90<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_90<(), T> {
        __zr_flow_90::Value({
            let mut __zr_pending_93: ::std::option::Option<()> = ::std::option::Option::None;
            enum __zr_flow_94<Value, Exit0> {
                Value(Value),
                Exit0(Exit0),
            }
            let __zr_once_98 = crate::zr_rt::Once;
            let mut __zr_result_99 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_94<(), T> {
                ::std::mem::drop(__zr_once_98);
                __zr_flow_94::Value({
                    __zr_pending_93 = ::std::option::Option::Some(());
                    return __zr_flow_94::Exit0({
                        '__zr_blk_95: {
                            if ok {
                                break '__zr_blk_95 (*x).clone();
                            } else {
                                crate::zr_rt::fail(&("pick").to_string(), None);
                            }
                        }
                    });
                })
            }));
            let __zr_failed_100 = __zr_result_99.is_err();
            let mut __zr_cleanup_result_101: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some(()) = __zr_pending_93.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_101, __zr_failed_100, || {
                    println!("pick defer");
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_102) = __zr_cleanup_result_101 { __zr_result_99 = ::std::result::Result::Err(__zr_cleanup_failure_102); }
            match __zr_result_99 {
                Ok(__zr_flow_94::Value(__zr_tmp_96)) => {
                    unreachable!()
                },
                Ok(__zr_flow_94::Exit0(__zr_tmp_96)) => {
                    return __zr_flow_90::Exit0(__zr_tmp_96);
                },
                Err(__zr_tmp_97) => {
                    ::std::panic::resume_unwind(__zr_tmp_97)
                },
            }
        })
    })) {
        Ok(__zr_flow_90::Value(__zr_tmp_103)) => {
            unreachable!()
        },
        Ok(__zr_flow_90::Exit0(__zr_tmp_103)) => {
            return __zr_tmp_103;
        },
        Err(__zr_tmp_104) => {
            let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_104.as_ref()) };
            return (*x).clone();
        },
    }
}

fn render<T: ::std::clone::Clone + 'static + Named>(x: &T, ok: bool) -> String {
    enum __zr_flow_105<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_105<(), String> {
        __zr_flow_105::Value({
            return __zr_flow_105::Exit0({
                '__zr_blk_106: {
                    if ok {
                        break '__zr_blk_106 Named::name(x);
                    } else {
                        crate::zr_rt::fail(&("constraint").to_string(), None);
                    }
                }
            });
        })
    })) {
        Ok(__zr_flow_105::Value(__zr_tmp_107)) => {
            unreachable!()
        },
        Ok(__zr_flow_105::Exit0(__zr_tmp_107)) => {
            return __zr_tmp_107;
        },
        Err(__zr_tmp_108) => {
            let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_108.as_ref()) };
            return String::from("recuperado");
        },
    }
}

fn make(ok: bool) -> ::std::boxed::Box<dyn Named> {
    return {
        '__zr_blk_109: {
            if ok {
                break '__zr_blk_109 ::std::boxed::Box::new(Tag { text: String::from("interface") });
            } else {
                crate::zr_rt::fail(&("interface").to_string(), None);
            }
        }
    };
}

fn ready(ok: bool) -> ::std::boxed::Box<dyn Ready> {
    return {
        '__zr_blk_110: {
            if ok {
                break '__zr_blk_110 ::std::boxed::Box::new(Tag { text: String::from("ready") });
            } else {
                crate::zr_rt::fail(&("explicit").to_string(), None);
            }
        }
    };
}

fn fail<T: ::std::clone::Clone + 'static>() -> T {
    crate::zr_rt::fail(&("never interface").to_string(), None);
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let r#box: Box<Tag> = Box::<Tag> { value: Tag { text: String::from("box") } };
    let tag: Tag = r#box.get(false);
    println!("{}", tag.name());
    println!("{}", pick::<String>(&(("genérico").to_string()), false));
    println!("{}", render::<Tag>(&(tag), false));
    let named: ::std::boxed::Box<dyn Named> = make(true);
    println!("{}", Named::name(::std::convert::AsRef::<dyn Named>::as_ref(&named)));
    let status: ::std::boxed::Box<dyn Ready> = ready(true);
    println!("{}", Ready::ready(::std::convert::AsRef::<dyn Ready>::as_ref(&status)));
    let copy: Tag = tag.duplicate();
    println!("{}", copy.name());
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_112: {
                let missing: ::std::boxed::Box<dyn Named> = fail::<::std::boxed::Box<dyn Named>>();
                println!("{}", Named::name(::std::convert::AsRef::<dyn Named>::as_ref(&missing)));
            }
        })) {
            Ok(__zr_tmp_113) => {
                __zr_tmp_113
            },
            Err(__zr_tmp_114) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_114.as_ref()) };
                '__zr_blk_112: {
                    println!("{}", e);
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_116: {
                println!("{}", { let __zr_tmp_117: String = crate::zr_rt::fail(&("argumento").to_string(), None); __zr_tmp_117 });
            }
        })) {
            Ok(__zr_tmp_118) => {
                __zr_tmp_118
            },
            Err(__zr_tmp_119) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_119.as_ref()) };
                '__zr_blk_116: {
                    println!("{}", e);
                }
            },
        }
    };
    let reader: Reader<String> = Reader::<String> { value: String::from("protocolo") };
    println!("{}", reader.__zr_call(false));
    {
        '__zr_blk_120: {
            let mut __zr_live_121: crate::zr_rt::Live<Lease<String>> = crate::zr_rt::Live(::std::option::Option::None);
            let mut __zr_live_122: crate::zr_rt::Live<Lease<String>> = crate::zr_rt::Live(::std::option::Option::None);
            let mut __zr_pending_125: ::std::option::Option<()> = ::std::option::Option::None;
            let mut __zr_pending_126: ::std::option::Option<()> = ::std::option::Option::None;
            let __zr_once_130 = crate::zr_rt::Once;
            let mut __zr_result_131 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_130);
                __zr_live_121.0 = ::std::option::Option::Some(Lease::<String> { id: 1, value: String::from("uno") });
                __zr_live_122.0 = ::std::option::Option::Some(Lease::<String> { id: 2, value: String::from("dos") });
                __zr_pending_125 = ::std::option::Option::Some(());
                __zr_pending_126 = ::std::option::Option::Some(());
            }));
            let __zr_failed_132 = __zr_result_131.is_err();
            let mut __zr_cleanup_result_133: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some(()) = __zr_pending_126.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_133, __zr_failed_132, || {
                    println!("defer B");
                });
            }
            if let ::std::option::Option::Some(()) = __zr_pending_125.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_133, __zr_failed_132, || {
                    println!("defer A");
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_134) = __zr_cleanup_result_133 { __zr_result_131 = ::std::result::Result::Err(__zr_cleanup_failure_134); }
            match __zr_result_131 {
                Ok(__zr_tmp_128) => {
                    __zr_tmp_128
                },
                Err(__zr_tmp_129) => {
                    ::std::panic::resume_unwind(__zr_tmp_129)
                },
            }
        }
    };
    {
        '__zr_blk_135: {
            enum __zr_actions_137<P0> {
                Action0(P0),
            }
            let mut __zr_pending_138: ::std::vec::Vec<__zr_actions_137<(Lease<String>,)>> = ::std::vec::Vec::new();
            let __zr_once_143 = crate::zr_rt::Once;
            let mut __zr_result_144 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_143);
                {
                    '__zr_blk_140: {
                        let moved: Lease<String> = Lease::<String> { id: 5, value: String::from("cinco") };
                        __zr_pending_138.push(__zr_actions_137::Action0((moved,)));
                    }
                };
                println!("antes de captura");
            }));
            let __zr_failed_145 = __zr_result_144.is_err();
            let mut __zr_cleanup_result_146: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            while let ::std::option::Option::Some(__zr_action_147) = __zr_pending_138.pop() {
                match __zr_action_147 {
                    __zr_actions_137::Action0((mut __zr_deferred_136,)) => {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_146, __zr_failed_145, || {
                            let mut __zr_deferred_136 = __zr_deferred_136;
                            println!("captura {}", __zr_deferred_136.value);
                        });
                    }
                }
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_148) = __zr_cleanup_result_146 { __zr_result_144 = ::std::result::Result::Err(__zr_cleanup_failure_148); }
            match __zr_result_144 {
                Ok(__zr_tmp_141) => {
                    __zr_tmp_141
                },
                Err(__zr_tmp_142) => {
                    ::std::panic::resume_unwind(__zr_tmp_142)
                },
            }
        }
    };
    {
        '__zr_blk_149: {
            let mut __zr_live_150: crate::zr_rt::Live<Pair> = crate::zr_rt::Live(::std::option::Option::None);
            let mut __zr_pending_153: ::std::option::Option<()> = ::std::option::Option::None;
            let __zr_once_157 = crate::zr_rt::Once;
            let mut __zr_result_158 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_157);
                __zr_live_150.0 = ::std::option::Option::Some(Pair { first: Lease::<String> { id: 6, value: String::from("seis") }, second: Lease::<String> { id: 7, value: String::from("siete") } });
                __zr_pending_153 = ::std::option::Option::Some(());
            }));
            let __zr_failed_159 = __zr_result_158.is_err();
            let mut __zr_cleanup_result_160: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some(()) = __zr_pending_153.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_160, __zr_failed_159, || {
                    println!("pair scope defer");
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_161) = __zr_cleanup_result_160 { __zr_result_158 = ::std::result::Result::Err(__zr_cleanup_failure_161); }
            match __zr_result_158 {
                Ok(__zr_tmp_155) => {
                    __zr_tmp_155
                },
                Err(__zr_tmp_156) => {
                    ::std::panic::resume_unwind(__zr_tmp_156)
                },
            }
        }
    };
    {
        '__zr_blk_162: {
            let fourth: Lease<String> = Lease::<String> { id: 4, value: String::from("cuatro") };
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_164: {
                let mut __zr_live_165: crate::zr_rt::Live<Lease<String>> = crate::zr_rt::Live(::std::option::Option::None);
                let mut __zr_pending_168: ::std::option::Option<()> = ::std::option::Option::None;
                let __zr_once_172 = crate::zr_rt::Once;
                let mut __zr_result_173 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    ::std::mem::drop(__zr_once_172);
                    __zr_live_165.0 = ::std::option::Option::Some(Lease::<String> { id: 3, value: String::from("tres") });
                    __zr_pending_168 = ::std::option::Option::Some(());
                    crate::zr_rt::fail(&("fallo").to_string(), None);
                }));
                let __zr_failed_174 = __zr_result_173.is_err();
                let mut __zr_cleanup_result_175: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_168.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_175, __zr_failed_174, || {
                        println!("defer fallo");
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_176) = __zr_cleanup_result_175 { __zr_result_173 = ::std::result::Result::Err(__zr_cleanup_failure_176); }
                match __zr_result_173 {
                    Ok(__zr_tmp_170) => {
                        __zr_tmp_170
                    },
                    Err(__zr_tmp_171) => {
                        ::std::panic::resume_unwind(__zr_tmp_171)
                    },
                }
            }
        })) {
            Ok(__zr_tmp_177) => {
                __zr_tmp_177
            },
            Err(__zr_tmp_178) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_178.as_ref()) };
                '__zr_blk_164: {
                    println!("{}", e);
                }
            },
        }
    };
}
