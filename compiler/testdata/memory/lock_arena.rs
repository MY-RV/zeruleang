#![forbid(unsafe_code)]
// Generado por zer desde lock_arena.zr. No editar.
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
use crate::zr_memory::ArenaMem;

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let arena: ArenaMem = ArenaMem::new();
    let mut n: ::zrrt::owner::Borrowed<'_, i32> = ::zrrt::owner::borrow(&arena).create(7);
    let mut xs: ::zrrt::buffer::Buffer<'_, i32> = { let __zr_tmp_0 = 2usize; let __zr_tmp_1 = 3; let mut __zr_tmp_2 = ::zrrt::owner::borrow(&arena).alloc::<i32>(__zr_tmp_0); __zr_tmp_2.resize(__zr_tmp_0, __zr_tmp_1); __zr_tmp_2 };
    let __zr_local = ::zrrt::lock::__zr_local(&xs);
    '__zr_acquire_3: {
        let __zr_address_4 = ::zrrt::refs::Target::address(((n).ptr()).addr());
        let __zr_address_5 = ::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_index(&(xs), (1) as usize)).addr());
        let __zr_group_6 = ::zrrt::refs::Group::new(::std::vec![__zr_address_4, __zr_address_5]);
        let __zr_permit_7 = match __zr_group_6.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_3 };
        let __zr_permit_7_body = __zr_permit_7.__zr_body();
        {
            let p: ::zrrt::pointer::Ptr<i32> = (n).ptr();
            {
                {
                    let __zr_tmp_9 = (1) as usize;
                    let _ = &((xs)[__zr_tmp_9]);
                    let __zr_tmp_8 = (*(p).__zr_borrow());
                    (xs)[__zr_tmp_9] += __zr_tmp_8;
                }
            };
        }
    };
    println!("{}", (xs)[(1) as usize]);
    let mut __zr_targets_10 = ::std::vec![];
    __zr_targets_10.push(::zrrt::refs::Target::address(((n).ptr()).addr()));
    __zr_targets_10.push(::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_index(&(xs), (0) as usize)).addr()));
    let llaves = ::zrrt::refs::LockKey::__zr_keys(__zr_targets_10);
    let _: Option<ZrError> = ('__zr_acquire_11: {
        let mut __zr_targets_12 = ::std::vec![];
        __zr_targets_12.extend((llaves).__zr_targets());
        let __zr_group_13 = ::zrrt::refs::Group::new(__zr_targets_12);
        let __zr_permit_14 = match __zr_group_13.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_11 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_permit_14_body = __zr_permit_14.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_15: {
                {
                    let __zr_tmp_17 = (0) as usize;
                    let _ = &((xs)[__zr_tmp_17]);
                    let __zr_tmp_16 = 1;
                    (xs)[__zr_tmp_17] += __zr_tmp_16;
                }
            }
        })
    }).err();
    let _: Option<ZrError> = ('__zr_acquire_18: {
        let mut __zr_targets_19 = ::std::vec![];
        __zr_targets_19.extend((llaves).__zr_targets());
        let __zr_group_20 = ::zrrt::refs::Group::new(__zr_targets_19);
        let __zr_permit_21 = match __zr_group_20.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_18 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_permit_21_body = __zr_permit_21.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_22: {
                println!("{}", (xs)[(0) as usize]);
            }
        })
    }).err();
    ::std::mem::drop(n);
    { let __zr_tmp_23 = 4; let __zr_tmp_24 = &mut (xs); __zr_tmp_24.push(__zr_tmp_23);  };
    ::std::mem::drop(xs);
    ::std::mem::drop(arena);
}

mod zr_memory {
    pub(crate) use ::zrrt::owner::Memory;
    pub(crate) use ::zrrt::System as SystemMem;
    pub(crate) use ::zrrt::owner::Arena as ArenaMem;
}
