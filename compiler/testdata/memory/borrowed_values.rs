#![forbid(unsafe_code)]
// Generado por zer desde borrowed_values.zr. No editar.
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
    n: i32,
    nombre: String,
}

fn editar(c: &Caja) {
    let mut otra: Caja = (*c).clone();
    otra.n += 1;
    let nombre: String = c.nombre.clone();
    println!("{} {} {}", otra.n, c.n, nombre);
}

fn leer(p: &(String, i32)) {
    let (s, n) = (*p).clone();
    let (_, m) = *(p);
    println!("{} {} {}", s, n, m);
}

fn primer(xs: &[String]) -> String {
    return ((xs)[(0) as usize]).clone();
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let xs: Vec<Caja> = vec![Caja { n: 1, nombre: String::from("uno") }];
    let x: Caja = (xs)[(0) as usize].clone();
    editar(&x);
    leer(&(("dos").to_string(), 2));
    println!("{}", primer(&(vec![String::from("tres")])));
}
