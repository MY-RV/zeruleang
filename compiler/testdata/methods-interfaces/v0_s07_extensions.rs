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
use crate::model::User;

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut user: User = User { n: 2 };
    crate::ops_ext::ZrExtensionBump::bump(&mut (user));
    println!("{}", crate::ops_ext::ZrExtensionTake::take(user));
    let mut users: Vec<User> = vec![User { n: 3 }];
    crate::ops_ext::ZrExtensionClean::clean(&mut (users));
    println!("{}", crate::ops_ext::ZrExtensionCount::count(users));
    let mut n: i32 = 4;
    crate::ops_ext::ZrExtensionInc::inc(&mut (n));
    println!("{}", crate::ops_ext::ZrExtensionTakeNumber::takeNumber(n));
    let mut nums: Vec<i32> = vec![1, 1, 2, 2, 3];
    crate::ops_ext::ZrExtensionDedupe::dedupe(&mut (nums));
    println!("{}", ((nums).len()));
    crate::ops_ext::ZrExtensionEmpty::empty(&mut (nums));
    println!("{}", crate::ops_ext::ZrExtensionSize::size(nums));
}

mod model {

    #[derive(Clone, Copy)]
    pub(crate) struct User {
        pub(crate) n: i32,
    }
}

mod ops_ext {
    use crate::model::User;

    pub(crate) trait ZrExtensionBump {
        fn bump(&mut self);
    }
    impl ZrExtensionBump for User {
        fn bump(&mut self) {
            self.n += 1;
        }
    }

    pub(crate) trait ZrExtensionTake {
        fn take(self) -> i32;
    }
    impl ZrExtensionTake for User {
        fn take(self) -> i32 {
            return self.n;
        }
    }

    pub(crate) trait ZrExtensionClean {
        fn clean(&mut self);
    }
    impl ZrExtensionClean for Vec<User> {
        fn clean(&mut self) {
            { let __zr_tmp_0 = &mut (*(self)); __zr_tmp_0.clear();  };
        }
    }

    pub(crate) trait ZrExtensionCount {
        fn count(self) -> usize;
    }
    impl ZrExtensionCount for Vec<User> {
        fn count(self) -> usize {
            return ((self).len());
        }
    }

    pub(crate) trait ZrExtensionInc {
        fn inc(&mut self);
    }
    impl ZrExtensionInc for i32 {
        fn inc(&mut self) {
            (*self) += 1;
        }
    }

    pub(crate) trait ZrExtensionTakeNumber {
        fn takeNumber(self) -> i32;
    }
    impl ZrExtensionTakeNumber for i32 {
        fn takeNumber(self) -> i32 {
            return self;
        }
    }

    pub(crate) trait ZrExtensionEmpty<T: ::std::clone::Clone + 'static> {
        fn empty(&mut self);
    }
    impl<T: ::std::clone::Clone + 'static> ZrExtensionEmpty<T> for Vec<T> {
        fn empty(&mut self) {
            { let __zr_tmp_1 = &mut (*(self)); __zr_tmp_1.clear();  };
        }
    }

    pub(crate) trait ZrExtensionSize<T: ::std::clone::Clone + 'static> {
        fn size(self) -> usize;
    }
    impl<T: ::std::clone::Clone + 'static> ZrExtensionSize<T> for Vec<T> {
        fn size(self) -> usize {
            return ((self).len());
        }
    }

    pub(crate) trait ZrExtensionDedupe<T: ::std::clone::Clone + 'static + ::std::cmp::PartialEq> {
        fn dedupe(&mut self);
    }
    impl<T: ::std::clone::Clone + 'static + ::std::cmp::PartialEq> ZrExtensionDedupe<T> for Vec<T> {
        fn dedupe(&mut self) {
            let mut i: usize = 1usize;
            while i < ((self).len()) {
                if { let __zr_tmp_2 = &((self)[(i - 1usize) as usize]); let __zr_tmp_3 = &((self)[(i) as usize]); __zr_tmp_2 == __zr_tmp_3 } {
                    { let __zr_tmp_4 = i; let __zr_tmp_5 = &mut (*(self)); if __zr_tmp_4 >= __zr_tmp_5.len() { panic!("index out of bounds"); } __zr_tmp_5.remove(__zr_tmp_4) };
                } else {
                    i += 1usize;
                }
            }
        }
    }
}
