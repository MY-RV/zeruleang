#![forbid(unsafe_code)]
// Generado por zer desde cancel_block.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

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
struct Caja {
    n: i32,
}

impl Caja {
    pub fn __zr_lock(&self, opts: ::zrrt::refs::Options<'_>) -> ::std::result::Result<::zrrt::refs::ActiveLock<'static>, ZrError> {
        let mut __zr_targets_0 = ::std::vec![];
        __zr_targets_0.push(::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_addr((&raw const self.n).cast_mut())).addr()));
        return (::zrrt::refs::LockKey::__zr_keys(__zr_targets_0)).__zr_manual(opts, |_| true).map_err(|msg| ZrError::from(String::from(msg)));
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let c: ::zrrt::cancel::CancelToken = ::zrrt::cancel::CancelToken::new();
    (c).cancel();
    let r: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(0);
    let fallo: Option<ZrError> = ('__zr_acquire_1: {
        let __zr_port_3 = &(r);
        let __zr_port_3 = __zr_port_3.__zr_write();
        let __zr_group_4 = ::zrrt::refs::Group::new(::std::vec![__zr_port_3.__zr_target()]).__zr_options(::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: None });
        let __zr_permit_5 = match __zr_group_4.__zr_lock_until_cancel(&(None, ::zrrt::cancel::CancelToken::clone(&(c))), |__zr_view_6| {
            let __zr_locked_2 = &*__zr_view_6.__zr_get(__zr_port_3.__zr_read());
            (*__zr_locked_2) > 0
        }) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_1 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_2 = &mut *__zr_port_3.__zr_get_mut(&__zr_permit_5);
        let __zr_permit_5_body = __zr_permit_5.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_7: {
                (*__zr_locked_2) += 1;
            }
        })
    }).err();
    println!("{}", (fallo).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let ok: Option<ZrError> = ('__zr_acquire_8: {
        let __zr_port_10 = &(r);
        let __zr_port_10 = __zr_port_10.__zr_write();
        let __zr_group_11 = ::zrrt::refs::Group::new(::std::vec![__zr_port_10.__zr_target()]).__zr_options(::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: None });
        let __zr_permit_12 = match __zr_group_11.__zr_lock_until_cancel(&(None, ::zrrt::cancel::CancelToken::clone(&(c))), |__zr_view_13| {
            let __zr_locked_9 = &*__zr_view_13.__zr_get(__zr_port_10.__zr_read());
            (*__zr_locked_9) == 0
        }) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_8 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_9 = &mut *__zr_port_10.__zr_get_mut(&__zr_permit_12);
        let __zr_permit_12_body = __zr_permit_12.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_14: {
                (*__zr_locked_9) += 1;
            }
        })
    }).err();
    println!("{}", !(ok).is_some());
    let caja: Caja = Caja { n: 0 };
    let __zr_local = ::zrrt::lock::__zr_local(&caja);
    let espera: Option<ZrError> = ('__zr_acquire_15: {
        let __zr_custom_16 = &(caja);
        let __zr_batch_19 = match ::zrrt::refs::dynamic::<ZrError>(::zrrt::refs::Options::new_cancel(::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: None }, &(None, ::zrrt::cancel::CancelToken::clone(&(c)))), 1, |_, __zr_options_18| __zr_custom_16.__zr_lock(__zr_options_18), |__zr_view_20| {
            caja.n > 0
        }) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => break '__zr_acquire_15 ::std::result::Result::Err(err) };
        let __zr_permit_21 = __zr_batch_19.__zr_permit();
        let __zr_permit_21_body = __zr_permit_21.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_22: {
            }
        })
    }).err();
    println!("{}", (espera).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let _: Option<ZrError> = ('__zr_acquire_23: {
        let __zr_custom_24 = &(caja);
        let __zr_batch_27 = match ::zrrt::refs::dynamic::<ZrError>(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: true, poisoned_error: false, token: None }, None), 1, |_, __zr_options_26| __zr_custom_24.__zr_lock(__zr_options_26), |_| true) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => break '__zr_acquire_23 ::std::result::Result::Err(err) };
        let __zr_permit_28 = __zr_batch_27.__zr_permit();
        let __zr_permit_28_body = __zr_permit_28.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_29: {
                println!("libre");
            }
        })
    }).err();
}
