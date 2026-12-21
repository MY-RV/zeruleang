#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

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
    let a: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(5);
    '__zr_acquire_1: {
        let __zr_key_2 = crate::cuenta::__zr_global_0.__zr_key(|| ::zrrt::refs::Ref::__zr_new(())).__zr_write();
        let __zr_port_4 = &(a);
        let __zr_port_4 = __zr_port_4.__zr_read();
        let __zr_group_5 = ::zrrt::refs::Group::new(::std::vec![__zr_key_2.__zr_target(), __zr_port_4.__zr_target()]);
        let __zr_permit_6 = match __zr_group_5.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_1 };
        let __zr_locked_3 = &*__zr_port_4.__zr_get(&__zr_permit_6);
        let __zr_permit_6_body = __zr_permit_6.__zr_body();
        {
            {
                let __zr_tmp_7 = (*__zr_locked_3);
                (*crate::cuenta::__zr_global_0.__zr_write()) += __zr_tmp_7;
            }
        }
    };
    '__zr_acquire_8: {
        let __zr_key_9 = crate::cuenta::__zr_global_0.__zr_key(|| ::zrrt::refs::Ref::__zr_new(())).__zr_write();
        let __zr_port_13 = &(a);
        let __zr_port_13 = __zr_port_13.__zr_read();
        let __zr_group_14 = ::zrrt::refs::Group::new(::std::vec![__zr_key_9.__zr_target(), __zr_port_13.__zr_target()]);
        let __zr_permit_15 = match __zr_group_14.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_8 };
        let __zr_locked_12 = &*__zr_port_13.__zr_get(&__zr_permit_15);
        let __zr_permit_15_body = __zr_permit_15.__zr_body();
        {
            println!("{}", crate::cuenta::__zr_global_0.__zr_copy());
        }
    };
    let b: ::zrrt::refs::Ref<i32> = <::zrrt::refs::Ref<i32> as ::std::clone::Clone>::clone(&(a));
    let v: ::zrrt::refs::VRef<i32> = a.__zr_view();
    '__zr_acquire_16: {
        let __zr_port_18 = &(a);
        let __zr_port_18 = __zr_port_18.__zr_read();
        let __zr_port_20 = &(b);
        let __zr_port_20 = __zr_port_20.__zr_read();
        let __zr_port_22 = &(v);
        let __zr_port_22 = __zr_port_22.__zr_read();
        let __zr_group_23 = ::zrrt::refs::Group::new(::std::vec![__zr_port_18.__zr_target(), __zr_port_20.__zr_target(), __zr_port_22.__zr_target()]);
        let __zr_permit_24 = match __zr_group_23.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_16 };
        let __zr_locked_17 = &*__zr_port_18.__zr_get(&__zr_permit_24);
        let __zr_locked_19 = &*__zr_port_20.__zr_get(&__zr_permit_24);
        let __zr_locked_21 = &*__zr_port_22.__zr_get(&__zr_permit_24);
        {
            println!("{}", (*__zr_locked_17) + (*__zr_locked_19) + (*__zr_locked_21));
        }
    };
    let err: Option<ZrError> = ('__zr_acquire_25: {
        let __zr_port_27 = &(a);
        let __zr_port_27 = __zr_port_27.__zr_write();
        let __zr_port_29 = &(b);
        let __zr_port_29 = __zr_port_29.__zr_read();
        let __zr_group_30 = ::zrrt::refs::Group::new(::std::vec![__zr_port_27.__zr_target(), __zr_port_29.__zr_target()]);
        let __zr_permit_31 = match __zr_group_30.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_25 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_26 = &mut *__zr_port_27.__zr_get_mut(&__zr_permit_31);
        let __zr_locked_28 = &*__zr_port_29.__zr_get(&__zr_permit_31);
        let __zr_permit_31_body = __zr_permit_31.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_32: {
                println!("no entra");
            }
        })
    }).err();
    if (err).is_some() {
        println!("alias");
    }
    let otro: Option<ZrError> = ('__zr_acquire_33: {
        let __zr_port_35 = &(b);
        let __zr_port_35 = __zr_port_35.__zr_write();
        let __zr_port_37 = &(a);
        let __zr_port_37 = __zr_port_37.__zr_write();
        let __zr_group_38 = ::zrrt::refs::Group::new(::std::vec![__zr_port_35.__zr_target(), __zr_port_37.__zr_target()]);
        let __zr_permit_39 = match __zr_group_38.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_33 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_34 = &mut *__zr_port_35.__zr_get_mut(&__zr_permit_39);
        let __zr_locked_36 = &mut *__zr_port_37.__zr_get_mut(&__zr_permit_39);
        let __zr_permit_39_body = __zr_permit_39.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_40: {
                println!("no entra");
            }
        })
    }).err();
    if (otro).is_some() {
        println!("dos escrituras");
    }
    let mut xs: Vec<i32> = vec![2];
    let __zr_local = ::zrrt::lock::__zr_local(&xs);
    let i: i32 = 0;
    let fallo: Option<ZrError> = ('__zr_acquire_41: {
        let __zr_address_42 = ::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_index(&(xs), (0) as usize)).addr()).__zr_local(&__zr_local);
        let __zr_address_43 = ::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_index(&(xs), (i) as usize)).addr()).__zr_local(&__zr_local);
        let __zr_group_44 = ::zrrt::refs::Group::new(::std::vec![__zr_address_42, __zr_address_43]);
        let __zr_permit_45 = match __zr_group_44.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_41 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_permit_45_body = __zr_permit_45.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_46: {
                {
                    let __zr_tmp_47 = 0;
                    let __zr_tmp_48 = (0) as usize;
                    let _ = &((xs)[__zr_tmp_48]);
                    (xs)[__zr_tmp_48] = __zr_tmp_47;
                }
            }
        })
    }).err();
    if (fallo).is_some() {
        println!("{}", (xs)[(0) as usize]);
    }
}

mod cuenta {
    #[allow(non_upper_case_globals)]
    pub static __zr_global_0: ::zrrt::global::Global<i32, ::zrrt::refs::Ref<()>> = ::zrrt::global::Global::__zr_new(|| 2);
}
