#![forbid(unsafe_code)]
// Generado por zer desde lock_fast_token.zr. No editar.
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

fn sumar(p: &::zrrt::refs::WriteLock<i32>, y: &::zrrt::refs::Ref<i32>, t: &::zrrt::refs::LockToken) {
    let _: Option<ZrError> = ('__zr_acquire_0: {
        let __zr_port_2 = &(p);
        let __zr_port_5 = &(y);
        let __zr_port_5 = __zr_port_5.__zr_write();
        let __zr_group_6 = ::zrrt::refs::Group::new(::std::vec![__zr_port_2.__zr_target(), __zr_port_5.__zr_target()]).__zr_options(::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: Some(t) });
        let __zr_permit_7 = match __zr_group_6.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_0 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_1 = &mut *__zr_port_2.__zr_get_mut(&__zr_permit_7);
        let __zr_locked_4 = &mut *__zr_port_5.__zr_get_mut(&__zr_permit_7);
        let __zr_permit_7_body = __zr_permit_7.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_8: {
                (*__zr_locked_1) += 2;
                (*__zr_locked_4) += 3;
                crate::zr_rt::fail(&("falló el hijo").to_string());
            }
        })
    }).err();
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let x: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(1);
    let y: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(0);
    let alias: ::zrrt::refs::WriteLock<i32> = <::zrrt::refs::WriteLock<i32> as ::std::clone::Clone>::clone(&((*(x).__zr_write())));
    let _: Option<ZrError> = ('__zr_acquire_9: {
        let __zr_port_11 = &(x);
        let __zr_port_11 = __zr_port_11.__zr_write();
        let __zr_group_12 = ::zrrt::refs::Group::new(::std::vec![__zr_port_11.__zr_target()]);
        let __zr_permit_13 = match __zr_group_12.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_9 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let token = __zr_permit_13.__zr_token();
        let __zr_permit_13_body = __zr_permit_13.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_14: {
                {
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        '__zr_blk_16: {
                            sumar(&alias, &y, token);
                        }
                    })) {
                        Ok(__zr_tmp_17) => {
                            __zr_tmp_17
                        },
                        Err(__zr_tmp_18) => {
                            let mut e = crate::zr_rt::caught_error(__zr_tmp_18);
                            '__zr_blk_16: {
                                println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                            }
                        },
                    }
                };
                let mal: Option<ZrError> = ('__zr_acquire_19: {
                    let __zr_port_22 = &(alias);
                    let __zr_port_25 = &(y);
                    let __zr_port_25 = __zr_port_25.__zr_read();
                    let __zr_group_26 = ::zrrt::refs::Group::new(::std::vec![__zr_port_22.__zr_target(), __zr_port_25.__zr_target()]).__zr_options(::zrrt::refs::LockOptions { immediate: false, poisoned_error: true, token: Some(token) });
                    let __zr_permit_27 = match __zr_group_26.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_19 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                    let __zr_locked_21 = &mut *__zr_port_22.__zr_get_mut(&__zr_permit_27);
                    let __zr_locked_24 = &*__zr_port_25.__zr_get(&__zr_permit_27);
                    let __zr_permit_27_body = __zr_permit_27.__zr_body();
                    ::std::result::Result::<_, ZrError>::Ok({
                        '__zr_blk_28: {
                            println!("entró");
                        }
                    })
                }).err();
                println!("{}", (mal).is_some());
                let sin: Option<ZrError> = ('__zr_acquire_29: {
                    let __zr_port_31 = &(alias);
                    let __zr_group_32 = ::zrrt::refs::Group::new(::std::vec![__zr_port_31.__zr_target()]).__zr_options(::zrrt::refs::LockOptions { immediate: true, poisoned_error: false, token: None });
                    let __zr_permit_33 = match __zr_group_32.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_29 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                    let __zr_locked_30 = &mut *__zr_port_31.__zr_get_mut(&__zr_permit_33);
                    let __zr_permit_33_body = __zr_permit_33.__zr_body();
                    ::std::result::Result::<_, ZrError>::Ok({
                        '__zr_blk_34: {
                            println!("soltó al padre");
                        }
                    })
                }).err();
                println!("{}", (sin).is_some());
                let _: Option<ZrError> = ('__zr_acquire_35: {
                    let __zr_port_37 = &(alias);
                    let __zr_group_38 = ::zrrt::refs::Group::new(::std::vec![__zr_port_37.__zr_target()]).__zr_options(::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: Some(token) });
                    let __zr_permit_39 = match __zr_group_38.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_35 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                    let __zr_locked_36 = &mut *__zr_port_37.__zr_get_mut(&__zr_permit_39);
                    let __zr_permit_39_body = __zr_permit_39.__zr_body();
                    ::std::result::Result::<_, ZrError>::Ok({
                        '__zr_blk_40: {
                            (*__zr_locked_36) += 4;
                        }
                    })
                }).err();
                let mut __zr_loan_41 = __zr_port_11.__zr_get_mut(&__zr_permit_13);
                let __zr_locked_42 = &mut *__zr_loan_41;
                println!("{}", (*__zr_locked_42));
            }
        })
    }).err();
    let _: Option<ZrError> = ('__zr_acquire_43: {
        let __zr_port_45 = &(x);
        let __zr_port_45 = __zr_port_45.__zr_read();
        let __zr_group_46 = ::zrrt::refs::Group::new(::std::vec![__zr_port_45.__zr_target()]).__zr_options(::zrrt::refs::LockOptions { immediate: false, poisoned_error: true, token: None });
        let __zr_permit_47 = match __zr_group_46.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_43 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_44 = &*__zr_port_45.__zr_get(&__zr_permit_47);
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_48: {
                println!("{}", (*__zr_locked_44));
            }
        })
    }).err();
    println!("{}", {
        let mut __zr_targets_49 = ::std::vec![];
        let __zr_saved_port_27 = &(y);
        let __zr_saved_port_27 = __zr_saved_port_27.__zr_read();
        __zr_targets_49.push(__zr_saved_port_27.__zr_target());
        ::zrrt::refs::LockKey::__zr_keys(__zr_targets_49).__zr_any_poisoned()
    });
}
