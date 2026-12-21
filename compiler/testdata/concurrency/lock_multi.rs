#![forbid(unsafe_code)]
// Generado por zer desde lock_multi.zr. No editar.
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

fn indice(i: i32) -> i32 {
    println!("{}", i);
    return i;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let cajas: Vec<::zrrt::refs::Ref<i32>> = vec![::zrrt::refs::Ref::__zr_new(3), ::zrrt::refs::Ref::__zr_new(4)];
    let mut xs: Vec<i32> = vec![5, 6];
    let __zr_local = ::zrrt::lock::__zr_local(&xs);
    let (n, err) = (match '__zr_acquire_0: {
        let __zr_port_2 = &((cajas)[(indice(1)) as usize]);
        let __zr_port_2 = __zr_port_2.__zr_write();
        let __zr_address_3 = ::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_index(&(xs), (indice(0)) as usize)).addr()).__zr_local(&__zr_local);
        let __zr_port_5 = &((cajas)[(indice(0)) as usize]);
        let __zr_port_5 = __zr_port_5.__zr_read();
        let __zr_group_6 = ::zrrt::refs::Group::new(::std::vec![__zr_port_2.__zr_target(), __zr_address_3, __zr_port_5.__zr_target()]);
        let __zr_permit_7 = match __zr_group_6.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_0 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_1 = &mut *__zr_port_2.__zr_get_mut(&__zr_permit_7);
        let __zr_locked_4 = &*__zr_port_5.__zr_get(&__zr_permit_7);
        let __zr_permit_7_body = __zr_permit_7.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_8: {
                (*__zr_locked_1) += (*__zr_locked_4);
                {
                    let __zr_tmp_10 = (0) as usize;
                    let _ = &((xs)[__zr_tmp_10]);
                    let __zr_tmp_9 = (*__zr_locked_1);
                    (xs)[__zr_tmp_10] += __zr_tmp_9;
                }
                break '__zr_blk_8 (xs)[(0) as usize];
            }
        })
    } { ::std::result::Result::Ok(__zr_value_11) => (Some(__zr_value_11), None), ::std::result::Result::Err(__zr_error_12) => (None, Some(__zr_error_12)) });
    if (err).is_some() {
        crate::zr_rt::raise((*((err).as_ref().unwrap())).clone());
    }
    println!("{}", (n).unwrap());
    let r: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(9);
    let i: ::zrrt::refs::IRef<i32> = ::zrrt::refs::IRef::__zr_new(2);
    '__zr_acquire_13: {
        let __zr_port_15 = &(r);
        let __zr_port_15 = __zr_port_15.__zr_read();
        let __zr_port_17 = &(r);
        let __zr_port_17 = __zr_port_17.__zr_read();
        let __zr_port_19 = &(i);
        let __zr_group_20 = ::zrrt::refs::Group::new(::std::vec![__zr_port_15.__zr_target(), __zr_port_17.__zr_target()]);
        let __zr_permit_21 = match __zr_group_20.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_13 };
        let __zr_locked_14 = &*__zr_port_15.__zr_get(&__zr_permit_21);
        let __zr_locked_16 = &*__zr_port_17.__zr_get(&__zr_permit_21);
        let __zr_locked_18 = __zr_port_19.__zr_get();
        {
            println!("{}", (*__zr_locked_14) + (*__zr_locked_16) + (*__zr_locked_18));
        }
    };
}
