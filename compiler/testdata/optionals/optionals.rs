#![forbid(unsafe_code)]
// Generado por zer desde optionals.zr. No editar.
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

fn take(x: &Option<i32>) {
    println!("{}", (x).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}

fn empty() -> Option<String> {
    return None;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut n: Option<i32> = None;
    println!("{}", (n).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    n = Some(0);
    if (n).is_some() {
        println!("{}", (n).unwrap() + 1);
    }
    let s: Option<String> = Some(String::from(""));
    if (s).is_some() {
        println!("string presente");
    }
    let b: Option<bool> = Some(false);
    if (b).unwrap_or(false) {
        println!("bool presente");
    }
    take(&None);
    take(&Some(7));
    println!("{}", (empty()).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let wide: Option<i64> = Some(8i64);
    let decimal: Option<f32> = Some(2f32);
    if (wide).is_some() && (decimal).is_some() {
        println!("{} {}", (wide).unwrap(), (decimal).unwrap());
    }
    println!("{}", !(n).is_some());
    println!("{}", (n).is_some());
}
