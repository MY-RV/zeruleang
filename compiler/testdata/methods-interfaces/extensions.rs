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
use crate::model::Item;

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let x: Item = Item { n: 5 };
    println!("{}", crate::ops_ext::ZrExtensionShout::shout(&(String::from("hola"))));
    let n: i32 = 8;
    println!("{}", crate::ops_ext::ZrExtensionClamp::clamp(&(n), 2, 9));
    println!("{}", crate::ops_ext::ZrExtensionDescribe::describe(&(x)));
    println!("{}", x.describe());
}

mod model {

    #[derive(Clone, Copy)]
    pub(crate) struct Item {
        pub(crate) n: i32,
    }

    impl Item {
        pub(crate) fn describe(&self) -> String {
            return format!("item:{}", self.n);
        }
    }
}

mod ops_ext {
    use crate::model::Item;

    pub(crate) trait ZrExtensionShout {
        fn shout(&self) -> String;
    }
    impl ZrExtensionShout for String {
        fn shout(&self) -> String {
            return format!("{}!", self);
        }
    }

    pub(crate) trait ZrExtensionClamp {
        fn clamp(&self, min: i32, max: i32) -> i32;
    }
    impl ZrExtensionClamp for i32 {
        fn clamp(&self, min: i32, max: i32) -> i32 {
            return min * 100 + max;
        }
    }

    pub(crate) trait ZrExtensionDescribe {
        fn describe(&self) -> String;
    }
    impl ZrExtensionDescribe for Item {
        fn describe(&self) -> String {
            return format!("extension:{}", self.n);
        }
    }
}
