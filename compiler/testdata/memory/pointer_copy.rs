#![forbid(unsafe_code)]
// Generado por zer desde pointer_copy.zr. No editar.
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
    let mut xs: Vec<i32> = vec![1, 2, 3, 4, 5];
    let mut ys: [i32; 3] = [0, 0, 0];
    let p: ::zrrt::pointer::Ptr<i32> = ::zrrt::pointer::Ptr::__zr_index_mut((0) as usize, &mut (xs));
    let q: ::zrrt::pointer::Ptr<i32> = ::zrrt::pointer::Ptr::__zr_addr(&raw mut (ys)[(0) as usize]);
    {
        let segundo: ::zrrt::pointer::Ptr<i32> = (p).__zr_add(1usize);
        (p).__zr_copy_to(&segundo, 4usize);
        println!("{} {} {} {} {}", (xs)[(0) as usize], (xs)[(1) as usize], (xs)[(2) as usize], (xs)[(3) as usize], (xs)[(4) as usize]);
        (segundo).__zr_copy_to(&p, 4usize);
        println!("{} {} {} {} {}", (xs)[(0) as usize], (xs)[(1) as usize], (xs)[(2) as usize], (xs)[(3) as usize], (xs)[(4) as usize]);
        (segundo).__zr_copy_to_non_overlapping(&q, 3usize);
        (p).__zr_copy_to(&q, 0usize);
        (q).__zr_copy_to_non_overlapping(&q, 0usize);
    };
    println!("{} {} {}", (ys)[(0) as usize], (ys)[(1) as usize], (ys)[(2) as usize]);
}
