#![forbid(unsafe_code)]
// Generado por zer desde rescue_selection.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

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
}

fn fallar(rama: &str) -> i32 {
    crate::zr_rt::fail(&(rama).to_string());
}

fn condicion(n: i32, indice: i32) -> bool {
    if n == -1 - indice {
        crate::zr_rt::fail(&(format!("condición {}", indice)).to_string());
    }
    return n == indice;
}

fn elegir(n: i32) -> i32 {
    return {
        let mut __zr_selected_6 = false;
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_1: {
                if condicion(n, 0) {
                    __zr_selected_6 = true;
                    break '__zr_blk_1 fallar("if");
                } else if condicion(n, 1) {
                    __zr_selected_6 = true;
                    break '__zr_blk_1 fallar("elif");
                } else if n == 2 {
                    __zr_selected_6 = true;
                    enum __zr_flow_2<Value, Exit0> {
                        Value(Value),
                        Exit0(Exit0),
                    }
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_2<(), i32> {
                        __zr_flow_2::Value({
                            return __zr_flow_2::Exit0(fallar("local"));
                        })
                    })) {
                        Ok(__zr_flow_2::Value(__zr_tmp_3)) => {
                            unreachable!()
                        },
                        Ok(__zr_flow_2::Exit0(__zr_tmp_3)) => {
                            break '__zr_blk_1 __zr_tmp_3;
                        },
                        Err(__zr_tmp_4) => {
                            let _ = crate::zr_rt::caught_error(__zr_tmp_4);
                            break '__zr_blk_1 2;
                        },
                    }
                } else if n == 3 {
                    __zr_selected_6 = true;
                    enum __zr_flow_5<Value, Exit0> {
                        Value(Value),
                        Exit0(Exit0),
                    }
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_5<(), i32> {
                        __zr_flow_5::Value({
                            return __zr_flow_5::Exit0(fallar("local"));
                        })
                    })) {
                        Ok(__zr_flow_5::Value(__zr_tmp_6)) => {
                            unreachable!()
                        },
                        Ok(__zr_flow_5::Exit0(__zr_tmp_6)) => {
                            break '__zr_blk_1 __zr_tmp_6;
                        },
                        Err(__zr_tmp_7) => {
                            let _ = crate::zr_rt::caught_error(__zr_tmp_7);
                            break '__zr_blk_1 fallar("rescate local");
                        },
                    }
                } else {
                    __zr_selected_6 = true;
                    break '__zr_blk_1 fallar("else");
                }
            }
        })) {
            Ok(__zr_tmp_8) => {
                __zr_tmp_8
            },
            Err(__zr_tmp_9) => {
                if !__zr_selected_6 { ::std::panic::resume_unwind(__zr_tmp_9); }
                let mut e = crate::zr_rt::caught_error(__zr_tmp_9);
                '__zr_blk_1: {
                    println!("valor {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                    break '__zr_blk_1 9;
                }
            },
        }
    };
}

fn ejecutar(n: i32) {
    {
        let mut __zr_selected_17 = false;
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            if condicion(n, 0) {
                __zr_selected_17 = true;
                fallar("if");
            } else if condicion(n, 1) {
                __zr_selected_17 = true;
                fallar("elif");
            } else if n == 2 {
                __zr_selected_17 = true;
                match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    fallar("local");
                })) {
                    Ok(__zr_tmp_12) => {
                        __zr_tmp_12
                    },
                    Err(__zr_tmp_13) => {
                        let mut e = crate::zr_rt::caught_error(__zr_tmp_13);
                        println!("propio {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                    },
                }
            } else if n == 3 {
                __zr_selected_17 = true;
                match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    fallar("local");
                })) {
                    Ok(__zr_tmp_15) => {
                        __zr_tmp_15
                    },
                    Err(__zr_tmp_16) => {
                        let _ = crate::zr_rt::caught_error(__zr_tmp_16);
                        crate::zr_rt::fail(&("rescate local").to_string());
                    },
                }
            } else {
                __zr_selected_17 = true;
                fallar("else");
            }
        })) {
            Ok(__zr_tmp_17) => {
                __zr_tmp_17
            },
            Err(__zr_tmp_18) => {
                if !__zr_selected_17 { ::std::panic::resume_unwind(__zr_tmp_18); }
                let mut e = crate::zr_rt::caught_error(__zr_tmp_18);
                println!("instrucción {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
            },
        }
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    '__zr_blk_19: for i in (&(vec![-1, -2, 0, 1, 2, 3, 4])).iter() {
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_21: {
                    println!("{}", elegir((*i)));
                }
            })) {
                Ok(__zr_tmp_22) => {
                    __zr_tmp_22
                },
                Err(__zr_tmp_23) => {
                    let mut e = crate::zr_rt::caught_error(__zr_tmp_23);
                    '__zr_blk_21: {
                        println!("fuera del valor {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                    }
                },
            }
        };
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_25: {
                    ejecutar((*i));
                }
            })) {
                Ok(__zr_tmp_26) => {
                    __zr_tmp_26
                },
                Err(__zr_tmp_27) => {
                    let mut e = crate::zr_rt::caught_error(__zr_tmp_27);
                    '__zr_blk_25: {
                        println!("fuera de la instrucción {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                    }
                },
            }
        };
    }
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_29: {
                if condicion(-1, 0) {
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let _ = 4;
                    })) {
                        Ok(__zr_tmp_31) => {
                            __zr_tmp_31
                        },
                        Err(__zr_tmp_32) => {
                            let _ = crate::zr_rt::caught_error(__zr_tmp_32);
                            let _ = 5;
                        },
                    }
                } else {
                    let _ = 6;
                }
            }
        })) {
            Ok(__zr_tmp_33) => {
                __zr_tmp_33
            },
            Err(__zr_tmp_34) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_34);
                '__zr_blk_29: {
                    println!("exterior {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
    println!("fin");
}
