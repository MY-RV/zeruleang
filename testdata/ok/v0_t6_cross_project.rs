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
use crate::lib_lib::A;
use crate::lib_lib::read;

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let a: A = A::new();
    println!("{}", crate::lib_ops::ZrExtensionTwice::twice(&(read(&a))));
}

mod lib_lib {
    use crate::lib_detail::seed;

    #[derive(Clone, Copy)]
    pub struct A {
        n: i32,
    }

    impl A {
        pub fn new() -> A {
            return A { n: seed() };
        }

        fn f(&self) -> i32 {
            return self.n;
        }
    }

    pub fn read(a: &A) -> i32 {
        return a.f();
    }
}

mod lib_detail {

    pub(crate) fn seed() -> i32 {
        return 4;
    }
}

mod lib_ops {

    pub(crate) trait ZrExtensionTwice {
        fn twice(&self) -> i32;
    }
    impl ZrExtensionTwice for i32 {
        fn twice(&self) -> i32 {
            return (*self) * 2;
        }
    }
}
