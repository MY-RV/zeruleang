#![forbid(unsafe_code)]
// Generado por zer desde lock_arena.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

mod zr_rt {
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
    '__zr_acquire_3: {
        let __zr_address_4 = ::zrrt::refs::Target::address(((n).ptr()).addr());
        let __zr_address_5 = ::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_index(&(xs), (1) as usize)).addr());
        let __zr_group_6 = ::zrrt::refs::Group::new(::std::vec![__zr_address_4, __zr_address_5]);
        let __zr_permit_7 = match __zr_group_6.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_3 };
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
    ::std::mem::drop(n);
    { let __zr_tmp_10 = 4; let __zr_tmp_11 = &mut (xs); __zr_tmp_11.push(__zr_tmp_10);  };
    ::std::mem::drop(xs);
    ::std::mem::drop(arena);
}

mod zr_memory {
    pub(crate) use ::zrrt::owner::Memory;
    pub(crate) use ::zrrt::System as SystemMem;
    pub(crate) use ::zrrt::owner::Arena as ArenaMem;
}
