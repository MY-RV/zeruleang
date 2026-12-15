#![forbid(unsafe_code)]
// Generado por zer desde optional_flow.zr. No editar.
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
    let x: Option<i32> = Some(4);
    if (x).is_some() && (x).unwrap() > 0 {
        println!("{}", (x).unwrap() + 1);
    }
    if !(x).is_some() || (x).unwrap() > 0 {
        println!("válido");
    }
    if !(x).is_some() {
        return;
    }
    println!("{}", (x).unwrap() + 2);
    loop {
        let y: Option<i32> = Some(8);
        if !(y).is_some() {
            break;
        }
        println!("{}", (y).unwrap() + 1);
        break;
    }
    for i in 0..2 {
        let z: Option<i32> = Some(2);
        if !(z).is_some() {
            continue;
        }
        println!("{}", (z).unwrap() * 2);
    }
    let mut w: Option<i32> = Some(3);
    while (w).is_some() {
        println!("{}", (w).unwrap() + 1);
        w = None;
    }
    let a: Option<i32> = None;
    if (a).is_some() {
        println!("{}", (a).unwrap() + 1);
    } else if (x).is_some() {
        println!("{}", (x).unwrap() + 3);
    }
    if !!(x).is_some() {
        println!("{}", (x).unwrap() + 4);
    }
}
