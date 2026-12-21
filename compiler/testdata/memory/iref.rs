#![forbid(unsafe_code)]
// Generado por zer desde iref.zr. No editar.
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
struct Datos {
    nombre: String,
    valores: Vec<i32>,
}

fn leer(i: &::zrrt::refs::IRef<Datos>) -> i32 {
    return ((*(i).__zr_get()).valores)[(1) as usize];
}

fn mostrar(d: &Datos) {
    println!("{}", d.nombre);
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let d: Datos = Datos { nombre: String::from("zerulean"), valores: vec![2, 7] };
    let i: ::zrrt::refs::IRef<Datos> = ::zrrt::refs::IRef::__zr_new(d);
    mostrar(&(*(i).__zr_get()));
    println!("{}", leer(&i));
    let datos = &((*(i).__zr_get()));
    println!("{}", (datos.valores)[(0) as usize]);
    let otro: ::zrrt::refs::IRef<Datos> = <::zrrt::refs::IRef<Datos> as ::std::clone::Clone>::clone(&(i));
    println!("{}", (*(otro).__zr_get()).nombre);
    let direccion: ::zrrt::pointer::Ptr<i32> = ::zrrt::pointer::Ptr::__zr_index(&((*(i).__zr_get()).valores), (0) as usize);
    {
        println!("{}", (*(direccion).__zr_borrow()));
    };
    let n: ::zrrt::refs::IRef<i64> = ::zrrt::refs::IRef::__zr_new(8i64);
    println!("{}", (*(n).__zr_get()));
}
