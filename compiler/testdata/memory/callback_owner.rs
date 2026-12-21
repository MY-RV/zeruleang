#![forbid(unsafe_code)]
// Generado por zer desde callback_owner.zr. No editar.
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

struct Unico {
    leer: ::std::boxed::Box<dyn Fn() -> i32>,
}

struct Dueno {
    f: ::std::boxed::Box<dyn crate::__zr_lending::Lend<(), Unico>>,
}

impl Dueno {
    fn __zr_call<'zr>(&'zr self) -> &'zr Unico {
        return (self.f).call(());
    }
}

fn mover(d: Dueno) {
    println!("{}", (d.__zr_call().leer)());
}

fn contador(v: String) -> ::std::boxed::Box<dyn crate::__zr_lending::LendMut<(), String>> {
    let mut n: i32 = 0;
    return {
        struct ZrEnv<C0, C1>(C0, C1);
        let __zr_lend_1: for<'env> fn(&'env mut ZrEnv<i32, String>, ()) -> &'env String = |__zr_env_0, (): ()| {
            __zr_env_0.0 += 1;
            println!("{}", __zr_env_0.0);
            return &(__zr_env_0.1);
        };
        ::std::boxed::Box::new(crate::__zr_lending::Stored { env: ZrEnv(n, v), f: __zr_lend_1 }) as ::std::boxed::Box<dyn crate::__zr_lending::LendMut<(), String>>
    };
}

fn elegir(a: String, b: String) -> ::std::boxed::Box<dyn crate::__zr_lending::Lend<(bool,), String>> {
    return {
        struct ZrEnv2<C0, C1>(C0, C1);
        let __zr_lend_3: for<'env> fn(&'env ZrEnv2<String, String>, (bool,)) -> &'env String = |__zr_env_2, (primero,): (bool,)| {
            if primero {
                return &(__zr_env_2.0);
            }
            return &(__zr_env_2.1);
        };
        ::std::boxed::Box::new(crate::__zr_lending::Stored { env: ZrEnv2(a, b), f: __zr_lend_3 }) as ::std::boxed::Box<dyn crate::__zr_lending::Lend<(bool,), String>>
    };
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let dato: Unico = Unico { leer: ::std::boxed::Box::new(move || 7) };
    let d: Dueno = Dueno { f: {
        struct ZrEnv3<C0>(C0);
        let __zr_lend_5: for<'env> fn(&'env ZrEnv3<Unico>, ()) -> &'env Unico = |__zr_env_4, (): ()| &(__zr_env_4.0);
        ::std::boxed::Box::new(crate::__zr_lending::Stored { env: ZrEnv3(dato), f: __zr_lend_5 }) as ::std::boxed::Box<dyn crate::__zr_lending::Lend<(), Unico>>
    } };
    let a = (d.f).call(());
    let b = d.__zr_call();
    println!("{}", (a.leer)() + (b.leer)());
    mover(d);
    let mut f: ::std::boxed::Box<dyn crate::__zr_lending::LendMut<(), String> + '_> = contador(String::from("lectura"));
    let primera = ((f).call(())).as_str();
    println!("{}", primera);
    let segunda = ((f).call(())).as_str();
    println!("{}", segunda);
    let g: ::std::boxed::Box<dyn crate::__zr_lending::Lend<(bool,), String> + '_> = elegir(String::from("uno"), String::from("dos"));
    let izquierda = ((g).call((true,))).as_str();
    let derecha = ((g).call((false,))).as_str();
    println!("{}/{}", izquierda, derecha);
}
