#![forbid(unsafe_code)]
// Generado por zer desde lock_custom_poison.zr. No editar.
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
    pub fn __zr_lock(&self, opts: ::zrrt::refs::Options<'_>) -> ::std::result::Result<::zrrt::refs::ActiveLock<'static>, ZrError> {
        let mut __zr_targets_3 = ::std::vec![];
        __zr_targets_3.push(::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_addr((&raw const self.a).cast_mut())).addr()));
        __zr_targets_3.push(::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_addr((&raw const self.b).cast_mut())).addr()));
        return (::zrrt::refs::LockKey::__zr_keys(__zr_targets_3)).__zr_manual(opts, |_| true).map_err(|msg| ZrError::from(String::from(msg)));
    }
}

impl Lockeable for Cuentas {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Lockeable> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> &dyn Lockeable { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Lockeable { self }
    fn __zr_contract_protocol(&self, opts: ::zrrt::refs::Options<'_>) -> ::std::result::Result<::zrrt::refs::ActiveLock<'_>, ZrError> { Cuentas::__zr_lock(self, opts) }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut x: Cuentas = Cuentas { a: 4, b: 5 };
    let __zr_local = ::zrrt::lock::__zr_local(&x);
    let _: Option<ZrError> = ({
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_acquire_5: {
                let __zr_custom_6 = &(x);
                let __zr_batch_8 = match ::zrrt::refs::dynamic::<ZrError>(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: None }, None), |__zr_options_7| {
                    let mut __zr_batch_8 = ::zrrt::refs::Batch::new(__zr_options_7);
                    __zr_batch_8.adopt(__zr_custom_6.__zr_lock(__zr_options_7)?).map_err(::std::string::String::from)?;
                    ::std::result::Result::Ok(__zr_batch_8)
                }, |_| true) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => break '__zr_acquire_5 ::std::result::Result::Err(err) };
                let __zr_permit_9 = __zr_batch_8.__zr_permit();
                let __zr_permit_9_body = __zr_permit_9.__zr_body();
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_10: {
                        x.a -= 1;
                        crate::zr_rt::fail(&("corte").to_string());
                    }
                })
            }
        })) {
            Ok(__zr_tmp_11) => __zr_tmp_11,
            Err(__zr_tmp_12) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_12);
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_10: {
                    }
                })
            },
        }
    }).err();
    println!("{}", {
        let mut __zr_targets_13 = ::std::vec![];
        __zr_targets_13.push(::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_addr((&raw const x.a).cast_mut())).addr()));
        ::zrrt::refs::LockKey::__zr_keys(__zr_targets_13).__zr_any_poisoned()
    });
    println!("{}", {
        let mut __zr_targets_14 = ::std::vec![];
        __zr_targets_14.push(::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_addr((&raw const x.b).cast_mut())).addr()));
        ::zrrt::refs::LockKey::__zr_keys(__zr_targets_14).__zr_any_poisoned()
    });
    let fallo: Option<ZrError> = ('__zr_acquire_15: {
        let __zr_custom_16 = &(x);
        let __zr_batch_18 = match ::zrrt::refs::dynamic::<ZrError>(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: false, poisoned_error: true, token: None }, None), |__zr_options_17| {
            let mut __zr_batch_18 = ::zrrt::refs::Batch::new(__zr_options_17);
            __zr_batch_18.adopt(__zr_custom_16.__zr_lock(__zr_options_17)?).map_err(::std::string::String::from)?;
            ::std::result::Result::Ok(__zr_batch_18)
        }, |_| true) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => break '__zr_acquire_15 ::std::result::Result::Err(err) };
        let __zr_permit_19 = __zr_batch_18.__zr_permit();
        let __zr_permit_19_body = __zr_permit_19.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_20: {
                println!("no entra");
            }
        })
    }).err();
    println!("{}", (fallo).is_some());
    let _: Option<ZrError> = ('__zr_acquire_21: {
        let __zr_custom_22 = &(x);
        let __zr_batch_24 = match ::zrrt::refs::dynamic::<ZrError>(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: None }, None), |__zr_options_23| {
            let mut __zr_batch_24 = ::zrrt::refs::Batch::new(__zr_options_23);
            __zr_batch_24.adopt(__zr_custom_22.__zr_lock(__zr_options_23)?).map_err(::std::string::String::from)?;
            ::std::result::Result::Ok(__zr_batch_24)
        }, |_| true) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => break '__zr_acquire_21 ::std::result::Result::Err(err) };
        let __zr_permit_25 = __zr_batch_24.__zr_permit();
        let key = __zr_permit_25.__zr_key();
        let __zr_permit_25_body = __zr_permit_25.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_26: {
                x.b += 1;
                (key).__zr_clear_poison();
            }
        })
    }).err();
    println!("{}", {
        let mut __zr_targets_27 = ::std::vec![];
        __zr_targets_27.push(::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_addr((&raw const x.a).cast_mut())).addr()));
        __zr_targets_27.push(::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_addr((&raw const x.b).cast_mut())).addr()));
        ::zrrt::refs::LockKey::__zr_keys(__zr_targets_27).__zr_any_poisoned()
    });
}
