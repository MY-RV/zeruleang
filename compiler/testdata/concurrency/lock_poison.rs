#![forbid(unsafe_code)]
// Generado por zer desde lock_poison.zr. No editar.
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

fn normal(r: &::zrrt::refs::Ref<i32>) -> i32 {
    '__zr_acquire_0: {
        let __zr_port_2 = &(r);
        let __zr_port_2 = __zr_port_2.__zr_write();
        let __zr_permit_3 = match __zr_port_2.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_0 };
        let __zr_locked_1 = &mut *__zr_permit_3.__zr_get_mut();
        let __zr_permit_3_body = __zr_permit_3.__zr_body();
        {
            return (*__zr_locked_1);
        }
    };
    return 0;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let r: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(7);
    let otro: ::zrrt::refs::Ref<i32> = <::zrrt::refs::Ref<i32> as ::std::clone::Clone>::clone(&(r));
    let _: Option<ZrError> = ({
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_acquire_5: {
                let __zr_port_7 = &(r);
                let __zr_port_7 = __zr_port_7.__zr_read();
                let __zr_permit_8 = match __zr_port_7.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_5 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                let __zr_locked_6 = &*__zr_permit_8.__zr_get();
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_9: {
                        crate::zr_rt::fail(&("lector").to_string());
                    }
                })
            }
        })) {
            Ok(__zr_tmp_10) => __zr_tmp_10,
            Err(__zr_tmp_11) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_11);
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_9: {
                        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                    }
                })
            },
        }
    }).err();
    println!("{}", normal(&r));
    '__zr_blk_12: for i in 0..2 {
        '__zr_acquire_13: {
            let __zr_port_15 = &(r);
            let __zr_port_15 = __zr_port_15.__zr_write();
            let __zr_permit_16 = match __zr_port_15.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_13 };
            let __zr_locked_14 = &mut *__zr_permit_16.__zr_get_mut();
            let __zr_permit_16_body = __zr_permit_16.__zr_body();
            {
                break '__zr_blk_12;
            }
        };
    }
    let (valor, entrada) = (match '__zr_acquire_17: {
        let __zr_port_19 = &(r);
        let __zr_port_19 = __zr_port_19.__zr_write();
        let __zr_permit_20 = match __zr_port_19.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_17 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_18 = &mut *__zr_permit_20.__zr_get_mut();
        let __zr_permit_20_body = __zr_permit_20.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_21: {
                break '__zr_blk_21 ZrError::from(("valor").to_string());
            }
        })
    } { ::std::result::Result::Ok(__zr_value_22) => (Some(__zr_value_22), None), ::std::result::Result::Err(__zr_error_23) => (None, Some(__zr_error_23)) });
    if !(entrada).is_some() {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((valor).as_ref().unwrap())));
    }
    let _: Option<ZrError> = ('__zr_acquire_24: {
        let __zr_port_26 = &(r);
        let __zr_port_26 = __zr_port_26.__zr_write();
        let __zr_group_27 = ::zrrt::refs::Group::new(::std::vec![__zr_port_26.__zr_target()]).__zr_options(::zrrt::refs::LockOptions { immediate: false, poisoned_error: true, token: None });
        let __zr_permit_28 = match __zr_group_27.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_24 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_25 = &mut *__zr_port_26.__zr_get_mut(&__zr_permit_28);
        let __zr_permit_28_body = __zr_permit_28.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_29: {
                {
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        '__zr_blk_31: {
                            crate::zr_rt::fail(&("dentro").to_string());
                        }
                    })) {
                        Ok(__zr_tmp_32) => {
                            __zr_tmp_32
                        },
                        Err(__zr_tmp_33) => {
                            let mut e = crate::zr_rt::caught_error(__zr_tmp_33);
                            '__zr_blk_31: {
                                (*__zr_locked_25) += 1;
                            }
                        },
                    }
                };
                println!("{}", (*__zr_locked_25));
            }
        })
    }).err();
    let err: Option<ZrError> = ({
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_acquire_35: {
                let __zr_port_37 = &(r);
                let __zr_port_37 = __zr_port_37.__zr_write();
                let __zr_permit_38 = match __zr_port_37.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_35 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                let __zr_locked_36 = &mut *__zr_permit_38.__zr_get_mut();
                let __zr_permit_38_body = __zr_permit_38.__zr_body();
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_39: {
                        (*__zr_locked_36) -= 2;
                        crate::zr_rt::fail(&("fuera").to_string());
                    }
                })
            }
        })) {
            Ok(__zr_tmp_40) => __zr_tmp_40,
            Err(__zr_tmp_41) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_41);
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_39: {
                        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                        let fallo: Option<ZrError> = ('__zr_acquire_42: {
                            let __zr_port_44 = &(otro);
                            let __zr_port_44 = __zr_port_44.__zr_read();
                            let __zr_group_45 = ::zrrt::refs::Group::new(::std::vec![__zr_port_44.__zr_target()]).__zr_options(::zrrt::refs::LockOptions { immediate: false, poisoned_error: true, token: None });
                            let __zr_permit_46 = match __zr_group_45.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_42 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                            let __zr_locked_43 = &*__zr_port_44.__zr_get(&__zr_permit_46);
                            ::std::result::Result::<_, ZrError>::Ok({
                                '__zr_blk_47: {
                                    println!("no entra");
                                }
                            })
                        }).err();
                        println!("{}", (fallo).is_some());
                        let _: Option<ZrError> = ('__zr_acquire_48: {
                            let __zr_port_50 = &(otro);
                            let __zr_port_50 = __zr_port_50.__zr_read();
                            let __zr_group_51 = ::zrrt::refs::Group::new(::std::vec![__zr_port_50.__zr_target()]).__zr_options(::zrrt::refs::LockOptions { immediate: true, poisoned_error: false, token: None });
                            let __zr_permit_52 = match __zr_group_51.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_48 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                            let __zr_locked_49 = &*__zr_port_50.__zr_get(&__zr_permit_52);
                            ::std::result::Result::<_, ZrError>::Ok({
                                '__zr_blk_53: {
                                    println!("{}", (*__zr_locked_49));
                                }
                            })
                        }).err();
                    }
                })
            },
        }
    }).err();
    println!("{}", !(err).is_some());
    let _: Option<ZrError> = ('__zr_acquire_54: {
        let __zr_port_56 = &(otro);
        let __zr_port_56 = __zr_port_56.__zr_write();
        let __zr_permit_57 = match __zr_port_56.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_54 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_55 = &mut *__zr_permit_57.__zr_get_mut();
        let __zr_permit_57_body = __zr_permit_57.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_58: {
                (*__zr_locked_55) += 2;
            }
        })
    }).err();
    let marca: Option<ZrError> = ('__zr_acquire_59: {
        let __zr_port_61 = &(r);
        let __zr_port_61 = __zr_port_61.__zr_read();
        let __zr_group_62 = ::zrrt::refs::Group::new(::std::vec![__zr_port_61.__zr_target()]).__zr_options(::zrrt::refs::LockOptions { immediate: false, poisoned_error: true, token: None });
        let __zr_permit_63 = match __zr_group_62.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_59 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_60 = &*__zr_port_61.__zr_get(&__zr_permit_63);
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_64: {
                println!("sigue marcada");
            }
        })
    }).err();
    println!("{}", (marca).is_some());
}
