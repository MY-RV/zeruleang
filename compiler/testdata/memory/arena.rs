#![forbid(unsafe_code)]
// Generado por zer desde arena.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

mod zr_rt {
    pub(super) struct Failure { pub message: ::std::string::String }
    pub(super) fn fail(message: &str) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string() })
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

#[derive(Clone)]
struct Ficha {
    id: usize,
}

impl Ficha {
    fn __zr_dispose(&self) {
        println!("suelta {}", self.id);
    }
}

impl ::std::ops::Drop for Ficha {
    fn drop(&mut self) { self.__zr_dispose(); }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let arena: ArenaMem = ArenaMem::new();
    let mut primero: ::zrrt::owner::Borrowed<'_, u64> = ::zrrt::owner::borrow(&arena).create(55u64);
    let p: ::zrrt::pointer::Ptr<u64> = (primero).ptr();
    for i in 1usize..300usize {
        let xs: ::zrrt::buffer::Buffer<'_, u8> = { let __zr_tmp_0 = i; let __zr_tmp_1 = 7u8; let mut __zr_tmp_2 = ::zrrt::owner::borrow(&arena).alloc::<u8>(__zr_tmp_0); __zr_tmp_2.resize(__zr_tmp_0, __zr_tmp_1); __zr_tmp_2 };
        let ys: ::zrrt::buffer::Buffer<'_, u64> = { let __zr_tmp_3 = i; let __zr_tmp_4 = 11u64; let mut __zr_tmp_5 = ::zrrt::owner::borrow(&arena).alloc::<u64>(__zr_tmp_3); __zr_tmp_5.resize(__zr_tmp_3, __zr_tmp_4); __zr_tmp_5 };
        let zs: ::zrrt::buffer::Buffer<'_, u128> = { let __zr_tmp_6 = i; let __zr_tmp_7 = 13u128; let mut __zr_tmp_8 = ::zrrt::owner::borrow(&arena).alloc::<u128>(__zr_tmp_6); __zr_tmp_8.resize(__zr_tmp_6, __zr_tmp_7); __zr_tmp_8 };
        if (xs)[(i - 1usize) as usize] != 7u8 || (ys)[(0) as usize] != 11u64 || (zs)[(i - 1usize) as usize] != 13u128 {
            crate::zr_rt::fail(&("dato incorrecto").to_string());
        }
    }
    {
        println!("{}", (*(p).__zr_borrow()));
    };
    ::std::mem::drop(primero);
    {
        '__zr_blk_9: {
            let a: ::zrrt::owner::Borrowed<'_, Ficha> = ::zrrt::owner::borrow(&arena).create(Ficha { id: 1usize });
            let mut fichas: ::zrrt::buffer::Buffer<'_, Ficha> = { let __zr_tmp_10 = 2usize; let __zr_tmp_11 = &(::std::boxed::Box::new(|i: usize| Ficha { id: i + 2usize })); let mut __zr_tmp_12 = ::zrrt::owner::borrow(&arena).alloc::<Ficha>(__zr_tmp_10); for __zr_tmp_13 in 0..__zr_tmp_10 { __zr_tmp_12.push((__zr_tmp_11)(__zr_tmp_13)); } __zr_tmp_12 };
            { let __zr_tmp_14 = Ficha { id: 4usize }; let __zr_tmp_15 = &mut (fichas); __zr_tmp_15.push(__zr_tmp_14);  };
            ::std::mem::drop(a);
            println!("antes");
        }
    };
    println!("arena");
    ::std::mem::drop(arena);
}

mod zr_memory {
    pub(crate) use ::zrrt::owner::Memory;
    pub(crate) use ::zrrt::System as SystemMem;
    pub(crate) use ::zrrt::owner::Arena as ArenaMem;
}
