#![forbid(unsafe_code)]
// Generado por zer desde c17_veneno_tipo_propio.zr. No editar.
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

pub(crate) trait Lockeable: 'static {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Lockeable>;
    fn __zr_tmp_1(&self) -> &dyn Lockeable;
    fn __zr_tmp_2(&mut self) -> &mut dyn Lockeable;
    fn __zr_contract_protocol(&self, opciones: ::zrrt::refs::Options<'_>) -> ::std::result::Result<::zrrt::refs::ActiveLock<'_>, ZrError>;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Lockeable> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}
impl Lockeable for ::std::boxed::Box<dyn Lockeable> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Lockeable> { Lockeable::__zr_tmp_0(&**self) }
    fn __zr_tmp_1(&self) -> &dyn Lockeable { &**self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Lockeable { &mut **self }
    fn __zr_contract_protocol(&self, opciones: ::zrrt::refs::Options<'_>) -> ::std::result::Result<::zrrt::refs::ActiveLock<'_>, ZrError> { Lockeable::__zr_contract_protocol(&**self, opciones) }
}

#[derive(Clone, Copy)]
struct Cuentas {
    a: i32,
    b: i32,
}

impl Cuentas {
    pub fn __zr_lock(&self, opciones: ::zrrt::refs::Options<'_>) -> ::std::result::Result<::zrrt::refs::ActiveLock<'static>, ZrError> {
        let mut __zr_targets_3 = ::std::vec![];
        __zr_targets_3.push(::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_addr((&raw const self.a).cast_mut())).addr()));
        __zr_targets_3.push(::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_addr((&raw const self.b).cast_mut())).addr()));
        let llaves = ::zrrt::refs::LockKey::__zr_keys(__zr_targets_3);
        return (llaves).__zr_manual(opciones, |_| true).map_err(|msg| ZrError::from(String::from(msg)));
    }
}

impl Lockeable for Cuentas {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Lockeable> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> &dyn Lockeable { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Lockeable { self }
    fn __zr_contract_protocol(&self, opciones: ::zrrt::refs::Options<'_>) -> ::std::result::Result<::zrrt::refs::ActiveLock<'_>, ZrError> { Cuentas::__zr_lock(self, opciones) }
}

fn revisar(ana: &Cuentas) {
    let (_, err) = (match '__zr_acquire_4: {
        let __zr_custom_5 = &(ana);
        let __zr_batch_8 = match ::zrrt::refs::dynamic::<ZrError>(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: false, poisoned_error: true, token: None }, None), 1, |_, __zr_options_7| __zr_custom_5.__zr_lock(__zr_options_7), |_| true) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => break '__zr_acquire_4 ::std::result::Result::Err(err) };
        let __zr_permit_9 = __zr_batch_8.__zr_permit();
        let __zr_permit_9_body = __zr_permit_9.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_10: {
                break '__zr_blk_10 ana.a + ana.b;
            }
        })
    } { ::std::result::Result::Ok(__zr_value_11) => (Some(__zr_value_11), None), ::std::result::Result::Err(__zr_error_12) => (None, Some(__zr_error_12)) });
    if !(err).is_some() {
        return;
    }
    let _: Option<ZrError> = ('__zr_acquire_13: {
        let __zr_custom_14 = &(ana);
        let __zr_batch_17 = match ::zrrt::refs::dynamic::<ZrError>(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: None }, None), 1, |_, __zr_options_16| __zr_custom_14.__zr_lock(__zr_options_16), |_| true) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => break '__zr_acquire_13 ::std::result::Result::Err(err) };
        let __zr_permit_18 = __zr_batch_17.__zr_permit();
        let key = __zr_permit_18.__zr_key();
        let __zr_permit_18_body = __zr_permit_18.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_19: {
                if (key).__zr_any_poisoned() {
                    (key).__zr_clear_poison();
                }
            }
        })
    }).err();
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let ana: Cuentas = Cuentas { a: 1, b: 2 };
    let __zr_local = ::zrrt::lock::__zr_local(&ana);
    let luis: Cuentas = Cuentas { a: 3, b: 4 };
    let __zr_local2 = ::zrrt::lock::__zr_local(&luis);
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_21: {
                let _: Option<ZrError> = ('__zr_acquire_22: {
                    let __zr_custom_23 = &(ana);
                    let __zr_batch_26 = match ::zrrt::refs::dynamic::<ZrError>(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: None }, None), 1, |_, __zr_options_25| __zr_custom_23.__zr_lock(__zr_options_25), |_| true) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => break '__zr_acquire_22 ::std::result::Result::Err(err) };
                    let __zr_permit_27 = __zr_batch_26.__zr_permit();
                    let __zr_permit_27_body = __zr_permit_27.__zr_body();
                    ::std::result::Result::<_, ZrError>::Ok({
                        '__zr_blk_28: {
                            crate::zr_rt::fail(&("a medias").to_string());
                        }
                    })
                }).err();
            }
        })) {
            Ok(__zr_tmp_29) => {
                __zr_tmp_29
            },
            Err(__zr_tmp_30) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_30);
                '__zr_blk_21: {
                    println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
    let (_, marcada) = (match '__zr_acquire_31: {
        let __zr_custom_32 = &(ana);
        let __zr_batch_35 = match ::zrrt::refs::dynamic::<ZrError>(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: false, poisoned_error: true, token: None }, None), 1, |_, __zr_options_34| __zr_custom_32.__zr_lock(__zr_options_34), |_| true) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => break '__zr_acquire_31 ::std::result::Result::Err(err) };
        let __zr_permit_36 = __zr_batch_35.__zr_permit();
        let __zr_permit_36_body = __zr_permit_36.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_37: {
                println!("no entra");
            }
        })
    } { ::std::result::Result::Ok(__zr_value_38) => ((), None), ::std::result::Result::Err(__zr_error_39) => ((), Some(__zr_error_39)) });
    println!("{}", (marcada).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (_, limpia) = (match '__zr_acquire_40: {
        let __zr_custom_41 = &(luis);
        let __zr_batch_44 = match ::zrrt::refs::dynamic::<ZrError>(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: false, poisoned_error: true, token: None }, None), 1, |_, __zr_options_43| __zr_custom_41.__zr_lock(__zr_options_43), |_| true) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => break '__zr_acquire_40 ::std::result::Result::Err(err) };
        let __zr_permit_45 = __zr_batch_44.__zr_permit();
        let __zr_permit_45_body = __zr_permit_45.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_46: {
                println!("luis entra");
            }
        })
    } { ::std::result::Result::Ok(__zr_value_47) => ((), None), ::std::result::Result::Err(__zr_error_48) => ((), Some(__zr_error_48)) });
    println!("{}", (limpia).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    revisar(&ana);
    let (_, después) = (match '__zr_acquire_49: {
        let __zr_custom_50 = &(ana);
        let __zr_batch_53 = match ::zrrt::refs::dynamic::<ZrError>(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: false, poisoned_error: true, token: None }, None), 1, |_, __zr_options_52| __zr_custom_50.__zr_lock(__zr_options_52), |_| true) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => break '__zr_acquire_49 ::std::result::Result::Err(err) };
        let __zr_permit_54 = __zr_batch_53.__zr_permit();
        let __zr_permit_54_body = __zr_permit_54.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_55: {
                println!("ana entra");
            }
        })
    } { ::std::result::Result::Ok(__zr_value_56) => ((), None), ::std::result::Result::Err(__zr_error_57) => ((), Some(__zr_error_57)) });
    println!("{}", (después).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}
