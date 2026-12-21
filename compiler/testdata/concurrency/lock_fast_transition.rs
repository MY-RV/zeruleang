#![forbid(unsafe_code)]
// Generado por zer desde lock_fast_transition.zr. No editar.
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

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let x: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(3);
    let y: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(5);
    let alias: ::zrrt::refs::Ref<i32> = <::zrrt::refs::Ref<i32> as ::std::clone::Clone>::clone(&(x));
    let _: Option<ZrError> = ({
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_acquire_1: {
                let __zr_port_4 = &(x);
                let __zr_port_4 = __zr_port_4.__zr_write();
                let __zr_permit_5 = match __zr_port_4.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_1 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                let __zr_locked_3 = &mut *__zr_permit_5.__zr_get_mut();
                let __zr_permit_5_body = __zr_permit_5.__zr_body();
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_6: {
                        (*__zr_locked_3) += 1;
                        let _: Option<ZrError> = ('__zr_acquire_7: {
                            let __zr_port_10 = &(y);
                            let __zr_port_10 = __zr_port_10.__zr_write();
                            let __zr_permit_11 = match __zr_port_10.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_7 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                            let __zr_locked_9 = &mut *__zr_permit_11.__zr_get_mut();
                            let __zr_permit_11_body = __zr_permit_11.__zr_body();
                            ::std::result::Result::<_, ZrError>::Ok({
                                '__zr_blk_12: {
                                    (*__zr_locked_9) += (*__zr_locked_3);
                                }
                            })
                        }).err();
                        let sin: Option<ZrError> = ('__zr_acquire_13: {
                            let __zr_port_15 = &(alias);
                            let __zr_port_15 = __zr_port_15.__zr_read();
                            let __zr_permit_16 = match __zr_port_15.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_13 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                            let __zr_locked_14 = &*__zr_permit_16.__zr_get();
                            ::std::result::Result::<_, ZrError>::Ok({
                                '__zr_blk_17: {
                                    println!("entró sin token");
                                }
                            })
                        }).err();
                        println!("{}", (sin).is_some());
                        (*__zr_locked_3) += 2;
                        crate::zr_rt::fail(&("falló la escritura").to_string());
                    }
                })
            }
        })) {
            Ok(__zr_tmp_18) => __zr_tmp_18,
            Err(__zr_tmp_19) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_19);
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_6: {
                        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                    }
                })
            },
        }
    }).err();
    let marcado: Option<ZrError> = ('__zr_acquire_20: {
        let __zr_port_22 = &(alias);
        let __zr_port_22 = __zr_port_22.__zr_read();
        let __zr_group_23 = ::zrrt::refs::Group::new(::std::vec![__zr_port_22.__zr_target()]).__zr_options(::zrrt::refs::LockOptions { immediate: false, poisoned_error: true, token: None });
        let __zr_permit_24 = match __zr_group_23.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_20 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_21 = &*__zr_port_22.__zr_get(&__zr_permit_24);
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_25: {
                println!("ignoró la marca");
            }
        })
    }).err();
    println!("{}", (marcado).is_some());
    let _: Option<ZrError> = ('__zr_acquire_26: {
        let __zr_port_28 = &(alias);
        let __zr_port_28 = __zr_port_28.__zr_read();
        let __zr_permit_29 = match __zr_port_28.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_26 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_27 = &*__zr_permit_29.__zr_get();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_30: {
                println!("{}", (*__zr_locked_27));
            }
        })
    }).err();
    let _: Option<ZrError> = ('__zr_acquire_31: {
        let __zr_port_33 = &(y);
        let __zr_port_33 = __zr_port_33.__zr_read();
        let __zr_group_34 = ::zrrt::refs::Group::new(::std::vec![__zr_port_33.__zr_target()]).__zr_options(::zrrt::refs::LockOptions { immediate: false, poisoned_error: true, token: None });
        let __zr_permit_35 = match __zr_group_34.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_31 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_32 = &*__zr_port_33.__zr_get(&__zr_permit_35);
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_36: {
                println!("{}", (*__zr_locked_32));
            }
        })
    }).err();
}
