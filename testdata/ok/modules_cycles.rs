#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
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
use crate::left_2::left;

pub(crate) fn base() -> i32 {
    return 10;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    println!("{}", left(3));
}

mod left_2 {
    use crate::right_2::right;
    use crate::base;

    pub(crate) fn left(n: i32) -> i32 {
        if n == 0 {
            return base();
        }
        return right(n - 1) + 1;
    }
}

mod right_2 {
    use crate::left_2::left;

    pub(crate) fn right(n: i32) -> i32 {
        if n == 0 {
            return 10;
        }
        return left(n - 1) + 1;
    }
}
