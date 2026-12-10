#![forbid(unsafe_code)]
// Generado por zer desde arrows_capabilities.zr. No editar.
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

struct Counter {
    next: ::std::boxed::Box<dyn FnMut() -> i32>,
}

fn make() -> ::std::boxed::Box<dyn FnMut() -> i32> {
    let mut n: i32 = 0;
    return ::std::boxed::Box::new(move || {
        n += 1;
        return n;
    });
}

fn consume() -> ::std::boxed::Box<dyn FnOnce() -> String> {
    let content: String = String::from("once");
    return ::std::boxed::Box::new(move || content);
}

fn nested() -> ::std::boxed::Box<dyn FnOnce() -> ::std::boxed::Box<dyn Fn() -> String>> {
    let content: String = String::from("nested");
    return ::std::boxed::Box::new(move || ::std::boxed::Box::new(move || format!("{}", content)));
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut c: Counter = Counter { next: make() };
    println!("{}", (c.next)());
    println!("{}", (c.next)());
    let f: ::std::boxed::Box<dyn FnOnce() -> String + '_> = consume();
    println!("{}", (f)());
    let outer: ::std::boxed::Box<dyn FnOnce() -> ::std::boxed::Box<dyn Fn() -> String> + '_> = nested();
    let inner: ::std::boxed::Box<dyn Fn() -> String + '_> = (outer)();
    println!("{}", (inner)());
    let group: ::std::boxed::Box<dyn Fn() -> (i32,) + '_> = ::std::boxed::Box::new(|| (1,));
    let (__zr_group_6,) = (group)();
    println!("{}", __zr_group_6);
}
