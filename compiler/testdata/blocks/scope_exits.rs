#![forbid(unsafe_code)]
// Generado por zer desde scope_exits.zr. No editar.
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

fn choose(n: i32) -> String {
    enum __zr_flow_0<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_0<(), String> {
        __zr_flow_0::Value({
            let label: String = {
                '__zr_blk_1: {
                    if n > 0 {
                        '__zr_blk_2: for i in 0..3 {
                            if i == n {
                                break '__zr_blk_1 String::from("encontrado");
                            }
                        }
                        break '__zr_blk_1 String::from("positivo");
                    } else if n < 0 {
                        crate::zr_rt::fail(&("negativo").to_string());
                    } else {
                        break '__zr_blk_1 String::from("cero");
                    }
                }
            };
            return __zr_flow_0::Exit0(label);
        })
    })) {
        Ok(__zr_flow_0::Value(__zr_tmp_3)) => {
            unreachable!()
        },
        Ok(__zr_flow_0::Exit0(__zr_tmp_3)) => {
            return __zr_tmp_3;
        },
        Err(__zr_tmp_4) => {
            let mut e = crate::zr_rt::caught_error(__zr_tmp_4);
            return format!("recuperado: {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
        },
    }
}

fn escape() -> i32 {
    let value: i32 = ('__zr_blk_5: {
    match 1 {
        1 => {
            let result: i32 = {
                enum __zr_flow_6<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_6<i32, i32> {
                    __zr_flow_6::Value({
                        '__zr_blk_7: {
                            return __zr_flow_6::Exit0(42);
                        }
                    })
                })) {
                    Ok(__zr_flow_6::Value(__zr_tmp_8)) => {
                        __zr_tmp_8
                    },
                    Ok(__zr_flow_6::Exit0(__zr_tmp_8)) => {
                        return __zr_tmp_8;
                    },
                    Err(__zr_tmp_9) => {
                        let mut e = crate::zr_rt::caught_error(__zr_tmp_9);
                        '__zr_blk_7: {
                            break '__zr_blk_7 0;
                        }
                    },
                }
            };
            break '__zr_blk_5 result;
        },
        _ => {
            break '__zr_blk_5 0;
        },
    }
});
    return value;
}

fn guardSwitch(c: bool) -> i32 {
    match c {
        true => {
            return 2;
        },
        false => {
            println!("guard");
        },
    }
    return 3;
}

fn nested() -> i32 {
    let a: i32 = {
        enum __zr_flow_10<Value, Exit0> {
            Value(Value),
            Exit0(Exit0),
        }
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_10<i32, i32> {
            __zr_flow_10::Value({
                '__zr_blk_11: {
                    let b: i32 = {
                        enum __zr_flow_12<Value, Exit0> {
                            Value(Value),
                            Exit0(Exit0),
                        }
                        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_12<i32, i32> {
                            __zr_flow_12::Value({
                                '__zr_blk_13: {
                                    let c: i32 = {
                                        enum __zr_flow_14<Value, Exit0> {
                                            Value(Value),
                                            Exit0(Exit0),
                                        }
                                        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_14<i32, i32> {
                                            __zr_flow_14::Value({
                                                '__zr_blk_15: {
                                                    return __zr_flow_14::Exit0(77);
                                                }
                                            })
                                        })) {
                                            Ok(__zr_flow_14::Value(__zr_tmp_16)) => {
                                                __zr_tmp_16
                                            },
                                            Ok(__zr_flow_14::Exit0(__zr_tmp_16)) => {
                                                return __zr_flow_12::Exit0(__zr_tmp_16);
                                            },
                                            Err(__zr_tmp_17) => {
                                                let mut e = crate::zr_rt::caught_error(__zr_tmp_17);
                                                '__zr_blk_15: {
                                                    break '__zr_blk_15 0;
                                                }
                                            },
                                        }
                                    };
                                    break '__zr_blk_13 c;
                                }
                            })
                        })) {
                            Ok(__zr_flow_12::Value(__zr_tmp_18)) => {
                                __zr_tmp_18
                            },
                            Ok(__zr_flow_12::Exit0(__zr_tmp_18)) => {
                                return __zr_flow_10::Exit0(__zr_tmp_18);
                            },
                            Err(__zr_tmp_19) => {
                                let mut e = crate::zr_rt::caught_error(__zr_tmp_19);
                                '__zr_blk_13: {
                                    break '__zr_blk_13 1;
                                }
                            },
                        }
                    };
                    break '__zr_blk_11 b;
                }
            })
        })) {
            Ok(__zr_flow_10::Value(__zr_tmp_20)) => {
                __zr_tmp_20
            },
            Ok(__zr_flow_10::Exit0(__zr_tmp_20)) => {
                return __zr_tmp_20;
            },
            Err(__zr_tmp_21) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_21);
                '__zr_blk_11: {
                    break '__zr_blk_11 2;
                }
            },
        }
    };
    return a;
}

fn escapeError() -> Option<ZrError> {
    let value: i32 = ('__zr_blk_22: {
    match 1 {
        1 => {
            return Some(ZrError::from(("salida error").to_string()));
        },
        _ => {
            break '__zr_blk_22 0;
        },
    }
});
    return None;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    println!("{}", choose(2));
    println!("{}", choose(0));
    println!("{}", choose(-1));
    println!("{}", escape());
    println!("{}", guardSwitch(true));
    println!("{}", nested());
    println!("{}", (escapeError()).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let value: i32 = {
        '__zr_blk_23: {
            let mut __zr_pending_26: ::std::option::Option<()> = ::std::option::Option::None;
            enum __zr_flow_27<Value, Exit0> {
                Value(Value),
                Exit0(Exit0),
            }
            let __zr_once_34 = crate::zr_rt::Once;
            let mut __zr_result_35 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_27<(), i32> {
                ::std::mem::drop(__zr_once_34);
                __zr_flow_27::Value({
                    __zr_pending_26 = ::std::option::Option::Some(());
                    let part: i32 = {
                        enum __zr_flow_28<Value, Exit0> {
                            Value(Value),
                            Exit0(Exit0),
                        }
                        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_28<i32, i32> {
                            __zr_flow_28::Value({
                                '__zr_blk_29: {
                                    return __zr_flow_28::Exit0(8);
                                }
                            })
                        })) {
                            Ok(__zr_flow_28::Value(__zr_tmp_30)) => {
                                __zr_tmp_30
                            },
                            Ok(__zr_flow_28::Exit0(__zr_tmp_30)) => {
                                return __zr_flow_27::Exit0(__zr_tmp_30);
                            },
                            Err(__zr_tmp_31) => {
                                let mut e = crate::zr_rt::caught_error(__zr_tmp_31);
                                '__zr_blk_29: {
                                    break '__zr_blk_29 0;
                                }
                            },
                        }
                    };
                    return __zr_flow_27::Exit0(part);
                })
            }));
            let __zr_failed_36 = __zr_result_35.is_err();
            let mut __zr_cleanup_result_37: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some(()) = __zr_pending_26.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_37, __zr_failed_36, || {
                    println!("salida outer");
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_38) = __zr_cleanup_result_37 { crate::zr_rt::cleanup_failed(&mut __zr_result_35, __zr_cleanup_failure_38); }
            match __zr_result_35 {
                Ok(__zr_flow_27::Value(__zr_tmp_32)) => {
                    unreachable!()
                },
                Ok(__zr_flow_27::Exit0(__zr_tmp_32)) => {
                    break '__zr_blk_23 __zr_tmp_32;
                },
                Err(__zr_tmp_33) => {
                    ::std::panic::resume_unwind(__zr_tmp_33)
                },
            }
        }
    };
    println!("{}", value);
    {
        '__zr_blk_39: {
            if true {
                println!("antes");
                break '__zr_blk_39;
                println!("no");
            }
        }
    };
    '__zr_blk_40: {
        match 1 {
            1 => {
                break '__zr_blk_40;
            },
            _ => {
                println!("no");
            },
        }
    }
    'rows: for i in 0..3 {
        {
            enum __zr_flow_41<Value, Exit0, Exit1> {
                Value(Value),
                Exit0(Exit0),
                Exit1(Exit1),
            }
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_41<(), (), ()> {
                __zr_flow_41::Value({
                    '__zr_blk_42: {
                        if i == 0 {
                            return __zr_flow_41::Exit0(());
                        }
                        if i == 2 {
                            return __zr_flow_41::Exit1(());
                        }
                    }
                })
            })) {
                Ok(__zr_flow_41::Value(__zr_tmp_43)) => {
                    __zr_tmp_43
                },
                Ok(__zr_flow_41::Exit0(__zr_tmp_43)) => {
                    continue 'rows;
                },
                Ok(__zr_flow_41::Exit1(__zr_tmp_43)) => {
                    break 'rows;
                },
                Err(__zr_tmp_44) => {
                    let mut e = crate::zr_rt::caught_error(__zr_tmp_44);
                    '__zr_blk_42: {
                        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                    }
                },
            }
        };
        println!("{}", i);
    }
    let result: i32 = {
        '__zr_blk_45: {
            if false {
                crate::zr_rt::fail(&("no").to_string());
            } else {
                break '__zr_blk_45 7;
            }
        }
    };
    let ternary: i32 = if true { 9 } else { crate::zr_rt::fail(&("no").to_string()) };
    println!("{} {}", result, ternary);
}
