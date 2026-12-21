#![forbid(unsafe_code)]
// Generado por zer desde c_string.zr. No editar.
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

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut texto: [u8; 4] = [115u8, 117u8, 103u8, 0u8];
    let p: ::zrrt::pointer::Ptr<u8> = ::zrrt::pointer::Ptr::__zr_addr(&raw mut (texto)[(0) as usize]);
    {
        let n: usize = ::cbridge::call0((p).__zr_raw().cast());
        println!("{}", n);
        let fin: Option<::zrrt::pointer::Ptr<u8>> = ::std::ptr::NonNull::new((::cbridge::call1((p).__zr_raw().cast(), 120)).cast::<u8>()).map(|p| ::zrrt::pointer::Ptr::__zr_addr(p.as_ptr()));
        println!("{}", !(fin).is_some());
        let letra: Option<::zrrt::pointer::Ptr<u8>> = ::std::ptr::NonNull::new((::cbridge::call1((p).__zr_raw().cast(), 117)).cast::<u8>()).map(|p| ::zrrt::pointer::Ptr::__zr_addr(p.as_ptr()));
        if (letra).is_some() {
            println!("{}", (*((letra).as_ref().unwrap()).__zr_borrow()));
        }
    };
}
