#![forbid(unsafe_code)]
// Generado por zer desde lock_result.zr. No editar.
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

fn primero(r: &::zrrt::refs::Ref<i32>) -> i32 {
    '__zr_acquire_0: {
        let __zr_port_2 = &(r);
        let __zr_port_2 = __zr_port_2.__zr_read();
        let __zr_permit_3 = match __zr_port_2.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_0 };
        let __zr_locked_1 = &*__zr_permit_3.__zr_get();
        {
            return (*__zr_locked_1);
        }
    };
    return 0;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let r: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(7);
    println!("{}", primero(&r));
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_acquire_5: {
                let __zr_port_7 = &(r);
                let __zr_port_7 = __zr_port_7.__zr_write();
                let __zr_permit_8 = match __zr_port_7.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_5 };
                let __zr_locked_6 = &mut *__zr_permit_8.__zr_get_mut();
                let __zr_permit_8_body = __zr_permit_8.__zr_body();
                {
                    crate::zr_rt::fail(&("fallo").to_string());
                }
            }
        })) {
            Ok(__zr_tmp_9) => __zr_tmp_9,
            Err(__zr_tmp_10) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_10);
                {
                    '__zr_acquire_11: {
                        let __zr_port_13 = &(r);
                        let __zr_port_13 = __zr_port_13.__zr_read();
                        let __zr_permit_14 = match __zr_port_13.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_11 };
                        let __zr_locked_12 = &*__zr_permit_14.__zr_get();
                        {
                            println!("{}", (*__zr_locked_12));
                        }
                    };
                }
            },
        }
    };
    let v: ::zrrt::refs::VRef<i32> = r.__zr_view();
    let (n, err) = (match '__zr_acquire_15: {
        let __zr_port_17 = &(r);
        let __zr_port_17 = __zr_port_17.__zr_write();
        let __zr_permit_18 = match __zr_port_17.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_15 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_16 = &mut *__zr_permit_18.__zr_get_mut();
        let __zr_permit_18_body = __zr_permit_18.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_19: {
                let intento: Option<ZrError> = ('__zr_acquire_20: {
                    let __zr_port_22 = &(v);
                    let __zr_port_22 = __zr_port_22.__zr_read();
                    let __zr_permit_23 = match __zr_port_22.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_20 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                    let __zr_locked_21 = &*__zr_permit_23.__zr_get();
                    ::std::result::Result::<_, ZrError>::Ok({
                        '__zr_blk_24: {
                            println!("no entra");
                        }
                    })
                }).err();
                if (intento).is_some() {
                    println!("ocupada");
                }
                (*__zr_locked_16) += 1;
                break '__zr_blk_19 (*__zr_locked_16);
            }
        })
    } { ::std::result::Result::Ok(__zr_value_25) => (Some(__zr_value_25), None), ::std::result::Result::Err(__zr_error_26) => (None, Some(__zr_error_26)) });
    if !(err).is_some() {
        println!("{}", (n).unwrap());
    }
    '__zr_acquire_27: {
        let __zr_port_29 = &(r);
        let __zr_port_29 = __zr_port_29.__zr_read();
        let __zr_permit_30 = match __zr_port_29.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_27 };
        let __zr_locked_28 = &*__zr_permit_30.__zr_get();
        {
            let (_, fallo) = (match '__zr_acquire_31: {
                let __zr_port_33 = &(r);
                let __zr_port_33 = __zr_port_33.__zr_write();
                let __zr_permit_34 = match __zr_port_33.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_31 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                let __zr_locked_32 = &mut *__zr_permit_34.__zr_get_mut();
                let __zr_permit_34_body = __zr_permit_34.__zr_body();
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_35: {
                        (*__zr_locked_32) = 0;
                        break '__zr_blk_35 1;
                    }
                })
            } { ::std::result::Result::Ok(__zr_value_36) => (Some(__zr_value_36), None), ::std::result::Result::Err(__zr_error_37) => (None, Some(__zr_error_37)) });
            if (fallo).is_some() {
                println!("sin escritura");
            }
            println!("{}", (*__zr_locked_28));
        }
    };
}
