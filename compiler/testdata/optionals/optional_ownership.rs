#![forbid(unsafe_code)]
// Generado por zer desde optional_ownership.zr. No editar.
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

fn echo(s: &str) {
    println!("{}", s);
}

fn show(s: &Option<String>) {
    println!("{}", (s).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}

fn showError(e: &ZrError) {
    println!("{}", e);
}

fn copyOptional<'zr>(s: &'zr Option<String>) -> &'zr Option<String> {
    return s;
}

fn copyError(e: &ZrError) -> ZrError {
    return (*e).clone();
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    println!("{}", owned());
    let s: Option<String> = Some(String::from("hola"));
    println!("{}", (s).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (s).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    show(&s);
    show(&Some(("literal").to_string()));
    show(&None);
    let content: String = String::from("prestado");
    show(&Some((&content).to_string()));
    println!("{}", content);
    let built: ZrError = ZrError { msg: (&content).to_string() };
    println!("{} {}", built, content);
    if (s).is_some() {
        echo((s).as_deref().unwrap());
        echo((s).as_deref().unwrap());
        println!("{} {}", (s).as_deref().unwrap(), (s).as_deref().unwrap());
        let t: String = ((s).as_deref().unwrap()).to_string();
        println!("{}", t);
        println!("{}", (s).as_deref().unwrap());
    }
    let cloned: Option<String> = (*(&s)).clone();
    println!("{}", (cloned).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (s).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (copyOptional(&s)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (s).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let e: Option<ZrError> = Some(ZrError { msg: ("falló").to_string() });
    println!("{}", (e).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (e).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    if (e).is_some() {
        showError((e).as_ref().unwrap());
        let ec: ZrError = (*((e).as_ref().unwrap())).clone();
        showError(&ec);
        println!("{}", copyError((e).as_ref().unwrap()));
        println!("{}", (e).as_ref().unwrap());
    }
}

fn owned() -> String {
    let s: Option<String> = Some(String::from("mío"));
    if !(s).is_some() {
        return String::from("vacío");
    }
    return (s).unwrap();
}
