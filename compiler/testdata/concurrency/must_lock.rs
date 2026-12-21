#![forbid(unsafe_code)]
// Generado por zer desde must_lock.zr. No editar.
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

pub(crate) trait __ZrMustLock: 'static {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn __ZrMustLock>;
    fn __zr_tmp_1(&self) -> &dyn __ZrMustLock;
    fn __zr_tmp_2(&mut self) -> &mut dyn __ZrMustLock;
    fn __zr_contract_protocol(&self, opciones: ::zrrt::refs::Options<'_>) -> ::std::result::Result<::zrrt::refs::ActiveLock<'_>, ZrError>;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn __ZrMustLock> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}
impl __ZrMustLock for ::std::boxed::Box<dyn __ZrMustLock> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn __ZrMustLock> { __ZrMustLock::__zr_tmp_0(&**self) }
    fn __zr_tmp_1(&self) -> &dyn __ZrMustLock { &**self }
    fn __zr_tmp_2(&mut self) -> &mut dyn __ZrMustLock { &mut **self }
    fn __zr_contract_protocol(&self, opciones: ::zrrt::refs::Options<'_>) -> ::std::result::Result<::zrrt::refs::ActiveLock<'_>, ZrError> { __ZrMustLock::__zr_contract_protocol(&**self, opciones) }
}
impl<T: 'static> __ZrMustLock for ::zrrt::refs::WriteLock<T> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn __ZrMustLock> { ::std::boxed::Box::new(self.clone()) }
    fn __zr_tmp_1(&self) -> &dyn __ZrMustLock { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn __ZrMustLock { self }
    fn __zr_contract_protocol(&self, opts: ::zrrt::refs::Options<'_>) -> ::std::result::Result<::zrrt::refs::ActiveLock<'_>, ZrError> {
        ::zrrt::refs::LockKey::__zr_keys(::std::vec![self.__zr_target()]).__zr_manual(opts, |_| true).map_err(|msg| ZrError::from(String::from(msg)))
    }
}

#[derive(Clone, Copy)]
struct Par {
    a: i32,
    b: i32,
}

impl Par {
    pub fn __zr_lock(&self, opts: ::zrrt::refs::Options<'_>) -> ::std::result::Result<::zrrt::refs::ActiveLock<'static>, ZrError> {
        let mut __zr_targets_3 = ::std::vec![];
        __zr_targets_3.push(::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_addr((&raw const self.a).cast_mut())).addr()));
        __zr_targets_3.push(::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_addr((&raw const self.b).cast_mut())).addr()));
        return (::zrrt::refs::LockKey::__zr_keys(__zr_targets_3)).__zr_manual(opts, |_| true).map_err(|msg| ZrError::from(String::from(msg)));
    }
}

impl __ZrMustLock for Par {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn __ZrMustLock> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> &dyn __ZrMustLock { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn __ZrMustLock { self }
    fn __zr_contract_protocol(&self, opts: ::zrrt::refs::Options<'_>) -> ::std::result::Result<::zrrt::refs::ActiveLock<'_>, ZrError> { Par::__zr_lock(self, opts) }
}

fn tomar<__zr_tmp_4: __ZrMustLock + ?Sized>(portilla: &__zr_tmp_4) {
    let err: Option<ZrError> = ('__zr_acquire_5: {
        let __zr_custom_6 = &(portilla);
        let __zr_batch_8 = match ::zrrt::refs::dynamic::<ZrError>(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: None }, None), |__zr_options_7| {
            let mut __zr_batch_8 = ::zrrt::refs::Batch::new(__zr_options_7);
            __zr_batch_8.adopt(__zr_custom_6.__zr_contract_protocol(__zr_options_7)?).map_err(::std::string::String::from)?;
            ::std::result::Result::Ok(__zr_batch_8)
        }, |_| true) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => break '__zr_acquire_5 ::std::result::Result::Err(err) };
        let __zr_permit_9 = __zr_batch_8.__zr_permit();
        let __zr_permit_9_body = __zr_permit_9.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_10: {
                println!("portilla");
            }
        })
    }).err();
    if (err).is_some() {
        crate::zr_rt::raise((*((err).as_ref().unwrap())).clone());
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let r: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(0);
    tomar(&(*(r).__zr_write()));
    let mut p: Par = Par { a: 2, b: 3 };
    let __zr_local = ::zrrt::lock::__zr_local(&p);
    let _: Option<ZrError> = ('__zr_acquire_11: {
        let __zr_custom_12 = &(p);
        let __zr_batch_14 = match ::zrrt::refs::dynamic::<ZrError>(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: None }, None), |__zr_options_13| {
            let mut __zr_batch_14 = ::zrrt::refs::Batch::new(__zr_options_13);
            __zr_batch_14.adopt(__zr_custom_12.__zr_lock(__zr_options_13)?).map_err(::std::string::String::from)?;
            ::std::result::Result::Ok(__zr_batch_14)
        }, |_| true) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => break '__zr_acquire_11 ::std::result::Result::Err(err) };
        let __zr_permit_15 = __zr_batch_14.__zr_permit();
        let __zr_permit_15_body = __zr_permit_15.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_16: {
                p.a += p.b;
                println!("{}", p.a);
            }
        })
    }).err();
}
