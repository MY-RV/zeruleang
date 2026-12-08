#![forbid(unsafe_code)]
// Generado por zer desde errors.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

#[derive(Clone, Debug)]
struct ZrError { msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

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
    println!("{}", ZrError { msg: ("directo").to_string() });
    let message: String = String::from("mensaje");
    let e: ZrError = ZrError { msg: (&message).to_string() };
    println!("{} {}", e, message);
    let copied: ZrError = (*(&e)).clone();
    println!("{}", copied);
    println!("{}", e);
    let mut optional: Option<ZrError> = None;
    println!("{}", (optional).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    optional = Some(ZrError { msg: ("opcional").to_string() });
    if (optional).is_some() {
        println!("{}", (optional).as_ref().unwrap());
    }
}
