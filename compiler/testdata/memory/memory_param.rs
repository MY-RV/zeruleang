#![forbid(unsafe_code)]
// Generado por zer desde memory_param.zr. No editar.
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
use crate::zr_memory::Memory;
use crate::zr_memory::SystemMem;
use crate::zr_memory::ArenaMem;

fn segundo<T: ::std::clone::Clone + 'static>(uno: T, dos: T) -> T {
    return dos;
}

fn agregar(xs: &mut dyn ::zrrt::buffer::Array<i32>) {
    { let __zr_tmp_0 = 6; let __zr_tmp_1 = 7; let __zr_tmp_2 = &mut (*(xs)); __zr_tmp_2.extend([__zr_tmp_0, __zr_tmp_1]);  };
}

fn lista<'zr>(m: &'zr dyn Memory) -> ::zrrt::buffer::Buffer<'zr, i32> {
    return { let __zr_tmp_3 = 1usize; let __zr_tmp_4 = 5; let mut __zr_tmp_5 = ::zrrt::owner::borrow(m).alloc::<i32>(__zr_tmp_3); __zr_tmp_5.resize(__zr_tmp_3, __zr_tmp_4); __zr_tmp_5 };
}

fn cargar(m: &dyn Memory) {
    let crear: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb dyn Memory) -> ::zrrt::owner::Borrowed<'zr_cb, i32> + '_> = { let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb dyn Memory) -> ::zrrt::owner::Borrowed<'zr_cb, i32> + '_> = ::std::boxed::Box::new(|origen: &dyn Memory| ::zrrt::owner::borrow(origen).create(42)); __zr_callback };
    let mut n: ::zrrt::owner::Borrowed<'_, i32> = (crear)(m);
    let p: ::zrrt::pointer::Ptr<i32> = (n).ptr();
    let mut xs: ::zrrt::buffer::Buffer<'_, i32> = lista(m);
    agregar(&mut xs);
    {
        println!("{} {} {}", (*(p).__zr_borrow()), (xs)[(0) as usize], (xs)[(2) as usize]);
    };
}

fn generica<M: ::std::clone::Clone + 'static + Memory>(m: &M) {
    let mut n: Option<::zrrt::owner::Borrowed<'_, i32>> = ::zrrt::owner::borrow(m).try_create(8);
    if (n).is_some() {
        let p: ::zrrt::pointer::Ptr<i32> = ((n).as_ref().unwrap()).ptr();
        {
            println!("{}", (*(p).__zr_borrow()));
        };
    }
    let xs: Option<::zrrt::buffer::Buffer<'_, usize>> = { let __zr_tmp_6 = 3usize; let __zr_tmp_7 = &(::std::boxed::Box::new(|i: usize| i + 1usize)); let mut __zr_tmp_8 = ::zrrt::owner::borrow(m).try_alloc::<usize>(__zr_tmp_6); if let Some(__zr_tmp_9) = __zr_tmp_8.as_mut() { for __zr_tmp_10 in 0..__zr_tmp_6 { __zr_tmp_9.push((__zr_tmp_7)(__zr_tmp_10)); } } __zr_tmp_8 };
    if (xs).is_some() {
        println!("{}", ((xs).as_ref().unwrap())[(2) as usize]);
    }
}

fn mezclar<'zr>(m: &'zr dyn Memory, sistema: bool) -> ::zrrt::buffer::Buffer<'zr, i32> {
    if sistema {
        return ::zrrt::buffer::Buffer::from({ let __zr_tmp_11 = 1usize; let __zr_tmp_12 = 9; let mut __zr_tmp_13 = (::zrrt::System).alloc::<i32>(__zr_tmp_11); __zr_tmp_13.resize(__zr_tmp_11, __zr_tmp_12); __zr_tmp_13 });
    }
    return lista(m);
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    cargar(&(::zrrt::System));
    let arena: ArenaMem = ArenaMem::new();
    cargar(&arena);
    generica::<SystemMem>(&((::zrrt::System)));
    generica::<ArenaMem>(&(arena));
    let mut xs: ::zrrt::buffer::Buffer<'_, i32> = ::zrrt::buffer::Buffer::from((::zrrt::System).alloc::<i32>(0usize));
    xs = mezclar(&arena, false);
    println!("{}", (xs)[(0) as usize]);
    xs = mezclar(&(::zrrt::System), true);
    println!("{}", (xs)[(0) as usize]);
    ::std::mem::drop(xs);
    let anidado: ::zrrt::owner::Owned<::zrrt::owner::Borrowed<'_, i32>> = (::zrrt::System).create(::zrrt::owner::borrow(&arena).create(3));
    ::std::mem::drop(anidado);
    let otra: ArenaMem = ArenaMem::new();
    let n: ::zrrt::owner::Borrowed<'_, i32> = __zr_concrete_15(::zrrt::owner::borrow(&otra).create(1), ::zrrt::owner::borrow(&arena).create(2));
    ::std::mem::drop(otra);
    ::std::mem::drop(n);
    ::std::mem::drop(arena);
    let sistema: SystemMem = ::zrrt::System;
    cargar(&sistema);
}

pub(crate) fn __zr_concrete_15<'zr>(uno: ::zrrt::owner::Borrowed<'_, i32>, dos: ::zrrt::owner::Borrowed<'zr, i32>) -> ::zrrt::owner::Borrowed<'zr, i32> {
    return dos;
}

mod zr_memory {
    pub(crate) use ::zrrt::owner::Memory;
    pub(crate) use ::zrrt::System as SystemMem;
    pub(crate) use ::zrrt::owner::Arena as ArenaMem;
}
