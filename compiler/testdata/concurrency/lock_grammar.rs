#![forbid(unsafe_code)]
// Generado por zer desde lock_grammar.zr. No editar.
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
#[allow(non_upper_case_globals)]
static __zr_global_0: ::zrrt::global::Global<i32, ::zrrt::refs::Ref<()>> = ::zrrt::global::Global::__zr_new(|| 0);
#[allow(non_upper_case_globals)]
static __zr_global_1: ::zrrt::global::Global<i32, ::zrrt::refs::Ref<()>> = ::zrrt::global::Global::__zr_new(|| 0);

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    '__zr_acquire_2: {
        let __zr_key_3 = crate::__zr_global_0.__zr_key(|| ::zrrt::refs::Ref::__zr_new(())).__zr_write();
        let __zr_permit_4 = match __zr_key_3.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_2 };
        let __zr_permit_4_body = __zr_permit_4.__zr_body();
        {
            {
                let __zr_tmp_5 = 1;
                (*crate::__zr_global_0.__zr_write()) += __zr_tmp_5;
            }
        }
    };
    '__zr_acquire_6: {
        let __zr_key_7 = crate::__zr_global_0.__zr_key(|| ::zrrt::refs::Ref::__zr_new(())).__zr_write();
        let __zr_key_8 = crate::__zr_global_1.__zr_key(|| ::zrrt::refs::Ref::__zr_new(())).__zr_write();
        let __zr_group_9 = ::zrrt::refs::Group::new(::std::vec![__zr_key_7.__zr_target(), __zr_key_8.__zr_target()]);
        let __zr_permit_10 = match __zr_group_9.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_6 };
        let __zr_permit_10_body = __zr_permit_10.__zr_body();
        {
            {
                let __zr_tmp_11 = 2;
                (*crate::__zr_global_0.__zr_write()) += __zr_tmp_11;
            }
            {
                let __zr_tmp_12 = 4;
                (*crate::__zr_global_1.__zr_write()) += __zr_tmp_12;
            }
        }
    };
    '__zr_acquire_13: {
        let __zr_key_14 = crate::__zr_global_0.__zr_key(|| ::zrrt::refs::Ref::__zr_new(())).__zr_write();
        let __zr_key_15 = crate::__zr_global_1.__zr_key(|| ::zrrt::refs::Ref::__zr_new(())).__zr_write();
        let __zr_group_16 = ::zrrt::refs::Group::new(::std::vec![__zr_key_14.__zr_target(), __zr_key_15.__zr_target()]);
        let __zr_permit_17 = match __zr_group_16.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_13 };
        let __zr_permit_17_body = __zr_permit_17.__zr_body();
        {
            {
                let __zr_tmp_18 = 8;
                (*crate::__zr_global_0.__zr_write()) += __zr_tmp_18;
            }
            {
                let __zr_tmp_19 = 16;
                (*crate::__zr_global_1.__zr_write()) += __zr_tmp_19;
            }
        }
    };
    '__zr_acquire_20: {
        let __zr_key_21 = crate::__zr_global_0.__zr_key(|| ::zrrt::refs::Ref::__zr_new(())).__zr_write();
        let __zr_permit_22 = match __zr_key_21.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_20 };
        let __zr_permit_22_body = __zr_permit_22.__zr_body();
        {
            {
                let __zr_tmp_23 = 32;
                (*crate::__zr_global_0.__zr_write()) += __zr_tmp_23;
            }
        }
    };
    '__zr_acquire_24: {
        let __zr_key_25 = crate::__zr_global_1.__zr_key(|| ::zrrt::refs::Ref::__zr_new(())).__zr_write();
        let __zr_permit_26 = match __zr_key_25.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_24 };
        let __zr_permit_26_body = __zr_permit_26.__zr_body();
        {
            println!("{}", crate::__zr_global_1.__zr_copy());
        }
    };
    let (n, err) = (match '__zr_acquire_27: {
        let __zr_key_28 = crate::__zr_global_0.__zr_key(|| ::zrrt::refs::Ref::__zr_new(())).__zr_write();
        let __zr_key_29 = crate::__zr_global_1.__zr_key(|| ::zrrt::refs::Ref::__zr_new(())).__zr_write();
        let __zr_group_30 = ::zrrt::refs::Group::new(::std::vec![__zr_key_28.__zr_target(), __zr_key_29.__zr_target()]);
        let __zr_permit_31 = match __zr_group_30.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_27 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_permit_31_body = __zr_permit_31.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_32: {
                break '__zr_blk_32 crate::__zr_global_0.__zr_copy() + crate::__zr_global_1.__zr_copy();
            }
        })
    } { ::std::result::Result::Ok(__zr_value_33) => (Some(__zr_value_33), None), ::std::result::Result::Err(__zr_error_34) => (None, Some(__zr_error_34)) });
    if (err).is_some() {
        crate::zr_rt::raise((*((err).as_ref().unwrap())).clone());
    }
    println!("{}", (n).unwrap());
    let r: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(7);
    let s: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(2);
    '__zr_acquire_35: {
        let __zr_port_37 = &(r);
        let __zr_port_37 = __zr_port_37.__zr_write();
        let __zr_port_39 = &(s);
        let __zr_port_39 = __zr_port_39.__zr_read();
        let __zr_key_40 = crate::__zr_global_0.__zr_key(|| ::zrrt::refs::Ref::__zr_new(())).__zr_write();
        let __zr_group_41 = ::zrrt::refs::Group::new(::std::vec![__zr_port_37.__zr_target(), __zr_port_39.__zr_target(), __zr_key_40.__zr_target()]);
        let __zr_permit_42 = match __zr_group_41.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_35 };
        let __zr_locked_36 = &mut *__zr_port_37.__zr_get_mut(&__zr_permit_42);
        let __zr_locked_38 = &*__zr_port_39.__zr_get(&__zr_permit_42);
        let __zr_permit_42_body = __zr_permit_42.__zr_body();
        {
            (*__zr_locked_36) += (*__zr_locked_38);
        }
    };
    '__zr_acquire_43: {
        let __zr_port_45 = &(r);
        let __zr_port_45 = __zr_port_45.__zr_read();
        let __zr_port_47 = &(s);
        let __zr_port_47 = __zr_port_47.__zr_read();
        let __zr_group_48 = ::zrrt::refs::Group::new(::std::vec![__zr_port_45.__zr_target(), __zr_port_47.__zr_target()]);
        let __zr_permit_49 = match __zr_group_48.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_43 };
        let __zr_locked_44 = &*__zr_port_45.__zr_get(&__zr_permit_49);
        let __zr_locked_46 = &*__zr_port_47.__zr_get(&__zr_permit_49);
        {
            println!("{}", (*__zr_locked_44) + (*__zr_locked_46));
        }
    };
}
