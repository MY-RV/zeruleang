#![forbid(unsafe_code)]
// Generado por zer desde callback_view_argument.zr. No editar.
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
struct Dato {
    nombre: String,
    n: i32,
}

fn leer(d: &Dato) -> i32 {
    return d.n;
}

fn devolver<'zr>(d: &'zr Dato) -> &'zr Dato {
    return d;
}

fn aplicar(f: &impl for<'zr_cb> Fn(&'zr_cb Dato) -> ::std::result::Result<&'zr_cb Dato, Dato>, d: &Dato) -> i32 {
    return leer((match &((f)(d)) { Ok(__zr_view_0) => *__zr_view_0, Err(__zr_owned_1) => __zr_owned_1 }));
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let d: Dato = Dato { nombre: String::from("a"), n: 7 };
    println!("{}", aplicar(&({ let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb Dato) -> ::std::result::Result<&'zr_cb Dato, Dato>> = ::std::boxed::Box::new(|__zr_arg_2: &Dato| ::std::result::Result::Ok((devolver)(__zr_arg_2))); __zr_callback }), &d));
    println!("{}", aplicar(&({ let __zr_callback: ::std::boxed::Box<dyn for<'zr_cb> Fn(&'zr_cb Dato) -> ::std::result::Result<&'zr_cb Dato, Dato> + '_> = ::std::boxed::Box::new(|x: &Dato| ::std::result::Result::Err(Dato { nombre: String::from("b"), n: x.n + 1 })); __zr_callback }), &d));
}
