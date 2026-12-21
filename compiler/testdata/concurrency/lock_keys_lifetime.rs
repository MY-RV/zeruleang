#![forbid(unsafe_code)]
// Generado por zer desde lock_keys_lifetime.zr. No editar.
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
use crate::zr_memory::ArenaMem;

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut n: i32 = 0;
    let __zr_local = ::zrrt::lock::__zr_local(&n);
    let _: Option<ZrError> = ({
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_acquire_1: {
                let __zr_address_2 = ::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_addr((&raw const n).cast_mut())).addr());
                let __zr_group_3 = ::zrrt::refs::Group::new(::std::vec![__zr_address_2]);
                let __zr_permit_4 = match __zr_group_3.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_1 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                let __zr_permit_4_body = __zr_permit_4.__zr_body();
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_5: {
                        n += 1;
                        crate::zr_rt::fail(&("local").to_string());
                    }
                })
            }
        })) {
            Ok(__zr_tmp_6) => __zr_tmp_6,
            Err(__zr_tmp_7) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_7);
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_5: {
                    }
                })
            },
        }
    }).err();
    let mut __zr_targets_8 = ::std::vec![];
    __zr_targets_8.push(::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_addr((&raw const n).cast_mut())).addr()));
    let local = ::zrrt::refs::LockKey::__zr_keys(__zr_targets_8);
    println!("{}", (local).__zr_any_poisoned());
    (local).__zr_clear_poison();
    let _: Option<ZrError> = ('__zr_acquire_9: {
        let mut __zr_targets_10 = ::std::vec![];
        __zr_targets_10.extend((local).__zr_targets());
        let __zr_group_11 = ::zrrt::refs::Group::new(__zr_targets_10);
        let __zr_permit_12 = match __zr_group_11.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_9 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_permit_12_body = __zr_permit_12.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_13: {
                n += 2;
            }
        })
    }).err();
    println!("{}", n);
    let arena: ArenaMem = ArenaMem::new();
    let mut xs: ::zrrt::buffer::Buffer<'_, i32> = { let __zr_tmp_14 = 2usize; let __zr_tmp_15 = 4; let mut __zr_tmp_16 = ::zrrt::owner::borrow(&arena).alloc::<i32>(__zr_tmp_14); __zr_tmp_16.resize(__zr_tmp_14, __zr_tmp_15); __zr_tmp_16 };
    let __zr_local2 = ::zrrt::lock::__zr_local(&xs);
    let dueño: ::zrrt::owner::Borrowed<'_, i32> = ::zrrt::owner::borrow(&arena).create(5);
    let mut __zr_targets_17 = ::std::vec![];
    __zr_targets_17.push(::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_index(&(xs), (0) as usize)).addr()));
    __zr_targets_17.push(::zrrt::refs::Target::address(((dueño).ptr()).addr()));
    let llaves = ::zrrt::refs::LockKey::__zr_keys(__zr_targets_17);
    let _: Option<ZrError> = ({
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_acquire_19: {
                let mut __zr_targets_20 = ::std::vec![];
                __zr_targets_20.extend((llaves).__zr_targets());
                let __zr_group_21 = ::zrrt::refs::Group::new(__zr_targets_20);
                let __zr_permit_22 = match __zr_group_21.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_19 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                let __zr_permit_22_body = __zr_permit_22.__zr_body();
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_23: {
                        {
                            let __zr_tmp_25 = (0) as usize;
                            let _ = &((xs)[__zr_tmp_25]);
                            let __zr_tmp_24 = 1;
                            (xs)[__zr_tmp_25] += __zr_tmp_24;
                        }
                        crate::zr_rt::fail(&("arena").to_string());
                    }
                })
            }
        })) {
            Ok(__zr_tmp_26) => __zr_tmp_26,
            Err(__zr_tmp_27) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_27);
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_23: {
                    }
                })
            },
        }
    }).err();
    println!("{}", (llaves).__zr_any_poisoned());
    (llaves).__zr_clear_poison();
    let _: Option<ZrError> = ('__zr_acquire_28: {
        let mut __zr_targets_29 = ::std::vec![];
        __zr_targets_29.extend((llaves).__zr_targets());
        let __zr_group_30 = ::zrrt::refs::Group::new(__zr_targets_29);
        let __zr_permit_31 = match __zr_group_30.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_28 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_permit_31_body = __zr_permit_31.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_32: {
                println!("{}", (xs)[(0) as usize]);
            }
        })
    }).err();
    { let __zr_tmp_33 = 8; let __zr_tmp_34 = &mut (xs); __zr_tmp_34.push(__zr_tmp_33);  };
    ::std::mem::drop(xs);
    ::std::mem::drop(dueño);
    ::std::mem::drop(arena);
    let mut lista: Vec<i32> = vec![10, 20];
    let __zr_local3 = ::zrrt::lock::__zr_local(&lista);
    let _: Option<ZrError> = ({
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_acquire_36: {
                let __zr_address_37 = ::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_index(&(lista), (1) as usize)).addr()).__zr_local(&__zr_local3);
                let __zr_group_38 = ::zrrt::refs::Group::new(::std::vec![__zr_address_37]);
                let __zr_permit_39 = match __zr_group_38.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_36 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                let __zr_permit_39_body = __zr_permit_39.__zr_body();
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_40: {
                        crate::zr_rt::fail(&("último").to_string());
                    }
                })
            }
        })) {
            Ok(__zr_tmp_41) => __zr_tmp_41,
            Err(__zr_tmp_42) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_42);
                ::std::result::Result::<_, ZrError>::Ok({
                    '__zr_blk_40: {
                    }
                })
            },
        }
    }).err();
    println!("{}", {
        let mut __zr_targets_43 = ::std::vec![];
        __zr_targets_43.push(::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_index(&(lista), (1) as usize)).addr()).__zr_local(&__zr_local3));
        ::zrrt::refs::LockKey::__zr_keys(__zr_targets_43).__zr_any_poisoned()
    });
    { let __zr_tmp_44 = &mut (lista); __zr_local3.__zr_resize(__zr_tmp_44, usize::MAX, |__zr_tmp_44| { __zr_tmp_44.pop().expect("arreglo vacío: usa tryPop()") }) };
    { let __zr_tmp_45 = 30; let __zr_tmp_46 = &mut (lista); __zr_local3.__zr_resize(__zr_tmp_46, usize::MAX, |__zr_tmp_46| { __zr_tmp_46.push(__zr_tmp_45);  }) };
    println!("{}", {
        let mut __zr_targets_47 = ::std::vec![];
        __zr_targets_47.push(::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_index(&(lista), (1) as usize)).addr()).__zr_local(&__zr_local3));
        ::zrrt::refs::LockKey::__zr_keys(__zr_targets_47).__zr_any_poisoned()
    });
    __zr_local3.__zr_drop(lista);
}

mod zr_memory {
    pub(crate) use ::zrrt::owner::Memory;
    pub(crate) use ::zrrt::System as SystemMem;
    pub(crate) use ::zrrt::owner::Arena as ArenaMem;
}
