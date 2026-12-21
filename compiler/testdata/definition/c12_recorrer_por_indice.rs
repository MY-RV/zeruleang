#![forbid(unsafe_code)]
// Generado por zer desde c12_recorrer_por_indice.zr. No editar.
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
    let mut xs: Vec<i32> = vec![1, 2, 3];
    let mut i: usize = 0usize;
    while i < ((xs).len()) {
        {
            let __zr_tmp_1 = (i) as usize;
            let _ = &((xs)[__zr_tmp_1]);
            let __zr_tmp_0 = 1;
            (xs)[__zr_tmp_1] += __zr_tmp_0;
        }
        if (xs)[(i) as usize] < 3 {
            { let __zr_tmp_2 = 10; let __zr_tmp_3 = &mut (xs); __zr_tmp_3.push(__zr_tmp_2);  };
        }
        i += 1usize;
    }
    println!("{} {} {} {} {}", ((xs).len()), (xs)[(0) as usize], (xs)[(1) as usize], (xs)[(2) as usize], (xs)[(3) as usize]);
}
