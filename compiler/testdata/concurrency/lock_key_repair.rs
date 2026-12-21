#![forbid(unsafe_code)]
// Generado por zer desde lock_key_repair.zr. No editar.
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

fn marca(k: &::zrrt::refs::LockKey<'_>) -> bool {
    return (k).__zr_any_poisoned();
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let x: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(10);
    let y: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(20);
    let mut __zr_targets_0 = ::std::vec![];
    let __zr_saved_port_4 = &(x);
    let __zr_saved_port_4 = __zr_saved_port_4.__zr_read();
    __zr_targets_0.push(__zr_saved_port_4.__zr_target());
    let __zr_saved_port_6 = &(y);
    let __zr_saved_port_6 = __zr_saved_port_6.__zr_read();
    __zr_targets_0.push(__zr_saved_port_6.__zr_target());
    let otras = ::zrrt::refs::LockKey::__zr_keys(__zr_targets_0);
    let mut __zr_targets_1 = ::std::vec![];
    let __zr_saved_port_8 = &(x);
    let __zr_saved_port_8 = __zr_saved_port_8.__zr_write();
    __zr_targets_1.push(__zr_saved_port_8.__zr_target());
    let __zr_saved_port_10 = &(y);
    let __zr_saved_port_10 = __zr_saved_port_10.__zr_write();
    __zr_targets_1.push(__zr_saved_port_10.__zr_target());
    let ambas = ::zrrt::refs::LockKey::__zr_keys(__zr_targets_1);
    let _: Option<ZrError> = ({
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_acquire_3: {
                let mut __zr_targets_4 = ::std::vec![];
                __zr_targets_4.extend((ambas).__zr_targets());
                let __zr_group_8 = ::zrrt::refs::Group::new(__zr_targets_4);
                let __zr_permit_9 = match __zr_group_8.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_3 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                let __zr_permit_9_body = __zr_permit_9.__zr_body();
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_10: {
                        let mut __zr_loan_11 = __zr_saved_port_8.__zr_get_mut(&__zr_permit_9);
                        let __zr_locked_12 = &mut *__zr_loan_11;
                        (*__zr_locked_12) -= 5;
                        crate::zr_rt::fail(&("a medias").to_string());
                    }
                })
            }
        })) {
            Ok(__zr_tmp_13) => __zr_tmp_13,
            Err(__zr_tmp_14) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_14);
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_10: {
                        println!("{}", (otras).__zr_any_poisoned());
                    }
                })
            },
        }
    }).err();
    let _: Option<ZrError> = ('__zr_acquire_15: {
        let mut __zr_targets_16 = ::std::vec![];
        __zr_targets_16.extend((ambas).__zr_targets());
        let __zr_group_20 = ::zrrt::refs::Group::new(__zr_targets_16);
        let __zr_permit_21 = match __zr_group_20.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_15 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let key = __zr_permit_21.__zr_key();
        let token = __zr_permit_21.__zr_token();
        let __zr_permit_21_body = __zr_permit_21.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_22: {
                let mut __zr_loan_23 = __zr_saved_port_8.__zr_get_mut(&__zr_permit_21);
                let __zr_locked_24 = &mut *__zr_loan_23;
                if marca(&key) {
                    (*__zr_locked_24) += 5;
                    (key).__zr_clear_poison();
                }
                ::std::mem::drop(__zr_loan_23);
                let _: Option<ZrError> = ('__zr_acquire_25: {
                    let __zr_port_27 = &(x);
                    let __zr_port_27 = __zr_port_27.__zr_read();
                    let __zr_group_28 = ::zrrt::refs::Group::new(::std::vec![__zr_port_27.__zr_target()]).__zr_options(::zrrt::refs::LockOptions { immediate: false, poisoned_error: true, token: Some(token) });
                    let __zr_permit_29 = match __zr_group_28.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_25 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                    let __zr_locked_26 = &*__zr_port_27.__zr_get(&__zr_permit_29);
                    ::std::result::Result::<_, ZrError>::Ok({
                        '__zr_blk_30: {
                            println!("{}", (*__zr_locked_26));
                        }
                    })
                }).err();
                println!("{}", (key).__zr_any_poisoned());
            }
        })
    }).err();
    let _: Option<ZrError> = ({
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_acquire_32: {
                let mut __zr_targets_33 = ::std::vec![];
                __zr_targets_33.extend((ambas).__zr_targets());
                let __zr_group_36 = ::zrrt::refs::Group::new(__zr_targets_33).__zr_options(::zrrt::refs::LockOptions { immediate: false, poisoned_error: true, token: None });
                let __zr_permit_37 = match __zr_group_36.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_32 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                let __zr_permit_37_body = __zr_permit_37.__zr_body();
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_38: {
                        let mut __zr_loan_39 = __zr_saved_port_10.__zr_get_mut(&__zr_permit_37);
                        let __zr_locked_40 = &mut *__zr_loan_39;
                        (*__zr_locked_40) += 1;
                        crate::zr_rt::fail(&("otra vez").to_string());
                    }
                })
            }
        })) {
            Ok(__zr_tmp_41) => __zr_tmp_41,
            Err(__zr_tmp_42) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_42);
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_38: {
                    }
                })
            },
        }
    }).err();
    println!("{}", {
        let mut __zr_targets_43 = ::std::vec![];
        let __zr_saved_port_24 = &(x);
        let __zr_saved_port_24 = __zr_saved_port_24.__zr_read();
        __zr_targets_43.push(__zr_saved_port_24.__zr_target());
        ::zrrt::refs::LockKey::__zr_keys(__zr_targets_43).__zr_any_poisoned()
    });
    println!("{}", {
        let mut __zr_targets_44 = ::std::vec![];
        let __zr_saved_port_26 = &(y);
        let __zr_saved_port_26 = __zr_saved_port_26.__zr_read();
        __zr_targets_44.push(__zr_saved_port_26.__zr_target());
        ::zrrt::refs::LockKey::__zr_keys(__zr_targets_44).__zr_any_poisoned()
    });
    (otras).__zr_clear_poison();
    let _: Option<ZrError> = ('__zr_acquire_45: {
        let mut __zr_targets_46 = ::std::vec![];
        __zr_targets_46.extend((ambas).__zr_targets());
        let __zr_group_49 = ::zrrt::refs::Group::new(__zr_targets_46).__zr_options(::zrrt::refs::LockOptions { immediate: false, poisoned_error: true, token: None });
        let __zr_permit_50 = match __zr_group_49.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_45 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let key = __zr_permit_50.__zr_key();
        let __zr_permit_50_body = __zr_permit_50.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_51: {
                println!("{}", (key).__zr_any_poisoned());
                let mut __zr_loan_52 = __zr_saved_port_8.__zr_get_mut(&__zr_permit_50);
                let __zr_locked_53 = &mut *__zr_loan_52;
                let mut __zr_loan_54 = __zr_saved_port_10.__zr_get_mut(&__zr_permit_50);
                let __zr_locked_55 = &mut *__zr_loan_54;
                println!("{}", (*__zr_locked_53) + (*__zr_locked_55));
            }
        })
    }).err();
}
