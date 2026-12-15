#![forbid(unsafe_code)]
// Generado por zer desde audit13_tuples.zr. No editar.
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
    par: (i32, String),
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let a: String = String::from("ana");
    let t: (i32, String) = (3, a);
    let b: String = String::from("bea");
    let c: Caja = Caja { par: (4, b) };
    let d: String = String::from("dia");
    let xs: Vec<(i32, String)> = vec![(5, d)];
    println!("{} {} {}", t.1, c.par.1, (xs)[(0) as usize].1);
    let punto: (i32, i32) = (3, 4);
    let (mut x, mut y) = punto;
    println!("{} {} {}", x, y, punto.0);
    (x, y) = (y, x);
    println!("{} {}", x, y);
    let (n, nombre) = t;
    println!("{} {} {}", n, nombre, t.0);
    let nested: ((i32, String), i32) = ((7, String::from("sol")), 8);
    let (i, palabra, j) = (nested.0.0, nested.0.1, nested.1);
    println!("{} {} {} {} {}", i, palabra, j, nested.0.0, nested.1);
}
