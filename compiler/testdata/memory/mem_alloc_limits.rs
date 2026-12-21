#![forbid(unsafe_code)]
// Generado por zer desde mem_alloc_limits.zr. No editar.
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

#[derive(Clone)]
struct Vacio {
}

impl Vacio {
    fn __zr_dispose(&self) {
        println!("vacío");
    }
}

impl ::std::ops::Drop for Vacio {
    fn drop(&mut self) { self.__zr_dispose(); }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let ninguno: Vec<i32> = { let __zr_tmp_0 = 0usize; let __zr_tmp_1 = &(::std::boxed::Box::new(|i: usize| {
        println!("{}", i);
        return 1;
    })); let mut __zr_tmp_2 = (::zrrt::System).alloc::<i32>(__zr_tmp_0); for __zr_tmp_3 in 0..__zr_tmp_0 { __zr_tmp_2.push((__zr_tmp_1)(__zr_tmp_3)); } __zr_tmp_2 };
    println!("{} {}", ((ninguno).len()), (ninguno).capacity());
    let n: usize = 18446744073709551615usize;
    let desborde: Option<Vec<u64>> = { let __zr_tmp_4 = n; let __zr_tmp_5 = &(::std::boxed::Box::new(|i: usize| {
        println!("{}", i);
        return 1u64;
    })); let mut __zr_tmp_6 = (::zrrt::System).try_alloc::<u64>(__zr_tmp_4); if let Some(__zr_tmp_7) = __zr_tmp_6.as_mut() { for __zr_tmp_8 in 0..__zr_tmp_4 { __zr_tmp_7.push((__zr_tmp_5)(__zr_tmp_8)); } } __zr_tmp_6 };
    if !(desborde).is_some() {
        println!("sin memoria");
    }
    let mut vacios: Option<Vec<Vacio>> = (::zrrt::System).try_alloc::<Vacio>(n);
    if (vacios).is_some() {
        println!("{}", (((vacios).as_ref().unwrap()).len()));
        { let __zr_tmp_9 = Vacio {  }; let __zr_tmp_10 = Vacio {  }; let __zr_tmp_11 = &mut ((vacios).as_mut().unwrap()); __zr_tmp_11.extend([__zr_tmp_9, __zr_tmp_10]);  };
    }
    let cero: Vec<Vacio> = { let __zr_tmp_12 = 0usize; let __zr_tmp_13 = Vacio {  }; let mut __zr_tmp_14 = (::zrrt::System).alloc::<Vacio>(__zr_tmp_12); __zr_tmp_14.resize(__zr_tmp_12, __zr_tmp_13); __zr_tmp_14 };
    println!("{}", ((cero).len()));
}

mod zr_memory {
    pub(crate) use ::zrrt::owner::Memory;
    pub(crate) use ::zrrt::System as SystemMem;
    pub(crate) use ::zrrt::owner::Arena as ArenaMem;
}
