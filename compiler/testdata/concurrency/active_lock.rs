#![forbid(unsafe_code)]
// Generado por zer desde active_lock.zr. No editar.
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

fn sumar(r: &::zrrt::refs::Ref<i32>, t: &::zrrt::refs::LockToken) {
    let _: Option<ZrError> = ('__zr_acquire_0: {
        let __zr_port_2 = &(r);
        let __zr_port_2 = __zr_port_2.__zr_write();
        let __zr_group_3 = ::zrrt::refs::Group::new(::std::vec![__zr_port_2.__zr_target()]).__zr_options(::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: Some(t) });
        let __zr_permit_4 = match __zr_group_3.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_0 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_1 = &mut *__zr_port_2.__zr_get_mut(&__zr_permit_4);
        let __zr_permit_4_body = __zr_permit_4.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_5: {
                (*__zr_locked_1) += 4;
            }
        })
    }).err();
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let r: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(1);
    let mut __zr_targets_6 = ::std::vec![];
    let __zr_saved_port_7 = &(r);
    let __zr_saved_port_7 = __zr_saved_port_7.__zr_write();
    __zr_targets_6.push(__zr_saved_port_7.__zr_target());
    let llaves = ::zrrt::refs::LockKey::__zr_keys(__zr_targets_6);
    let (mut a, err) = (match (llaves).__zr_manual(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: None }, None), |_| true).map_err(|msg| ZrError::from(String::from(msg))) { ::std::result::Result::Ok(__zr_value_7) => (Some(__zr_value_7), None), ::std::result::Result::Err(__zr_error_8) => (None, Some(__zr_error_8)) });
    if {
        let __zr_test_9 = (err).is_some();
        __zr_test_9
    } {
        crate::zr_rt::raise((*((err).as_ref().unwrap())).clone());
    }
    let __zr_permit_10 = (a).as_ref().unwrap().__zr_permit();
    let mut __zr_loan_11 = __zr_saved_port_7.__zr_get_mut(&__zr_permit_10);
    (*__zr_loan_11) += 2;
    ::std::mem::drop(__zr_loan_11);
    ::std::mem::drop(__zr_permit_10);
    let __zr_permit_12 = (a).as_ref().unwrap().__zr_permit();
    let mut __zr_loan_13 = __zr_saved_port_7.__zr_get_mut(&__zr_permit_12);
    println!("{}", (*__zr_loan_13));
    ::std::mem::drop(__zr_loan_13);
    ::std::mem::drop(__zr_permit_12);
    sumar(&r, ((a).as_ref().unwrap()).__zr_token());
    println!("{}", (((a).as_ref().unwrap()).__zr_key()).__zr_any_poisoned());
    let (mut otro, fallo) = (match (llaves).__zr_manual(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: true, poisoned_error: false, token: None }, None), |_| true).map_err(|msg| ZrError::from(String::from(msg))) { ::std::result::Result::Ok(__zr_value_14) => (Some(__zr_value_14), None), ::std::result::Result::Err(__zr_error_15) => (None, Some(__zr_error_15)) });
    if {
        let __zr_test_16 = !(fallo).is_some();
        __zr_test_16
    } {
        ((otro).as_mut().unwrap()).__zr_release();
    }
    println!("{}", (fallo).is_some());
    ((a).as_mut().unwrap()).__zr_release();
    ((a).as_mut().unwrap()).__zr_release();
    let (mut b, e) = (match (llaves).__zr_manual(::zrrt::refs::Options::new(::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: None }, None), |_| true).map_err(|msg| ZrError::from(String::from(msg))) { ::std::result::Result::Ok(__zr_value_17) => (Some(__zr_value_17), None), ::std::result::Result::Err(__zr_error_18) => (None, Some(__zr_error_18)) });
    if {
        let __zr_test_19 = !(e).is_some();
        __zr_test_19
    } {
        let __zr_permit_20 = (b).as_ref().unwrap().__zr_permit();
        let mut __zr_loan_21 = __zr_saved_port_7.__zr_get_mut(&__zr_permit_20);
        println!("{}", (*__zr_loan_21));
        ::std::mem::drop(__zr_loan_21);
        ::std::mem::drop(__zr_permit_20);
        ((b).as_mut().unwrap()).__zr_release();
    }
}
