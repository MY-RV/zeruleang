#![forbid(unsafe_code)]
// Generado por zer desde struct_params.zr. No editar.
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
struct Job {
    name: String,
    id: i32,
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut j: Job = Job { name: String::from("a"), id: 1 };
    inspect(&j);
    edit(&mut j);
    forward(&mut j);
    let saved: Job = duplicate(&j);
    take(saved);
    take(j.clone());
    println!("{}", j.name);
    let content: String = String::from("owned");
    textTake(content);
    textTake(String::from("literal"));
    number(&mut (3));
    let returned: Job = make();
    println!("{}", returned.name);
    relay("view");
}

fn inspect(j: &Job) {
    println!("{}", j.name);
}

fn edit(j: &mut Job) {
    j.id += 1;
    j.name += "b";
}

fn forward(j: &mut Job) {
    inspect(&*j);
    edit(&mut *j);
}

fn duplicate(j: &Job) -> Job {
    return (*j).clone();
}

fn take(mut j: Job) {
    j.id += 1;
    println!("{} {}", j.id, j.name);
}

fn textTake(s: String) {
    println!("{}", s);
}

fn number(n: &mut i32) {
    println!("{}", (*n));
}

fn make() -> Job {
    let j: Job = Job { name: String::from("returned"), id: 7 };
    return j;
}

fn relay(s: &str) {
    textTake(s.to_string());
    println!("{}", s);
}
