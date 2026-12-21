#![forbid(unsafe_code)]
// Generado por zer desde lock_until.zr. No editar.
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

#[derive(Clone)]
struct Trabajo {
    pendientes: Vec<i32>,
}

fn hay(t: &Trabajo) -> bool {
    return ((t.pendientes).len()) > 0usize;
}

fn siguiente(p: &::zrrt::refs::WriteLock<Trabajo>) -> i32 {
    let (pedido, err) = (match '__zr_acquire_0: {
        let __zr_port_2 = &(p);
        let __zr_options_4 = ::zrrt::refs::LockOptions { immediate: false, poisoned_error: true, token: None };
        let __zr_group_3 = ::zrrt::refs::Group::new(::std::vec![__zr_port_2.__zr_target()]).__zr_options(__zr_options_4);
        let __zr_permit_5 = match __zr_group_3.__zr_lock_until(None, __zr_options_4.poisoned_error, |__zr_view_6| {
            let __zr_locked_1 = &*__zr_view_6.__zr_get(__zr_port_2.__zr_read());
            hay(&(*__zr_locked_1))
        }) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_0 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_1 = &mut *__zr_port_2.__zr_get_mut(&__zr_permit_5);
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_7: {
                break '__zr_blk_7 ({ let __zr_tmp_8 = &mut ((*__zr_locked_1).pendientes); (if __zr_tmp_8.is_empty() { None } else { Some(__zr_tmp_8.remove(0)) }).expect("arreglo vacío: usa tryPopStart()") });
            }
        })
    } { ::std::result::Result::Ok(__zr_value_9) => (Some(__zr_value_9), None), ::std::result::Result::Err(__zr_error_10) => (None, Some(__zr_error_10)) });
    if (err).is_some() {
        crate::zr_rt::raise((*((err).as_ref().unwrap())).clone());
    }
    return (pedido).unwrap();
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let r: ::zrrt::refs::Ref<Trabajo> = ::zrrt::refs::Ref::__zr_new(Trabajo { pendientes: vec![7, 8] });
    println!("{}", siguiente(&(*(r).__zr_write())));
    let mut n: i32 = 1;
    let err: Option<ZrError> = ('__zr_acquire_11: {
        let __zr_port_13 = &(r);
        let __zr_port_13 = __zr_port_13.__zr_read();
        let __zr_address_14 = ::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_addr((&raw const n).cast_mut())).addr());
        let __zr_options_16 = ::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: None };
        let __zr_group_15 = ::zrrt::refs::Group::new(::std::vec![__zr_port_13.__zr_target(), __zr_address_14]).__zr_options(__zr_options_16);
        let __zr_permit_17 = match __zr_group_15.__zr_lock_until(None, __zr_options_16.poisoned_error, |__zr_view_18| {
            let __zr_locked_12 = &*__zr_view_18.__zr_get(__zr_port_13);
            {
                let queda: usize = (((*__zr_locked_12).pendientes).len());
                return queda > 0usize && n == 1;
            }
        }) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_11 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_12 = &*__zr_port_13.__zr_get(&__zr_permit_17);
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_19: {
                n += ((*__zr_locked_12).pendientes)[(0) as usize];
            }
        })
    }).err();
    if (err).is_some() {
        crate::zr_rt::raise((*((err).as_ref().unwrap())).clone());
    }
    println!("{}", n);
    let xs: Vec<i32> = vec![1, 0];
    let fijo: ::zrrt::refs::IRef<i32> = ::zrrt::refs::IRef::__zr_new(1);
    let _: Option<ZrError> = ('__zr_acquire_20: {
        let __zr_address_21 = ::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_index(&(xs), (0) as usize)).addr());
        let __zr_port_23 = &(fijo);
        let __zr_options_25 = ::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: None };
        let __zr_group_24 = ::zrrt::refs::Group::new(::std::vec![__zr_address_21]).__zr_options(__zr_options_25);
        let __zr_permit_26 = match __zr_group_24.__zr_lock_until(None, __zr_options_25.poisoned_error, |__zr_view_27| {
            let __zr_locked_22 = &*__zr_view_27.__zr_get(__zr_port_23.__zr_read());
            (xs)[(0) as usize] == (*__zr_locked_22)
        }) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_20 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_22 = __zr_port_23.__zr_get();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_28: {
                println!("{}", (xs)[(0) as usize] + (*__zr_locked_22));
            }
        })
    }).err();
    let _: Option<ZrError> = ('__zr_acquire_29: {
        let __zr_port_31 = &(r);
        let __zr_port_31 = __zr_port_31.__zr_read();
        let __zr_options_33 = ::zrrt::refs::LockOptions { immediate: false, poisoned_error: false, token: None };
        let __zr_group_32 = ::zrrt::refs::Group::new(::std::vec![__zr_port_31.__zr_target()]).__zr_options(__zr_options_33);
        let __zr_permit_34 = match __zr_group_32.__zr_lock_until(None, __zr_options_33.poisoned_error, |__zr_view_35| {
            let __zr_locked_30 = &*__zr_view_35.__zr_get(__zr_port_31);
            true
        }) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_29 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_30 = &*__zr_port_31.__zr_get(&__zr_permit_34);
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_36: {
                println!("listo");
            }
        })
    }).err();
}
