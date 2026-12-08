#![forbid(unsafe_code)]
// Generado por zer desde arrays.zr. No editar.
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

fn sum(xs: &[i32]) -> i32 {
    let mut total: i32 = 0;
    for v in (xs).iter() {
        total += (*v);
    }
    return total;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut xs: Vec<i32> = vec![1, 2, 3];
    let mut names: Vec<String> = vec![];
    { let __zr_tmp_0 = String::from("ana"); (names).push(__zr_tmp_0); };
    {
        let __zr_tmp_1 = 10;
        let __zr_tmp_2 = (0) as usize;
        let _ = &((xs)[__zr_tmp_2]);
        (xs)[__zr_tmp_2] = __zr_tmp_1;
    }
    {
        let __zr_tmp_4 = (1) as usize;
        let _ = &((xs)[__zr_tmp_4]);
        let __zr_tmp_3 = 5;
        (xs)[__zr_tmp_4] += __zr_tmp_3;
    }
    for (i, v) in (&(xs)).iter().enumerate() {
        let i: i32 = i as i32;
        println!("{}: {}", i, (*v));
    }
    println!("{} {}", sum(&(xs)), ((xs).len() as i32));
    for i in 0..((xs).len() as i32) {
        println!("{}", (xs)[(i) as usize]);
    }
    println!("{}", ((names)[(0) as usize]).as_str());
}
