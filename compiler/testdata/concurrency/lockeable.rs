#![forbid(unsafe_code)]
// Generado por zer desde lockeable.zr. No editar.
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

pub(crate) trait Lockeable {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Lockeable> where Self: 'static;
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
impl<T: 'static> Lockeable for ::zrrt::refs::RefLock<T> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Lockeable> { ::std::boxed::Box::new(self.clone()) }
    fn __zr_tmp_1(&self) -> &dyn Lockeable { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Lockeable { self }
    fn __zr_contract_protocol(&self, opts: ::zrrt::refs::Options<'_>) -> ::std::result::Result<::zrrt::refs::ActiveLock<'_>, ZrError> {
        ::zrrt::refs::LockKey::__zr_keys(::std::vec![self.__zr_target()]).__zr_manual(opts, |_| true).map_err(|msg| ZrError::from(String::from(msg)))
    }
}
impl<'a> Lockeable for ::zrrt::refs::LockKey<'a> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Lockeable> where Self: 'static { ::std::boxed::Box::new(::zrrt::refs::LockKey::__zr_keys(self.__zr_targets())) }
    fn __zr_tmp_1(&self) -> &dyn Lockeable { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Lockeable { self }
    fn __zr_contract_protocol(&self, opts: ::zrrt::refs::Options<'_>) -> ::std::result::Result<::zrrt::refs::ActiveLock<'_>, ZrError> {
        self.__zr_manual(opts, |_| true).map_err(|msg| ZrError::from(String::from(msg)))
    }
}

#[derive(Clone, Copy)]
struct Cuentas {
    a: i32,
    b: i32,
}

#[derive(Clone)]
struct Caja {
    dato: ::zrrt::refs::Ref<i32>,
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

impl Caja {
    pub fn __zr_lock2(&self, opciones: ::zrrt::refs::Options<'_>) -> ::std::result::Result<::zrrt::refs::ActiveLock<'_>, ZrError> {
        let mut __zr_targets_4 = ::std::vec![];
        let __zr_saved_port_18 = &(self.dato);
        let __zr_saved_port_18 = __zr_saved_port_18.__zr_write();
        __zr_targets_4.push(__zr_saved_port_18.__zr_target());
        return (::zrrt::refs::LockKey::__zr_keys(__zr_targets_4)).__zr_manual(opciones, |_| true).map_err(|msg| ZrError::from(String::from(msg)));
    }
}

impl Lockeable for Cuentas {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Lockeable> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> &dyn Lockeable { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Lockeable { self }
    fn __zr_contract_protocol(&self, opciones: ::zrrt::refs::Options<'_>) -> ::std::result::Result<::zrrt::refs::ActiveLock<'_>, ZrError> { Cuentas::__zr_lock(self, opciones) }
}

fn probar<__zr_tmp_5: Lockeable + ?Sized>(x: &__zr_tmp_5) {
    let err: Option<ZrError> = ('__zr_acquire_6: {
        let __zr_custom_7 = &(x);
        let __zr_batch_9 = match ::zrrt::refs::dynamic::<ZrError>(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: None }, None), |__zr_options_8| {
            let mut __zr_batch_9 = ::zrrt::refs::Batch::new(__zr_options_8);
            __zr_batch_9.adopt(__zr_custom_7.__zr_contract_protocol(__zr_options_8)?).map_err(::std::string::String::from)?;
            ::std::result::Result::Ok(__zr_batch_9)
        }, |_| true) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => break '__zr_acquire_6 ::std::result::Result::Err(err) };
        let __zr_permit_10 = __zr_batch_9.__zr_permit();
        let __zr_permit_10_body = __zr_permit_10.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_11: {
                println!("interfaz");
            }
        })
    }).err();
    if (err).is_some() {
        crate::zr_rt::raise((*((err).as_ref().unwrap())).clone());
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut x: Cuentas = Cuentas { a: 4, b: 5 };
    let __zr_local = ::zrrt::lock::__zr_local(&x);
    x.b += 1;
    probar(&x);
    let r: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(1);
    probar(&(*(r).__zr_read()));
    let mut __zr_targets_12 = ::std::vec![];
    let __zr_saved_port_7 = &(r);
    let __zr_saved_port_7 = __zr_saved_port_7.__zr_write();
    __zr_targets_12.push(__zr_saved_port_7.__zr_target());
    let k = ::zrrt::refs::LockKey::__zr_keys(__zr_targets_12);
    probar(&k);
    let caja: Caja = Caja { dato: <::zrrt::refs::Ref<i32> as ::std::clone::Clone>::clone(&(r)) };
    let __zr_local2 = ::zrrt::lock::__zr_local(&caja);
    let _: Option<ZrError> = ('__zr_acquire_13: {
        let __zr_custom_14 = &(caja);
        let __zr_batch_16 = match ::zrrt::refs::dynamic::<ZrError>(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: None }, None), |__zr_options_15| {
            let mut __zr_batch_16 = ::zrrt::refs::Batch::new(__zr_options_15);
            __zr_batch_16.adopt(__zr_custom_14.__zr_lock2(__zr_options_15)?).map_err(::std::string::String::from)?;
            ::std::result::Result::Ok(__zr_batch_16)
        }, |_| true) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => break '__zr_acquire_13 ::std::result::Result::Err(err) };
        let __zr_permit_17 = __zr_batch_16.__zr_permit();
        let __zr_permit_17_body = __zr_permit_17.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_18: {
                let intento: Option<ZrError> = ('__zr_acquire_19: {
                    let __zr_port_21 = &(r);
                    let __zr_port_21 = __zr_port_21.__zr_read();
                    let __zr_group_22 = ::zrrt::refs::Group::new(::std::vec![__zr_port_21.__zr_target()]).__zr_options(::zrrt::refs::LockOptions { immediate: true, poisoned_error: false, token: None });
                    let __zr_permit_23 = match __zr_group_22.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_19 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                    let __zr_locked_20 = &*__zr_port_21.__zr_get(&__zr_permit_23);
                    ::std::result::Result::<_, ZrError>::Ok({
                        '__zr_blk_24: {
                            println!("no entra");
                        }
                    })
                }).err();
                println!("{}", (intento).is_some());
            }
        })
    }).err();
    let _: Option<ZrError> = ('__zr_acquire_25: {
        let __zr_custom_26 = &(x);
        let __zr_batch_28 = match ::zrrt::refs::dynamic::<ZrError>(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: None }, None), |__zr_options_27| {
            let mut __zr_batch_28 = ::zrrt::refs::Batch::new(__zr_options_27);
            __zr_batch_28.adopt(__zr_custom_26.__zr_lock(__zr_options_27)?).map_err(::std::string::String::from)?;
            ::std::result::Result::Ok(__zr_batch_28)
        }, |_| true) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(err) => break '__zr_acquire_25 ::std::result::Result::Err(err) };
        let __zr_permit_29 = __zr_batch_28.__zr_permit();
        let __zr_permit_29_body = __zr_permit_29.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_30: {
                x.a += x.b;
            }
        })
    }).err();
    println!("{}", x.a);
}
