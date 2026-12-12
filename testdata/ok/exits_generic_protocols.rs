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
    pub(super) struct Failure { pub message: ::std::string::String }
    pub(super) fn fail(message: &str) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string() })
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
    fn __zr_tmp_1(&self) -> &dyn Named;
    fn __zr_tmp_2(&mut self) -> &mut dyn Named;
    fn name(&self) -> String;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Named> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}
impl Named for ::std::boxed::Box<dyn Named> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named> { Named::__zr_tmp_0(&**self) }
    fn __zr_tmp_1(&self) -> &dyn Named { &**self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Named { &mut **self }
    fn name(&self) -> String { Named::name(&**self) }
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
    fn duplicate(&self) -> Tag;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Duplicate> {
    fn clone(&self) -> Self { self.__zr_tmp_6() }
}
impl Duplicate for ::std::boxed::Box<dyn Duplicate> {
    fn __zr_tmp_6(&self) -> ::std::boxed::Box<dyn Duplicate> { Duplicate::__zr_tmp_6(&**self) }
    fn __zr_tmp_7(&self) -> &dyn Duplicate { &**self }
    fn __zr_tmp_8(&mut self) -> &mut dyn Duplicate { &mut **self }
    fn duplicate(&self) -> Tag { Duplicate::duplicate(&**self) }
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

impl<T: ::std::clone::Clone + 'static + Named> Box<T> {
    fn get(&self, ok: bool) -> T {
        enum __zr_flow_10<Value, Exit0> {
            Value(Value),
            Exit0(Exit0),
        }
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_10<(), T> {
            __zr_flow_10::Value({
                let mut __zr_pending_13: ::std::option::Option<()> = ::std::option::Option::None;
                enum __zr_flow_14<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                let __zr_once_18 = crate::zr_rt::Once;
                let mut __zr_result_19 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_14<(), T> {
                    ::std::mem::drop(__zr_once_18);
                    __zr_flow_14::Value({
                        __zr_pending_13 = ::std::option::Option::Some(());
                        return __zr_flow_14::Exit0({
                            '__zr_blk_15: {
                                if ok {
                                    break '__zr_blk_15 (self.value).clone();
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
                if let ::std::result::Result::Err(__zr_cleanup_failure_22) = __zr_cleanup_result_21 { __zr_result_19 = ::std::result::Result::Err(__zr_cleanup_failure_22); }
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
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_24.as_ref()) };
                let mut __zr_pending_27: ::std::option::Option<()> = ::std::option::Option::None;
                enum __zr_flow_28<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                let __zr_once_31 = crate::zr_rt::Once;
                let mut __zr_result_32 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_28<(), T> {
                    ::std::mem::drop(__zr_once_31);
                    __zr_flow_28::Value({
                        __zr_pending_27 = ::std::option::Option::Some(());
                        return __zr_flow_28::Exit0((self.value).clone());
                    })
                }));
                let __zr_failed_33 = __zr_result_32.is_err();
                let mut __zr_cleanup_result_34: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_27.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_34, __zr_failed_33, || {
                        println!("get rescue defer");
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_35) = __zr_cleanup_result_34 { __zr_result_32 = ::std::result::Result::Err(__zr_cleanup_failure_35); }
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
            if let ::std::result::Result::Err(__zr_cleanup_failure_47) = __zr_cleanup_result_46 { __zr_result_44 = ::std::result::Result::Err(__zr_cleanup_failure_47); }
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
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_49.as_ref()) };
                let mut __zr_pending_52: ::std::option::Option<()> = ::std::option::Option::None;
                let __zr_once_56 = crate::zr_rt::Once;
                let mut __zr_result_57 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    ::std::mem::drop(__zr_once_56);
                    __zr_pending_52 = ::std::option::Option::Some(());
                    println!("dispose rescue: {}", e);
                }));
                let __zr_failed_58 = __zr_result_57.is_err();
                let mut __zr_cleanup_result_59: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_52.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_59, __zr_failed_58, || {
                        println!("dispose rescue defer");
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_60) = __zr_cleanup_result_59 { __zr_result_57 = ::std::result::Result::Err(__zr_cleanup_failure_60); }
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
        if let ::std::result::Result::Err(__zr_cleanup_failure_71) = __zr_cleanup_result_70 { __zr_result_68 = ::std::result::Result::Err(__zr_cleanup_failure_71); }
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
    fn __zr_call(&self, ok: bool) -> T {
        enum __zr_flow_72<Value, Exit0> {
            Value(Value),
            Exit0(Exit0),
        }
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_72<(), T> {
            __zr_flow_72::Value({
                let mut __zr_pending_75: ::std::option::Option<()> = ::std::option::Option::None;
                enum __zr_flow_76<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                let __zr_once_80 = crate::zr_rt::Once;
                let mut __zr_result_81 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_76<(), T> {
                    ::std::mem::drop(__zr_once_80);
                    __zr_flow_76::Value({
                        __zr_pending_75 = ::std::option::Option::Some(());
                        return __zr_flow_76::Exit0({
                            '__zr_blk_77: {
                                if ok {
                                    break '__zr_blk_77 (self.value).clone();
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
                if let ::std::result::Result::Err(__zr_cleanup_failure_84) = __zr_cleanup_result_83 { __zr_result_81 = ::std::result::Result::Err(__zr_cleanup_failure_84); }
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
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_86.as_ref()) };
                return (self.value).clone();
            },
        }
    }
}

impl Named for Tag {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> &dyn Named { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Named { self }
    fn name(&self) -> String { Tag::name(self) }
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
    fn duplicate(&self) -> Tag { Tag::duplicate(self) }
}

impl<T: ::std::clone::Clone + 'static + ::std::fmt::Display> ::std::ops::Drop for Lease<T> {
    fn drop(&mut self) { self.__zr_dispose(); }
}

impl ::std::ops::Drop for Pair {
    fn drop(&mut self) { self.__zr_dispose2(); }
}

fn pick<T: ::std::clone::Clone + 'static>(x: &T, ok: bool) -> T {
    enum __zr_flow_87<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_87<(), T> {
        __zr_flow_87::Value({
            let mut __zr_pending_90: ::std::option::Option<()> = ::std::option::Option::None;
            enum __zr_flow_91<Value, Exit0> {
                Value(Value),
                Exit0(Exit0),
            }
            let __zr_once_95 = crate::zr_rt::Once;
            let mut __zr_result_96 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_91<(), T> {
                ::std::mem::drop(__zr_once_95);
                __zr_flow_91::Value({
                    __zr_pending_90 = ::std::option::Option::Some(());
                    return __zr_flow_91::Exit0({
                        '__zr_blk_92: {
                            if ok {
                                break '__zr_blk_92 (*x).clone();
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
            if let ::std::result::Result::Err(__zr_cleanup_failure_99) = __zr_cleanup_result_98 { __zr_result_96 = ::std::result::Result::Err(__zr_cleanup_failure_99); }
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
            let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_101.as_ref()) };
            return (*x).clone();
        },
    }
}

fn render<T: ::std::clone::Clone + 'static + Named>(x: &T, ok: bool) -> String {
    enum __zr_flow_102<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_102<(), String> {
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
            let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_105.as_ref()) };
            return String::from("recuperado");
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
            '__zr_blk_109: {
                let missing: ::std::boxed::Box<dyn Named> = fail::<::std::boxed::Box<dyn Named>>();
                println!("{}", Named::name(::std::convert::AsRef::<dyn Named>::as_ref(&missing)));
            }
        })) {
            Ok(__zr_tmp_110) => {
                __zr_tmp_110
            },
            Err(__zr_tmp_111) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_111.as_ref()) };
                '__zr_blk_109: {
                    println!("{}", e);
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_113: {
                println!("{}", { let __zr_tmp_114: String = crate::zr_rt::fail(&("argumento").to_string()); __zr_tmp_114 });
            }
        })) {
            Ok(__zr_tmp_115) => {
                __zr_tmp_115
            },
            Err(__zr_tmp_116) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_116.as_ref()) };
                '__zr_blk_113: {
                    println!("{}", e);
                }
            },
        }
    };
    let reader: Reader<String> = Reader::<String> { value: String::from("protocolo") };
    println!("{}", reader.__zr_call(false));
    {
        '__zr_blk_117: {
            let mut __zr_live_118: crate::zr_rt::Live<Lease<String>> = crate::zr_rt::Live(::std::option::Option::None);
            let mut __zr_live_119: crate::zr_rt::Live<Lease<String>> = crate::zr_rt::Live(::std::option::Option::None);
            let mut __zr_pending_122: ::std::option::Option<()> = ::std::option::Option::None;
            let mut __zr_pending_123: ::std::option::Option<()> = ::std::option::Option::None;
            let __zr_once_127 = crate::zr_rt::Once;
            let mut __zr_result_128 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_127);
                __zr_live_118.0 = ::std::option::Option::Some(Lease::<String> { id: 1, value: String::from("uno") });
                __zr_live_119.0 = ::std::option::Option::Some(Lease::<String> { id: 2, value: String::from("dos") });
                __zr_pending_122 = ::std::option::Option::Some(());
                __zr_pending_123 = ::std::option::Option::Some(());
            }));
            let __zr_failed_129 = __zr_result_128.is_err();
            let mut __zr_cleanup_result_130: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some(()) = __zr_pending_123.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_130, __zr_failed_129, || {
                    println!("defer B");
                });
            }
            if let ::std::option::Option::Some(()) = __zr_pending_122.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_130, __zr_failed_129, || {
                    println!("defer A");
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_131) = __zr_cleanup_result_130 { __zr_result_128 = ::std::result::Result::Err(__zr_cleanup_failure_131); }
            match __zr_result_128 {
                Ok(__zr_tmp_125) => {
                    __zr_tmp_125
                },
                Err(__zr_tmp_126) => {
                    ::std::panic::resume_unwind(__zr_tmp_126)
                },
            }
        }
    };
    {
        '__zr_blk_132: {
            enum __zr_actions_134<P0> {
                Action0(P0),
            }
            let mut __zr_pending_135: ::std::vec::Vec<__zr_actions_134<(Lease<String>,)>> = ::std::vec::Vec::new();
            let __zr_once_140 = crate::zr_rt::Once;
            let mut __zr_result_141 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_140);
                {
                    '__zr_blk_137: {
                        let moved: Lease<String> = Lease::<String> { id: 5, value: String::from("cinco") };
                        __zr_pending_135.push(__zr_actions_134::Action0((moved,)));
                    }
                };
                println!("antes de captura");
            }));
            let __zr_failed_142 = __zr_result_141.is_err();
            let mut __zr_cleanup_result_143: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            while let ::std::option::Option::Some(__zr_action_144) = __zr_pending_135.pop() {
                match __zr_action_144 {
                    __zr_actions_134::Action0((mut __zr_deferred_133,)) => {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_143, __zr_failed_142, || {
                            let mut __zr_deferred_133 = __zr_deferred_133;
                            println!("captura {}", __zr_deferred_133.value);
                        });
                    }
                }
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_145) = __zr_cleanup_result_143 { __zr_result_141 = ::std::result::Result::Err(__zr_cleanup_failure_145); }
            match __zr_result_141 {
                Ok(__zr_tmp_138) => {
                    __zr_tmp_138
                },
                Err(__zr_tmp_139) => {
                    ::std::panic::resume_unwind(__zr_tmp_139)
                },
            }
        }
    };
    {
        '__zr_blk_146: {
            let mut __zr_live_147: crate::zr_rt::Live<Pair> = crate::zr_rt::Live(::std::option::Option::None);
            let mut __zr_pending_150: ::std::option::Option<()> = ::std::option::Option::None;
            let __zr_once_154 = crate::zr_rt::Once;
            let mut __zr_result_155 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_154);
                __zr_live_147.0 = ::std::option::Option::Some(Pair { first: Lease::<String> { id: 6, value: String::from("seis") }, second: Lease::<String> { id: 7, value: String::from("siete") } });
                __zr_pending_150 = ::std::option::Option::Some(());
            }));
            let __zr_failed_156 = __zr_result_155.is_err();
            let mut __zr_cleanup_result_157: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some(()) = __zr_pending_150.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_157, __zr_failed_156, || {
                    println!("pair scope defer");
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_158) = __zr_cleanup_result_157 { __zr_result_155 = ::std::result::Result::Err(__zr_cleanup_failure_158); }
            match __zr_result_155 {
                Ok(__zr_tmp_152) => {
                    __zr_tmp_152
                },
                Err(__zr_tmp_153) => {
                    ::std::panic::resume_unwind(__zr_tmp_153)
                },
            }
        }
    };
    {
        '__zr_blk_159: {
            let fourth: Lease<String> = Lease::<String> { id: 4, value: String::from("cuatro") };
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_161: {
                let mut __zr_live_162: crate::zr_rt::Live<Lease<String>> = crate::zr_rt::Live(::std::option::Option::None);
                let mut __zr_pending_165: ::std::option::Option<()> = ::std::option::Option::None;
                let __zr_once_169 = crate::zr_rt::Once;
                let mut __zr_result_170 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    ::std::mem::drop(__zr_once_169);
                    __zr_live_162.0 = ::std::option::Option::Some(Lease::<String> { id: 3, value: String::from("tres") });
                    __zr_pending_165 = ::std::option::Option::Some(());
                    crate::zr_rt::fail(&("fallo").to_string());
                }));
                let __zr_failed_171 = __zr_result_170.is_err();
                let mut __zr_cleanup_result_172: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_165.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_172, __zr_failed_171, || {
                        println!("defer fallo");
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_173) = __zr_cleanup_result_172 { __zr_result_170 = ::std::result::Result::Err(__zr_cleanup_failure_173); }
                match __zr_result_170 {
                    Ok(__zr_tmp_167) => {
                        __zr_tmp_167
                    },
                    Err(__zr_tmp_168) => {
                        ::std::panic::resume_unwind(__zr_tmp_168)
                    },
                }
            }
        })) {
            Ok(__zr_tmp_174) => {
                __zr_tmp_174
            },
            Err(__zr_tmp_175) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_175.as_ref()) };
                '__zr_blk_161: {
                    println!("{}", e);
                }
            },
        }
    };
}
