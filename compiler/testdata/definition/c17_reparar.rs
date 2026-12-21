#![forbid(unsafe_code)]
// Generado por zer desde c17_reparar.zr. No editar.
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

#[derive(Clone, Copy)]
struct Cuentas {
    a: i32,
    b: i32,
}

fn reparar(r: &::zrrt::refs::Ref<Cuentas>) {
    let err: Option<ZrError> = ('__zr_acquire_0: {
        let __zr_port_2 = &(r);
        let __zr_port_2 = __zr_port_2.__zr_write();
        let __zr_group_3 = ::zrrt::refs::Group::new(::std::vec![__zr_port_2.__zr_target()]);
        let __zr_permit_4 = match __zr_group_3.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_0 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let key = __zr_permit_4.__zr_key();
        let __zr_locked_1 = &mut *__zr_port_2.__zr_get_mut(&__zr_permit_4);
        let __zr_permit_4_body = __zr_permit_4.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_5: {
                if (key).__zr_any_poisoned() {
                    (*__zr_locked_1).a += 10;
                    (key).__zr_clear_poison();
                }
            }
        })
    }).err();
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let r: ::zrrt::refs::Ref<Cuentas> = ::zrrt::refs::Ref::__zr_new(Cuentas { a: 30, b: 2 });
    let _: Option<ZrError> = ({
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_acquire_7: {
                let __zr_port_9 = &(r);
                let __zr_port_9 = __zr_port_9.__zr_write();
                let __zr_permit_10 = match __zr_port_9.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_7 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                let __zr_locked_8 = &mut *__zr_permit_10.__zr_get_mut();
                let __zr_permit_10_body = __zr_permit_10.__zr_body();
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_11: {
                        (*__zr_locked_8).a -= 10;
                        crate::zr_rt::fail(&("corte").to_string());
                    }
                })
            }
        })) {
            Ok(__zr_tmp_12) => __zr_tmp_12,
            Err(__zr_tmp_13) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_13);
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_11: {
                    }
                })
            },
        }
    }).err();
    reparar(&r);
    let _: Option<ZrError> = ('__zr_acquire_14: {
        let __zr_port_16 = &(r);
        let __zr_port_16 = __zr_port_16.__zr_read();
        let __zr_permit_17 = match __zr_port_16.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_14 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_15 = &*__zr_permit_17.__zr_get();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_18: {
                println!("{}", (*__zr_locked_15).a);
            }
        })
    }).err();
    println!("{}", {
        let mut __zr_targets_19 = ::std::vec![];
        let __zr_saved_port_15 = &(r);
        let __zr_saved_port_15 = __zr_saved_port_15.__zr_read();
        __zr_targets_19.push(__zr_saved_port_15.__zr_target());
        ::zrrt::refs::LockKey::__zr_keys(__zr_targets_19).__zr_any_poisoned()
    });
}
