#![forbid(unsafe_code)]
// Generado por zer desde v0_s05_empty_views.zr. No editar.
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

fn head<'zr>(values: &'zr [i32]) -> &'zr [i32] {
    return &(values)[..(0) as usize];
}

fn letter<'zr>(value: &'zr str) -> &'zr str {
    return &(value)[..(2) as usize];
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let values: Vec<i32> = vec![1, 2];
    let empty = head(&(values));
    let end = &(&(values))[(2) as usize..];
    let all = &(&(values))[..];
    println!("{} {} {} {}", ((empty).len()), ((end).len()), ((all).len()), (all)[(1) as usize]);
    let source: String = String::from("é!");
    let first = letter(&source);
    let blank = &(&source)[(2) as usize..(2) as usize];
    let tail = &(&source)[(2) as usize..];
    println!("{} {} [{}] {}", first, (first).len(), blank, tail);
}
