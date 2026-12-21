#![forbid(unsafe_code)]
// Generado por zer desde lock_options.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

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

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let r: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(3);
    let n: i32 = 1;
    let __zr_local = ::zrrt::lock::__zr_local(&n);
    let __zr_group_2: String = String::from("immediate");
    let __zr_group_3: String = String::from("error");
    let __zr_group_4: Option<&::zrrt::refs::LockToken> = None;
    let (total, err) = (match '__zr_acquire_0: {
        let __zr_port_2 = &(r);
        let __zr_port_2 = __zr_port_2.__zr_write();
        let __zr_address_3 = ::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_addr((&raw const n).cast_mut())).addr());
        let __zr_group_5 = ::zrrt::refs::Group::new(::std::vec![__zr_port_2.__zr_target(), __zr_address_3]).__zr_options(::zrrt::refs::LockOptions { immediate: ((&__zr_group_2).to_string() == ("immediate").to_string()), poisoned_error: ((&__zr_group_3).to_string() == ("error").to_string()), token: __zr_group_4 });
        let __zr_permit_6 = match __zr_group_5.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_0 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_1 = &mut *__zr_port_2.__zr_get_mut(&__zr_permit_6);
        let __zr_permit_6_body = __zr_permit_6.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_7: {
                (*__zr_locked_1) += n;
                break '__zr_blk_7 (*__zr_locked_1);
            }
        })
    } { ::std::result::Result::Ok(__zr_value_8) => (Some(__zr_value_8), None), ::std::result::Result::Err(__zr_error_9) => (None, Some(__zr_error_9)) });
    if (err).is_some() {
        crate::zr_rt::raise((*((err).as_ref().unwrap())).clone());
    }
    println!("{}", (total).unwrap());
    let _: Option<ZrError> = ('__zr_acquire_10: {
        let __zr_port_12 = &(r);
        let __zr_port_12 = __zr_port_12.__zr_read();
        let __zr_permit_13 = match __zr_port_12.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_10 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_11 = &*__zr_permit_13.__zr_get();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_14: {
                println!("{}", (*__zr_locked_11));
            }
        })
    }).err();
    let _: Option<ZrError> = ({
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_acquire_16: {
                let __zr_port_18 = &(r);
                let __zr_port_18 = __zr_port_18.__zr_write();
                let __zr_group_19 = ::zrrt::refs::Group::new(::std::vec![__zr_port_18.__zr_target()]).__zr_options(::zrrt::refs::LockOptions { immediate: ((&__zr_group_2).to_string() == ("immediate").to_string()), poisoned_error: ((&__zr_group_3).to_string() == ("error").to_string()), token: __zr_group_4 });
                let __zr_permit_20 = match __zr_group_19.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_16 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                let __zr_locked_17 = &mut *__zr_port_18.__zr_get_mut(&__zr_permit_20);
                let __zr_permit_20_body = __zr_permit_20.__zr_body();
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_21: {
                        crate::zr_rt::fail(&("fallo del cuerpo").to_string());
                    }
                })
            }
        })) {
            Ok(__zr_tmp_22) => __zr_tmp_22,
            Err(__zr_tmp_23) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_23);
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_21: {
                        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                        let _: Option<ZrError> = ('__zr_acquire_24: {
                            let __zr_port_26 = &(r);
                            let __zr_port_26 = __zr_port_26.__zr_read();
                            let __zr_group_27 = ::zrrt::refs::Group::new(::std::vec![__zr_port_26.__zr_target()]).__zr_options(::zrrt::refs::LockOptions { immediate: true, poisoned_error: false, token: None });
                            let __zr_permit_28 = match __zr_group_27.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_24 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                            let __zr_locked_25 = &*__zr_port_26.__zr_get(&__zr_permit_28);
                            ::std::result::Result::<_, ZrError>::Ok({
                                '__zr_blk_29: {
                                    println!("{}", (*__zr_locked_25));
                                }
                            })
                        }).err();
                    }
                })
            },
        }
    }).err();
}
