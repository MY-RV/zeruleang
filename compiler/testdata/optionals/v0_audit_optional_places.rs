#![forbid(unsafe_code)]
// Generado por zer desde v0_audit_optional_places.zr. No editar.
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
struct Usuario {
    nombre: Option<String>,
}

fn mostrar(usuario: &Usuario, xs: &[Option<i32>]) {
    if (usuario.nombre).is_some() {
        println!("{}", format!("{}{}", ((usuario.nombre).as_deref().unwrap()).to_string(), ("!").to_string()));
    }
    if ((xs)[(0) as usize]).is_some() {
        println!("{}", ((xs)[(0) as usize]).unwrap() + 1);
    }
    if ((xs)[(1 - 1) as usize]).is_some() {
        println!("{}", ((xs)[(1 - 1) as usize]).unwrap() + 2);
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    mostrar(&(Usuario { nombre: Some(String::from("Sol")) }), &(vec![Some(3)]));
}
