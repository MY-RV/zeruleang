#![forbid(unsafe_code)]
// Generado por zer desde pointer_offset.zr. No editar.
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
    let mut xs: [u16; 4] = [10u16, 20u16, 30u16, 40u16];
    let p: ::zrrt::pointer::Ptr<u16> = ::zrrt::pointer::Ptr::__zr_addr(&raw mut (xs)[(1) as usize]);
    {
        let fin: ::zrrt::pointer::Ptr<u16> = (p).__zr_add(3usize);
        let ultimo: ::zrrt::pointer::Ptr<u16> = (fin).__zr_sub(1usize);
        let primero: ::zrrt::pointer::Ptr<u16> = (p).__zr_sub(1usize);
        { let __zr_tmp_0 = (*(primero).__zr_borrow()) + 5u16; (ultimo).__zr_write(__zr_tmp_0); }
        println!("{} {} {}", (*(primero).__zr_borrow()), (*(p).__zr_borrow()), (*(ultimo).__zr_borrow()));
    };
    {
        let _mismo: ::zrrt::pointer::Ptr<u16> = (p).__zr_add(0usize);
    };
}
