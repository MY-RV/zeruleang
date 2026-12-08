#![forbid(unsafe_code)]
// Generado por zer desde optional_modes.zr. No editar.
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

#[derive(Clone)]
struct Job {
    name: String,
}

impl Job {
    fn optional(&self) -> (Option<Job>, Option<ZrError>) {
        return (Some((*self).clone()), None);
    }
}

fn inspect(j: &Option<Job>) {
    let local: Option<Job> = (*j).clone();
    if (local).is_some() {
        println!("{}", (local).as_ref().unwrap().name);
    }
}

fn exclusive(j: &mut Option<Job>) {
    println!("{}", (j).is_some());
}

fn keep(j: Option<Job>) -> Option<Job> {
    return j;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut j: Option<Job> = Some(Job { name: String::from("prestado") });
    inspect(&j);
    if (j).is_some() {
        inspect(&Some((*((j).as_ref().unwrap())).clone()));
        let (copy, err) = (j).as_ref().unwrap().optional();
        if (err).is_some() {
            return;
        }
        println!("{}", (copy).as_ref().unwrap().name);
        exclusive(&mut j);
        if (j).is_some() {
            let owned: Option<Job> = keep(Some((j).unwrap()));
            if (owned).is_some() {
                println!("{}", (owned).as_ref().unwrap().name);
            }
        }
    }
}
