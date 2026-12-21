#![forbid(unsafe_code)]
// Generado por zer desde lock_write.zr. No editar.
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

impl Cuentas {
    fn depositar(&mut self, n: i32) {
        self.b += n;
    }
}

fn cobrar(p: &::zrrt::refs::WriteLock<Cuentas>, n: i32) {
    let err: Option<ZrError> = ('__zr_acquire_0: {
        let __zr_port_2 = &(p);
        let __zr_permit_3 = match __zr_port_2.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_0 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_1 = &mut *__zr_permit_3.__zr_get_mut();
        let __zr_permit_3_body = __zr_permit_3.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_4: {
                (*__zr_locked_1).a -= n;
                (*__zr_locked_1).depositar(n);
            }
        })
    }).err();
    if (err).is_some() {
        crate::zr_rt::raise((*((err).as_ref().unwrap())).clone());
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let r: ::zrrt::refs::Ref<Cuentas> = ::zrrt::refs::Ref::__zr_new(Cuentas { a: 10, b: 1 });
    let v: ::zrrt::refs::VRef<Cuentas> = r.__zr_view();
    cobrar(&(*(r).__zr_write()), 3);
    '__zr_acquire_5: {
        let __zr_port_7 = &(r);
        let __zr_port_7 = __zr_port_7.__zr_write();
        let __zr_permit_8 = match __zr_port_7.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_5 };
        let __zr_locked_6 = &mut *__zr_permit_8.__zr_get_mut();
        let __zr_permit_8_body = __zr_permit_8.__zr_body();
        {
            (*__zr_locked_6).b += 1;
        }
    };
    '__zr_acquire_9: {
        let __zr_port_11 = &(v);
        let __zr_port_11 = __zr_port_11.__zr_read();
        let __zr_permit_12 = match __zr_port_11.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_9 };
        let __zr_locked_10 = &*__zr_permit_12.__zr_get();
        {
            println!("{} {}", (*__zr_locked_10).a, (*__zr_locked_10).b);
        }
    };
    let n: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(1);
    '__zr_acquire_13: {
        let __zr_port_15 = &(n);
        let __zr_port_15 = __zr_port_15.__zr_write();
        let __zr_permit_16 = match __zr_port_15.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_13 };
        let __zr_locked_14 = &mut *__zr_permit_16.__zr_get_mut();
        let __zr_permit_16_body = __zr_permit_16.__zr_body();
        {
            (*__zr_locked_14) = 5;
            (*__zr_locked_14) += 1;
        }
    };
    '__zr_acquire_17: {
        let __zr_port_19 = &(n);
        let __zr_port_19 = __zr_port_19.__zr_read();
        let __zr_permit_20 = match __zr_port_19.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_17 };
        let __zr_locked_18 = &*__zr_permit_20.__zr_get();
        {
            println!("{}", (*__zr_locked_18));
        }
    };
}
