#![forbid(unsafe_code)]
// Generado por zer desde c11_box_recursiva.zr. No editar.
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

mod __zr_lending {
    pub(crate) struct Stored<E, F> { pub env: E, pub f: F }
    pub(crate) trait Lend<A, R> {
        fn call(&self, args: A) -> &R;
    }
    impl<E, A, R, F: Fn(&E, A) -> &R> Lend<A, R> for Stored<E, F> {
        fn call(&self, args: A) -> &R { (self.f)(&self.env, args) }
    }
    pub(crate) trait LendMut<A, R> {
        fn call(&mut self, args: A) -> &R;
    }
    impl<E, A, R, F: Fn(&mut E, A) -> &R> LendMut<A, R> for Stored<E, F> {
        fn call(&mut self, args: A) -> &R { (self.f)(&mut self.env, args) }
    }
}

struct Nodo {
    valor: i32,
    next: Option<crate::r#box::Box<Nodo>>,
}

fn sumar(n: &Nodo) -> i32 {
    if !(n.next).is_some() {
        return n.valor;
    }
    return n.valor + sumar(&(n.next).as_ref().unwrap().__zr_call());
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let lista: Nodo = Nodo { valor: 1, next: Some(crate::r#box::Box::<Nodo>::new(Nodo { valor: 2, next: None })) };
    println!("{}", sumar(&lista));
}

mod r#box {

    pub struct Box<T: 'static> {
        leer: ::std::boxed::Box<dyn crate::__zr_lending::Lend<(), T>>,
    }

    impl<T: 'static> Box<T> {
        pub fn new(valor: T) -> Box<T> {
            return Box::<T> { leer: {
                struct ZrEnv<C0>(C0);
                let __zr_lend_1: for<'env> fn(&'env ZrEnv<T>, ()) -> &'env T = |__zr_env_0, (): ()| &(__zr_env_0.0);
                ::std::boxed::Box::new(crate::__zr_lending::Stored { env: ZrEnv(valor), f: __zr_lend_1 }) as ::std::boxed::Box<dyn crate::__zr_lending::Lend<(), T>>
            } };
        }

        pub fn __zr_call<'zr>(&'zr self) -> &'zr T {
            return (self.leer).call(());
        }
    }
}
