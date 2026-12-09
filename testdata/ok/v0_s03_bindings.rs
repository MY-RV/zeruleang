#![forbid(unsafe_code)]
// Generado por zer desde v0_s03_bindings.zr. No editar.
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
struct Record {
    id: i32,
    count: Option<i32>,
    owner: Option<String>,
}

fn pair() -> (i32, bool) {
    return (7, false);
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut inferred: i32 = 1;
    let mut annotated: i32 = 2;
    inferred = 3;
    annotated += 4;
    let fixed: i32 = 8;
    let typed: i32 = 9;
    println!("{} {} {} {}", inferred, annotated, fixed, typed);
    let mut blank: Record = Record { id: 1, count: None, owner: None };
    let filled: Record = Record { id: 2, count: Some(0), owner: Some(String::from("")) };
    println!("{} {} {} [{}]", !(blank.count).is_some(), !(blank.owner).is_some(), (filled.count).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (filled.owner).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    blank.count = Some(5);
    println!("{} {}", blank.id, (blank.count).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (first, _status) = pair();
    let (second, _status) = pair();
    let _status: String = String::from("reinitialized");
    let (_, _) = pair();
    println!("{} {} {}", first, second, _status);
}
