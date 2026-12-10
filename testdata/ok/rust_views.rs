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
use semver::Prerelease;
use semver::Version;
use semver::VersionReq;

fn view<'zr>(p: &'zr semver::Prerelease) -> &'zr str {
    return p.as_str();
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let (mut p, err) = match semver::Prerelease::new("alpha") { Ok(value) => (Some(value), None), Err(error) => (None, Some(ZrError { msg: error.to_string() })) };
    if (err).is_some() {
        return;
    }
    let (q, other) = match semver::Prerelease::new("beta") { Ok(value) => (Some(value), None), Err(error) => (None, Some(ZrError { msg: error.to_string() })) };
    if (other).is_some() {
        return;
    }
    let mut content = (p).as_ref().unwrap().as_str();
    let copied: String = (content).to_owned();
    println!("{}", content);
    content = (q).as_ref().unwrap().as_str();
    p = None;
    println!("{}", content);
    println!("{}", view((q).as_ref().unwrap()));
    println!("{}", copied);
    let any: semver::VersionReq = semver::VersionReq::STAR;
    let version: semver::Version = semver::Version::new(1u64, 0u64, 0u64);
    println!("{}", any.matches(&(version)));
    let empty: semver::Prerelease = semver::Prerelease::EMPTY;
    println!("{}", empty.is_empty());
}
