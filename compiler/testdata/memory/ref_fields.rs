#![forbid(unsafe_code)]
// Generado por zer desde ref_fields.zr. No editar.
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

#[derive(Clone, Copy)]
struct Usuario {
    n: i32,
}

impl Usuario {
    fn read(&self) -> i32 {
        return self.n;
    }

    fn own(&self) -> i32 {
        return self.n + 1;
    }
}

fn leer<T: ::std::clone::Clone + 'static>(p: &::zrrt::refs::RefLock<T>) {
    println!("lectura");
}

fn escribir(p: &::zrrt::refs::WriteLock<Usuario>) {
    println!("escritura");
}

fn usar(r: &::zrrt::refs::Ref<Usuario>) {
    leer::<Usuario>(&(*(r).__zr_read()));
    escribir(&(*(r).__zr_write()));
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let r: ::zrrt::refs::Ref<Usuario> = ::zrrt::refs::Ref::__zr_new(Usuario { n: 1 });
    let i: ::zrrt::refs::IRef<Usuario> = ::zrrt::refs::IRef::__zr_new(Usuario { n: 2 });
    let v: ::zrrt::refs::VRef<Usuario> = r.__zr_view();
    usar(&r);
    leer::<Usuario>(&(*(i).__zr_read()));
    leer::<Usuario>(&(*(v).__zr_read()));
    println!("{}", (*(i).__zr_get()).read());
    println!("{}", (*(i).__zr_get()).own());
}
