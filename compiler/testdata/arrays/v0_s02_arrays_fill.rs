#![forbid(unsafe_code)]
// Generado por zer desde v0_s02_arrays_fill.zr. No editar.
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
struct Caja {
    values: Vec<i32>,
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut boxes: Vec<Caja> = { let __zr_tmp_0 = 2usize; let __zr_tmp_1 = Caja { values: vec![1] }; vec![__zr_tmp_1; __zr_tmp_0] };
    { let __zr_tmp_2 = (0) as usize; let _ = &((boxes)[__zr_tmp_2]); let __zr_tmp_3 = 2; let __zr_tmp_4 = &mut ((boxes)[__zr_tmp_2].values); __zr_tmp_4.push(__zr_tmp_3);  };
    println!("{} {}", (((boxes)[(0) as usize].values).len()), (((boxes)[(1) as usize].values).len()));
    let mut xs: Vec<i32> = vec![1, 2];
    { let __zr_tmp_5 = (&(xs)).to_vec(); let __zr_tmp_6 = &mut (xs); __zr_tmp_6.extend(__zr_tmp_5);  };
    println!("{} {} {}", ((xs).len()), (xs)[(2) as usize], (xs)[(3) as usize]);
    let fixed: Vec<i32> = ::std::vec::Vec::<i32>::with_capacity(4usize);
    println!("{}", (fixed).capacity() >= 4usize);
    println!("{}", (::std::vec::Vec::<i32>::with_capacity(4usize)).capacity() >= 4usize);
}
