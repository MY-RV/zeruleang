#![forbid(unsafe_code)]
// Generado por zer desde c12_poner_y_quitar.zr. No editar.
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
    let mut xs: Vec<i32> = vec![];
    { let __zr_tmp_0 = 5usize; let __zr_tmp_1 = &mut (xs); __zr_tmp_1.reserve(__zr_tmp_0);  };
    { let __zr_tmp_2 = 10; let __zr_tmp_3 = 20; let __zr_tmp_4 = 30; let __zr_tmp_5 = &mut (xs); __zr_tmp_5.extend([__zr_tmp_2, __zr_tmp_3, __zr_tmp_4]);  };
    { let __zr_tmp_6 = 5; let __zr_tmp_7 = &mut (xs); if 0usize > __zr_tmp_7.len() { panic!("index out of bounds"); } __zr_tmp_7.insert(0usize, __zr_tmp_6);  };
    { let __zr_tmp_8 = 1usize; let __zr_tmp_9 = 7; let __zr_tmp_10 = &mut (xs); if __zr_tmp_8 > __zr_tmp_10.len() { panic!("index out of bounds"); } __zr_tmp_10.insert(__zr_tmp_8, __zr_tmp_9);  };
    let ultimo: i32 = { let __zr_tmp_11 = &mut (xs); __zr_tmp_11.pop().expect("arreglo vacío: usa tryPop()") };
    let primero: i32 = { let __zr_tmp_12 = &mut (xs); (if __zr_tmp_12.is_empty() { None } else { Some(__zr_tmp_12.remove(0)) }).expect("arreglo vacío: usa tryPopStart()") };
    let medio: i32 = { let __zr_tmp_13 = 1usize; let __zr_tmp_14 = &mut (xs); if __zr_tmp_13 >= __zr_tmp_14.len() { panic!("index out of bounds"); } __zr_tmp_14.remove(__zr_tmp_13) };
    {
        let __zr_tmp_15 = 8;
        let __zr_tmp_16 = (0) as usize;
        let _ = &((xs)[__zr_tmp_16]);
        (xs)[__zr_tmp_16] = __zr_tmp_15;
    }
    println!("{} {}", ((xs).len()), (xs).capacity());
    println!("{} {} {} {} {}", ultimo, primero, medio, (xs)[(0) as usize], (xs)[(1) as usize]);
}
