#![forbid(unsafe_code)]
// Generado por zer desde volatile.zr. No editar.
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
struct Estado {
    activo: bool,
    marcas: [char; 2],
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut n: u32 = 3u32;
    let mut p: ::zrrt::pointer::Ptr<u32> = ::zrrt::pointer::Ptr::__zr_addr(&raw mut n);
    let mut actual: Estado = Estado { activo: false, marcas: ['\u{78}', '\u{79}'] };
    let registro: ::zrrt::pointer::Ptr<Estado> = ::zrrt::pointer::Ptr::__zr_addr(&raw mut actual);
    let mut otro: u32 = 42u32;
    let destino: ::zrrt::pointer::Ptr<u32> = ::zrrt::pointer::Ptr::__zr_addr(&raw mut otro);
    let pp: ::zrrt::pointer::Ptr<::zrrt::pointer::Ptr<u32>> = ::zrrt::pointer::Ptr::__zr_addr(&raw mut p);
    {
        (p).__zr_write_volatile((p).__zr_read_volatile() + 4u32);
        println!("{}", (p).__zr_read_volatile());
        (registro).__zr_write_volatile(Estado { activo: true, marcas: ['\u{61}', '\u{f1}'] });
        let leido: Estado = (registro).__zr_read_volatile();
        println!("{} {}", leido.activo, (leido.marcas)[(1) as usize]);
        (pp).__zr_write_volatile(destino);
        let copia: ::zrrt::pointer::Ptr<u32> = (pp).__zr_read_volatile();
        println!("{}", (*(copia).__zr_borrow()));
    };
}
