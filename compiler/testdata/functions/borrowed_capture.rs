#![forbid(unsafe_code)]
// Generado por zer desde borrowed_capture.zr. No editar.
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

struct Caja<T: 'static> {
    f: ::std::boxed::Box<dyn crate::__zr_lending::Lend<(), T>>,
}

#[derive(Clone)]
struct Dato {
    nombre: String,
}

struct Unico {
    leer: ::std::boxed::Box<dyn Fn() -> i32>,
}

#[derive(Clone)]
struct Par {
    uno: String,
    dos: String,
}

impl<T: 'static> Caja<T> {
    fn __zr_call<'zr>(&'zr self) -> &'zr T {
        return (self.f).call(());
    }

    fn new(v: T) -> Caja<T> {
        return Caja::<T> { f: {
            struct ZrEnv<C0>(C0);
            let __zr_lend_1: for<'env> fn(&'env ZrEnv<T>, ()) -> &'env T = |__zr_env_0, (): ()| &(__zr_env_0.0);
            ::std::boxed::Box::new(crate::__zr_lending::Stored { env: ZrEnv(v), f: __zr_lend_1 }) as ::std::boxed::Box<dyn crate::__zr_lending::Lend<(), T>>
        } };
    }
}

fn guardar(v: Dato) -> ::std::boxed::Box<dyn crate::__zr_lending::Lend<(), Dato>> {
    return {
        struct ZrEnv2<C0>(C0);
        let __zr_lend_3: for<'env> fn(&'env ZrEnv2<Dato>, ()) -> &'env Dato = |__zr_env_2, (): ()| &(__zr_env_2.0);
        ::std::boxed::Box::new(crate::__zr_lending::Stored { env: ZrEnv2(v), f: __zr_lend_3 }) as ::std::boxed::Box<dyn crate::__zr_lending::Lend<(), Dato>>
    };
}

fn entregar(v: Dato) -> ::std::boxed::Box<dyn FnOnce() -> Dato> {
    return ::std::boxed::Box::new(move || v);
}

fn identidad<'zr, T: ::std::clone::Clone + 'static>(v: &'zr T) -> &'zr T {
    return v;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let caja: Caja<Dato> = Caja::<Dato>::new(Dato { nombre: String::from("caja") });
    let a = caja.__zr_call();
    let b = caja.__zr_call();
    println!("{}/{}", a.nombre, b.nombre);
    let unica: Caja<Unico> = Caja::<Unico>::new(Unico { leer: ::std::boxed::Box::new(move || 8) });
    let primera = unica.__zr_call();
    let segunda = unica.__zr_call();
    println!("{}", (primera.leer)() + (segunda.leer)());
    let leer: ::std::boxed::Box<dyn crate::__zr_lending::Lend<(), Dato> + '_> = guardar(Dato { nombre: String::from("guardado") });
    let nombre = &(leer).call(()).nombre;
    println!("{}", nombre);
    println!("{}", (leer).call(()).nombre);
    let crear: ::std::boxed::Box<dyn Fn() -> Dato + '_> = ::std::boxed::Box::new(|| Dato { nombre: String::from("nuevo") });
    println!("{}", (crear)().nombre);
    let par: Par = Par { uno: String::from("primero"), dos: String::from("segundo") };
    let parte: ::std::boxed::Box<dyn crate::__zr_lending::Lend<(), String> + '_> = {
        struct ZrEnv3<C0>(C0);
        let __zr_lend_5: for<'env> fn(&'env ZrEnv3<String>, ()) -> &'env String = |__zr_env_4, (): ()| &(__zr_env_4.0);
        ::std::boxed::Box::new(crate::__zr_lending::Stored { env: ZrEnv3(par.uno), f: __zr_lend_5 }) as ::std::boxed::Box<dyn crate::__zr_lending::Lend<(), String>>
    };
    println!("{}/{}/{}", ((parte).call(())).as_str(), par.dos, ((parte).call(())).as_str());
    let palabra: Caja<String> = Caja::<String>::new(String::from("texto"));
    println!("{}/{}", (identidad::<String>((palabra.f).call(()))).as_str(), (palabra.__zr_call()).as_str());
    let numero: Caja<i32> = Caja::<i32>::new(12);
    println!("{}", (*((numero.f).call(()))) + (*(numero.__zr_call())));
    let tomar: ::std::boxed::Box<dyn FnOnce() -> Dato + '_> = entregar(Dato { nombre: String::from("entregado") });
    let propio: Dato = (tomar)();
    println!("{}", propio.nombre);
}

pub(crate) fn __zr_concrete_5<'zr>(v: &'zr str) -> &'zr str {
    return v;
}
