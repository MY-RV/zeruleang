#![forbid(unsafe_code)]
// Generado por zer desde lock_token.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

pub(crate) trait ZrErrorTrait: 'static + Send {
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
    pub(super) fn raise(error: super::ZrError) -> ! { ::std::panic::panic_any(error) }
    pub(super) fn caught_error(payload: ::std::boxed::Box<dyn ::std::any::Any + Send>) -> super::ZrError {
        let payload = match payload.downcast::<super::ZrError>() { Ok(error) => return *error, Err(payload) => payload };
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
        if let Some(e) = payload.downcast_ref::<super::ZrError>() { return e.to_string(); }
        let message = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap_or("fallo de la máquina");
        if message.contains("overflow") { "overflow entero".to_string() }
        else if message.contains("divide by zero") || message.contains("divisor of zero") { "división entera por cero".to_string() }
        else if message.contains("index out of bounds") { "índice fuera de rango".to_string() }
        else if message.contains("Option::unwrap()") { "valor vacío: revisa si es nil".to_string() }
        else { message.to_string() }
    }
}

#[derive(Clone, Copy)]
struct Cuentas {
    a: i32,
    b: i32,
}

fn abonar(r: &::zrrt::refs::Ref<Cuentas>, t: Option<&::zrrt::refs::LockToken>) {
    let __zr_group_2: Option<&::zrrt::refs::LockToken> = t;
    let __zr_group_3: String = String::from("immediate");
    let err: Option<ZrError> = ('__zr_acquire_0: {
        let __zr_port_2 = &(r);
        let __zr_port_2 = __zr_port_2.__zr_write();
        let __zr_group_4 = ::zrrt::refs::Group::new(::std::vec![__zr_port_2.__zr_target()]).__zr_options(::zrrt::refs::LockOptions { immediate: ((&__zr_group_3).to_string() == ("immediate").to_string()), poisoned_error: false, token: __zr_group_2 });
        let __zr_permit_5 = match __zr_group_4.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_0 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_1 = &mut *__zr_port_2.__zr_get_mut(&__zr_permit_5);
        let __zr_permit_5_body = __zr_permit_5.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_6: {
                (*__zr_locked_1).b += 10;
            }
        })
    }).err();
    if (err).is_some() {
        crate::zr_rt::raise((*((err).as_ref().unwrap())).clone());
    }
}

fn mover(r: &::zrrt::refs::Ref<Cuentas>, t: &::zrrt::refs::LockToken) {
    abonar(r, Some(t));
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let r: ::zrrt::refs::Ref<Cuentas> = ::zrrt::refs::Ref::__zr_new(Cuentas { a: 30, b: 0 });
    let alias: ::zrrt::refs::Ref<Cuentas> = <::zrrt::refs::Ref<Cuentas> as ::std::clone::Clone>::clone(&(r));
    let err: Option<ZrError> = ('__zr_acquire_7: {
        let __zr_port_9 = &(r);
        let __zr_port_9 = __zr_port_9.__zr_write();
        let __zr_group_10 = ::zrrt::refs::Group::new(::std::vec![__zr_port_9.__zr_target()]);
        let __zr_permit_11 = match __zr_group_10.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_7 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let token = __zr_permit_11.__zr_token();
        let __zr_permit_11_body = __zr_permit_11.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_12: {
                let mut __zr_loan_13 = __zr_port_9.__zr_get_mut(&__zr_permit_11);
                let __zr_locked_14 = &mut *__zr_loan_13;
                (*__zr_locked_14).a -= 10;
                ::std::mem::drop(__zr_loan_13);
                mover(&r, token);
                let mut __zr_loan_15 = __zr_port_9.__zr_get_mut(&__zr_permit_11);
                let __zr_locked_16 = &mut *__zr_loan_15;
                println!("{} {}", (*__zr_locked_16).a, (*__zr_locked_16).b);
                let sin: Option<ZrError> = ('__zr_acquire_17: {
                    let __zr_port_19 = &(alias);
                    let __zr_port_19 = __zr_port_19.__zr_read();
                    let __zr_permit_20 = match __zr_port_19.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_17 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                    let __zr_locked_18 = &*__zr_permit_20.__zr_get();
                    ::std::result::Result::<_, ZrError>::Ok({
                        '__zr_blk_21: {
                            println!("no entra");
                        }
                    })
                }).err();
                if (sin).is_some() {
                    println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((sin).as_ref().unwrap())));
                }
                ::std::mem::drop(__zr_loan_15);
                let _: Option<ZrError> = ('__zr_acquire_22: {
                    let __zr_port_24 = &(alias);
                    let __zr_port_24 = __zr_port_24.__zr_write();
                    let __zr_group_25 = ::zrrt::refs::Group::new(::std::vec![__zr_port_24.__zr_target()]).__zr_options(::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: Some(token) });
                    let __zr_permit_26 = match __zr_group_25.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_22 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                    let __zr_locked_23 = &mut *__zr_port_24.__zr_get_mut(&__zr_permit_26);
                    let __zr_permit_26_body = __zr_permit_26.__zr_body();
                    ::std::result::Result::<_, ZrError>::Ok({
                        '__zr_blk_27: {
                            (*__zr_locked_23).b += 1;
                        }
                    })
                }).err();
                let mut __zr_loan_28 = __zr_port_9.__zr_get_mut(&__zr_permit_11);
                let __zr_locked_29 = &mut *__zr_loan_28;
                println!("{}", (*__zr_locked_29).b);
            }
        })
    }).err();
    if (err).is_some() {
        crate::zr_rt::raise((*((err).as_ref().unwrap())).clone());
    }
    abonar(&r, None);
    let _: Option<ZrError> = ('__zr_acquire_30: {
        let __zr_port_32 = &(r);
        let __zr_port_32 = __zr_port_32.__zr_read();
        let __zr_group_33 = ::zrrt::refs::Group::new(::std::vec![__zr_port_32.__zr_target()]);
        let __zr_permit_34 = match __zr_group_33.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_30 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let token = __zr_permit_34.__zr_token();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_35: {
                let intento: Option<ZrError> = ('__zr_acquire_36: {
                    let __zr_port_38 = &(alias);
                    let __zr_port_38 = __zr_port_38.__zr_write();
                    let __zr_group_39 = ::zrrt::refs::Group::new(::std::vec![__zr_port_38.__zr_target()]).__zr_options(::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: Some(token) });
                    let __zr_permit_40 = match __zr_group_39.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_36 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                    let __zr_locked_37 = &mut *__zr_port_38.__zr_get_mut(&__zr_permit_40);
                    let __zr_permit_40_body = __zr_permit_40.__zr_body();
                    ::std::result::Result::<_, ZrError>::Ok({
                        '__zr_blk_41: {
                            println!("no sube");
                        }
                    })
                }).err();
                println!("{}", (intento).is_some());
                let __zr_loan_42 = __zr_port_32.__zr_get(&__zr_permit_34);
                let __zr_locked_43 = &*__zr_loan_42;
                println!("{}", (*__zr_locked_43).b);
            }
        })
    }).err();
}
