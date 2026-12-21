#![forbid(unsafe_code)]
// Generado por zer desde c09_rescue_en_ramas.zr. No editar.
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

fn hayDatos() -> bool {
    return true;
}

fn leerNumero() -> i32 {
    return 0;
}

fn calcular() -> i32 {
    crate::zr_rt::fail(&("sin cálculo").to_string());
}

fn cargar() -> i32 {
    return 7;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let listo: bool = hayDatos();
    let x: i32 = leerNumero();
    let y: i32 = leerNumero();
    let a: i32 = {
        '__zr_blk_0: {
            if listo {
                enum __zr_flow_1<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_1<(), i32> {
                    __zr_flow_1::Value({
                        return __zr_flow_1::Exit0(calcular());
                    })
                })) {
                    Ok(__zr_flow_1::Value(__zr_tmp_2)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_1::Exit0(__zr_tmp_2)) => {
                        break '__zr_blk_0 __zr_tmp_2;
                    },
                    Err(__zr_tmp_3) => {
                        let _ = crate::zr_rt::caught_error(__zr_tmp_3);
                        break '__zr_blk_0 0;
                    },
                }
            } else {
                break '__zr_blk_0 cargar();
            }
        }
    };
    let b: i32 = {
        '__zr_blk_4: {
            if listo {
                enum __zr_flow_5<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_5<(), i32> {
                    __zr_flow_5::Value({
                        return __zr_flow_5::Exit0(calcular());
                    })
                })) {
                    Ok(__zr_flow_5::Value(__zr_tmp_6)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_5::Exit0(__zr_tmp_6)) => {
                        break '__zr_blk_4 __zr_tmp_6;
                    },
                    Err(__zr_tmp_7) => {
                        let _ = crate::zr_rt::caught_error(__zr_tmp_7);
                        break '__zr_blk_4 0;
                    },
                }
            } else {
                enum __zr_flow_8<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_8<(), i32> {
                    __zr_flow_8::Value({
                        return __zr_flow_8::Exit0(cargar());
                    })
                })) {
                    Ok(__zr_flow_8::Value(__zr_tmp_9)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_8::Exit0(__zr_tmp_9)) => {
                        break '__zr_blk_4 __zr_tmp_9;
                    },
                    Err(__zr_tmp_10) => {
                        let _ = crate::zr_rt::caught_error(__zr_tmp_10);
                        break '__zr_blk_4 0;
                    },
                }
            }
        }
    };
    let (c, e) = {
        '__zr_blk_11: {
            if y != 0 {
                enum __zr_flow_12<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_12<(), (Option<i32>, Option<ZrError>)> {
                    __zr_flow_12::Value({
                        return __zr_flow_12::Exit0((Some(x / y), None));
                    })
                })) {
                    Ok(__zr_flow_12::Value(__zr_tmp_13)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_12::Exit0(__zr_tmp_13)) => {
                        break '__zr_blk_11 __zr_tmp_13;
                    },
                    Err(__zr_tmp_14) => {
                        let _ = crate::zr_rt::caught_error(__zr_tmp_14);
                        break '__zr_blk_11 (None, Some(ZrError::from(("no cabe").to_string())));
                    },
                }
            } else {
                enum __zr_flow_15<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_15<(), (Option<i32>, Option<ZrError>)> {
                    __zr_flow_15::Value({
                        return __zr_flow_15::Exit0((None, Some(ZrError::from(("división por cero").to_string()))));
                    })
                })) {
                    Ok(__zr_flow_15::Value(__zr_tmp_16)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_15::Exit0(__zr_tmp_16)) => {
                        break '__zr_blk_11 __zr_tmp_16;
                    },
                    Err(__zr_tmp_17) => {
                        let _ = crate::zr_rt::caught_error(__zr_tmp_17);
                        break '__zr_blk_11 (None, Some(ZrError::from(("no cabe").to_string())));
                    },
                }
            }
        }
    };
    println!("{} {} {}", a, b, (c).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (e).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}
