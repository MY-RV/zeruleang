#![forbid(unsafe_code)]
// Generado por zer desde optional_truth.zr. No editar.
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

fn choose(ok: bool) -> (Option<bool>, Option<ZrError>) {
    if ok {
        return (Some(false), None);
    }
    return (None, Some(ZrError { msg: ("falló").to_string() }));
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut b: Option<bool> = None;
    if (b).unwrap_or(false) {
        println!("incorrecto");
    } else {
        println!("nil: false");
    }
    b = Some(false);
    if (b).unwrap_or(false) {
        println!("incorrecto");
    } else {
        println!("false: false");
    }
    if (b).is_some() {
        println!("presente: {}", (b).unwrap());
    }
    b = Some(true);
    if (b).unwrap_or(false) {
        println!("true: true");
    }
    while (b).unwrap_or(false) {
        println!("vuelta");
        b = Some(false);
    }
    println!("{}", !((b).unwrap_or(false)));
    if (b).unwrap_or(false) || true {
        println!("or");
    }
    if (b).unwrap_or(false) && true {
        println!("incorrecto");
    }
    let values: Vec<Option<bool>> = vec![None, Some(false), Some(true)];
    for v in (&(values)).iter() {
        if (v).unwrap_or(false) {
            println!("sí");
        } else {
            println!("no");
        }
    }
    let zero: Option<i32> = Some(0);
    let empty: Option<String> = Some(String::from(""));
    if (zero).is_some() && (empty).is_some() {
        println!("0 y string presentes");
    }
    let (value, err) = choose(true);
    if (err).is_some() {
        return;
    }
    if (value).unwrap_or(false) {
        println!("incorrecto");
    } else {
        println!("valor false");
    }
}
