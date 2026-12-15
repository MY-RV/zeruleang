#![forbid(unsafe_code)]
// Generado por zer desde struct_names.zr. No editar.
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
struct r#type {
    r#match: ::std::string::String,
    self_: i32,
}

#[derive(Clone)]
struct String {
    value: ::std::string::String,
}

impl r#type {
    fn new() -> r#type {
        return r#type { r#match: ::std::string::String::from("ok"), self_: 1 };
    }

    fn r#loop(&mut self) {
        self.self_ += 1;
    }

    fn r#match(&self) -> ::std::string::String {
        return self.r#match.clone();
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut t: r#type = r#type::new();
    t.r#loop();
    println!("{} {}", t.r#match(), t.self_);
    let s: String = String { value: ::std::string::String::from("text") };
    println!("{}", s.value);
}
