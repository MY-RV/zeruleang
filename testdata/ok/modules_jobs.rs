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
use crate::jobs::Job as Work;
use crate::util_text::greet as hello;
use crate::util_text::twice as double;

#[derive(Clone, Copy)]
struct Job {
    id: i32,
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let j: Work = Work::new("x");
    println!("{}", hello(&j.name));
    println!("{}", j.id);
    println!("{}", j.describe());
    println!("{}", double(3));
    let own: Job = Job { id: 99 };
    println!("{}", own.id);
}

mod jobs {

    #[derive(Clone)]
    pub(crate) struct Job {
        pub(crate) name: String,
        pub(crate) id: i32,
        secret: i32,
        local: i32,
    }

    impl Job {
        pub(crate) fn new(name: &str) -> Job {
            return Job { name: name.to_string(), id: nextId(), secret: 8, local: 9 };
        }

        pub(crate) fn describe(&self) -> String {
            return format!("{}:{}", self.secretValue(), self.local);
        }

        fn secretValue(&self) -> i32 {
            return self.secret;
        }
    }

    fn nextId() -> i32 {
        return 7;
    }
}

mod util_text {
    use crate::detail_math_v2::factor;

    pub fn greet(name: &str) -> String {
        return format!("hola {}", name);
    }

    pub(crate) fn twice(n: i32) -> i32 {
        return n * factor();
    }
}

mod detail_math_v2 {

    pub(crate) fn factor() -> i32 {
        return 2;
    }
}
