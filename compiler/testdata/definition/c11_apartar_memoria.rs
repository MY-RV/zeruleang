#![forbid(unsafe_code)]
// Generado por zer desde c11_apartar_memoria.zr. No editar.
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

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let ceros: Vec<i32> = { let __zr_tmp_0 = 10usize; let __zr_tmp_1 = 0; let mut __zr_tmp_2 = (::zrrt::System).alloc::<i32>(__zr_tmp_0); __zr_tmp_2.resize(__zr_tmp_0, __zr_tmp_1); __zr_tmp_2 };
    let dobles: Vec<usize> = { let __zr_tmp_3 = 4usize; let __zr_tmp_4 = &(::std::boxed::Box::new(|i: usize| i * 2usize)); let mut __zr_tmp_5 = (::zrrt::System).alloc::<usize>(__zr_tmp_3); for __zr_tmp_6 in 0..__zr_tmp_3 { __zr_tmp_5.push((__zr_tmp_4)(__zr_tmp_6)); } __zr_tmp_5 };
    let vacio: Vec<i32> = (::zrrt::System).alloc::<i32>(8usize);
    println!("{} {} {} {} {} {}", ((ceros).len()), (ceros)[(9) as usize], ((dobles).len()), (dobles)[(3) as usize], ((vacio).len()), (vacio).capacity());
}

mod zr_memory {
    pub(crate) use ::zrrt::owner::Memory;
    pub(crate) use ::zrrt::System as SystemMem;
    pub(crate) use ::zrrt::owner::Arena as ArenaMem;
}
