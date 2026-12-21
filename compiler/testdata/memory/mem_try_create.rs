#![forbid(unsafe_code)]
// Generado por zer desde mem_try_create.zr. No editar.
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
    texto: String,
}

impl Dato {
    fn __zr_dispose(&self) {
        println!("suelta {}", self.texto);
    }
}

impl ::std::ops::Drop for Dato {
    fn drop(&mut self) { self.__zr_dispose(); }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut dato: Option<::zrrt::owner::Owned<Dato>> = (::zrrt::System).try_create(Dato { texto: String::from("uno") });
    if (dato).is_some() {
        let p: ::zrrt::pointer::Ptr<Dato> = ((dato).as_ref().unwrap()).ptr();
        {
            println!("{}", (*(p).__zr_borrow()).texto);
        };
        ::std::mem::drop((dato).unwrap());
    }
    let segundo: Option<::zrrt::owner::Owned<Dato>> = (::zrrt::System).try_create(Dato { texto: String::from("dos") });
    match segundo { Some(__zr_optional_5) => ::std::mem::drop(__zr_optional_5), None => () };
    let ultimo: Option<::zrrt::owner::Owned<Dato>> = (::zrrt::System).try_create(Dato { texto: String::from("tres") });
    println!("fin");
}

mod zr_memory {
    pub(crate) use ::zrrt::owner::Memory;
    pub(crate) use ::zrrt::System as SystemMem;
    pub(crate) use ::zrrt::owner::Arena as ArenaMem;
}
