#![forbid(unsafe_code)]
// Generado por zer desde optional_chains.zr. No editar.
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
struct Address {
    city: Option<String>,
}

#[derive(Clone)]
struct User {
    address: Option<Address>,
    name: String,
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let empty: Option<User> = None;
    let missing: Option<String> = ((empty).as_ref().and_then(|__zr_tmp_1| (__zr_tmp_1.address).clone())).as_ref().and_then(|__zr_tmp_0| (__zr_tmp_0.city).clone());
    println!("{}", (missing).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let user: Option<User> = Some(User { address: Some(Address { city: Some(String::from("Quito")) }), name: String::from("Ana") });
    let city: Option<String> = ((user).as_ref().and_then(|__zr_tmp_3| (__zr_tmp_3.address).clone())).as_ref().and_then(|__zr_tmp_2| (__zr_tmp_2.city).clone());
    let name: Option<String> = (user).as_ref().map(|__zr_tmp_4| (__zr_tmp_4.name).clone());
    println!("{}, {}", (city).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (name).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    if (user).is_some() {
        println!("{}", ((user).as_ref().map(|__zr_tmp_5| (__zr_tmp_5.name).clone())).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    }
    if (user).is_some() {
        println!("{}", (user).as_ref().unwrap().name);
    }
}
