#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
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
use semver::Version as V;
use semver::VersionReq;

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let (v, err) = match semver::Version::parse("1.2.3") { Ok(value) => (Some(value), None), Err(error) => (None, Some(ZrError { msg: error.to_string() })) };
    if (err).is_some() {
        println!("{}", (err).as_ref().unwrap());
        return;
    }
    let next: semver::Version = semver::Version::new(2u64, 0u64, 0u64);
    println!("{}", (v).as_ref().unwrap());
    println!("{}", ((v).as_ref().unwrap() < &next));
    println!("{}", (v).as_ref().unwrap().major);
    let (req, reqErr) = match semver::VersionReq::parse("^1.0") { Ok(value) => (Some(value), None), Err(error) => (None, Some(ZrError { msg: error.to_string() })) };
    if (reqErr).is_some() {
        return;
    }
    println!("{}", (req).as_ref().unwrap().matches(&((v).as_ref().unwrap())));
    println!("{}", (req).as_ref().unwrap().matches(&((v).as_ref().unwrap())));
    let (invalid, failure) = match semver::Version::parse("bad") { Ok(value) => (Some(value), None), Err(error) => (None, Some(ZrError { msg: error.to_string() })) };
    if !(invalid).is_some() {
        println!("{}", (failure).as_ref().unwrap());
    }
}
