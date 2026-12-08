#![forbid(unsafe_code)]
// Generado por zer desde numbers.zr. No editar.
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
    let a: i32 = 42;
    let b: i64 = 42i64;
    let c: u8 = 255u8;
    let d: f32 = 3.0f32;
    let e: i32 = 1_000_000;
    let f: f64 = 1f64;
    let g: i8 = -128i8;
    let mut n: i32 = 0;
    while n < 3 {
        n += 1;
    }
    println!("{} {} {} {} {} {} {} {}", a, b, c, d, e, f, g, n);
    println!("{} {} {} {}", 7 / 2, 7 % 2, 7.0 / 2.0, -(3 - 5));
}
