#![forbid(unsafe_code)]
// Generado por zer desde lock_rollback.zr. No editar.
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

fn probar(a: &::zrrt::refs::Ref<i32>, b: &::zrrt::refs::Ref<i32>, c: &::zrrt::refs::Ref<i32>) {
    let otra: ::zrrt::refs::Ref<i32> = <::zrrt::refs::Ref<i32> as ::std::clone::Clone>::clone(&(c));
    '__zr_acquire_0: {
        let __zr_port_2 = &(c);
        let __zr_port_2 = __zr_port_2.__zr_write();
        let __zr_permit_3 = match __zr_port_2.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_0 };
        let __zr_locked_1 = &mut *__zr_permit_3.__zr_get_mut();
        let __zr_permit_3_body = __zr_permit_3.__zr_body();
        {
            let err: Option<ZrError> = ('__zr_acquire_4: {
                let __zr_port_8 = &(a);
                let __zr_port_8 = __zr_port_8.__zr_write();
                let __zr_port_10 = &(b);
                let __zr_port_10 = __zr_port_10.__zr_write();
                let __zr_port_13 = &(otra);
                let __zr_port_13 = __zr_port_13.__zr_read();
                let __zr_group_14 = ::zrrt::refs::Group::new(::std::vec![__zr_port_8.__zr_target(), __zr_port_10.__zr_target(), __zr_port_13.__zr_target()]);
                let __zr_permit_15 = match __zr_group_14.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_4 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                let __zr_locked_7 = &mut *__zr_port_8.__zr_get_mut(&__zr_permit_15);
                let __zr_locked_9 = &mut *__zr_port_10.__zr_get_mut(&__zr_permit_15);
                let __zr_locked_12 = &*__zr_port_13.__zr_get(&__zr_permit_15);
                let __zr_permit_15_body = __zr_permit_15.__zr_body();
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_16: {
                        println!("no entra");
                    }
                })
            }).err();
            if !(err).is_some() {
                crate::zr_rt::fail(&("se esperaba un error").to_string());
            }
            let libre: Option<ZrError> = ('__zr_acquire_17: {
                let __zr_port_19 = &(b);
                let __zr_port_19 = __zr_port_19.__zr_write();
                let __zr_port_24 = &(a);
                let __zr_port_24 = __zr_port_24.__zr_write();
                let __zr_group_25 = ::zrrt::refs::Group::new(::std::vec![__zr_port_19.__zr_target(), __zr_port_24.__zr_target()]);
                let __zr_permit_26 = match __zr_group_25.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_17 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                let __zr_locked_18 = &mut *__zr_port_19.__zr_get_mut(&__zr_permit_26);
                let __zr_locked_23 = &mut *__zr_port_24.__zr_get_mut(&__zr_permit_26);
                let __zr_permit_26_body = __zr_permit_26.__zr_body();
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_27: {
                        (*__zr_locked_23) += 1;
                        (*__zr_locked_18) += 2;
                    }
                })
            }).err();
            if (libre).is_some() {
                crate::zr_rt::raise((*((libre).as_ref().unwrap())).clone());
            }
            let padre: Option<ZrError> = ('__zr_acquire_28: {
                let __zr_port_30 = &(otra);
                let __zr_port_30 = __zr_port_30.__zr_read();
                let __zr_permit_31 = match __zr_port_30.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_28 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                let __zr_locked_29 = &*__zr_permit_31.__zr_get();
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_32: {
                        println!("soltó al padre");
                    }
                })
            }).err();
            if !(padre).is_some() {
                crate::zr_rt::fail(&("se perdió el permiso").to_string());
            }
            (*__zr_locked_1) += 4;
        }
    };
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let a: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(0);
    let b: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(0);
    let c: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(0);
    probar(&a, &b, &c);
    probar(&b, &c, &a);
    probar(&c, &a, &b);
    '__zr_acquire_33: {
        let __zr_port_35 = &(a);
        let __zr_port_35 = __zr_port_35.__zr_read();
        let __zr_port_37 = &(b);
        let __zr_port_37 = __zr_port_37.__zr_read();
        let __zr_port_39 = &(c);
        let __zr_port_39 = __zr_port_39.__zr_read();
        let __zr_group_40 = ::zrrt::refs::Group::new(::std::vec![__zr_port_35.__zr_target(), __zr_port_37.__zr_target(), __zr_port_39.__zr_target()]);
        let __zr_permit_41 = match __zr_group_40.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_33 };
        let __zr_locked_34 = &*__zr_port_35.__zr_get(&__zr_permit_41);
        let __zr_locked_36 = &*__zr_port_37.__zr_get(&__zr_permit_41);
        let __zr_locked_38 = &*__zr_port_39.__zr_get(&__zr_permit_41);
        {
            println!("{} {} {}", (*__zr_locked_34), (*__zr_locked_36), (*__zr_locked_38));
        }
    };
}
