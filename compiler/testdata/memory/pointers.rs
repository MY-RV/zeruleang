#![forbid(unsafe_code)]
// Generado por zer desde pointers.zr. No editar.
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

fn identidad<T: ::std::clone::Clone + 'static>(valor: T) -> T {
    return valor;
}

fn leer(p: ::zrrt::pointer::Ptr<i32>) -> i32 {
    return {
        '__zr_blk_0: {
            break '__zr_blk_0 (*(p).__zr_borrow());
        }
    };
}

fn copiar<T: ::std::clone::Clone + 'static>(p: ::zrrt::pointer::Ptr<T>) -> T {
    return {
        '__zr_blk_1: {
            break '__zr_blk_1 ((*(p).__zr_borrow())).clone();
        }
    };
}

fn escribir<T: ::std::clone::Clone + 'static>(p: ::zrrt::pointer::Ptr<T>, valor: T) {
    {
        { let __zr_tmp_2 = valor; (p).__zr_write(__zr_tmp_2); }
    };
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut x: i32 = 5;
    let mut p: ::zrrt::pointer::Ptr<i32> = ::zrrt::pointer::Ptr::__zr_addr(&raw mut x);
    println!("{}", leer((p).clone_ptr()));
    {
        { let __zr_tmp_3 = (*(p).__zr_borrow()) + 1; (p).__zr_write(__zr_tmp_3); }
        println!("{}", (*(p).__zr_borrow()));
        {
            let mut __zr_tmp_5 = (p).clone_ptr();
            let __zr_tmp_4 = 2;
            (*__zr_tmp_5.__zr_mut()) += __zr_tmp_4;
        }
    };
    {
        println!("{}", (*(p).__zr_borrow()));
    };
    let pp: ::zrrt::pointer::Ptr<::zrrt::pointer::Ptr<i32>> = ::zrrt::pointer::Ptr::__zr_addr(&raw mut p);
    {
        let r: ::zrrt::pointer::Ptr<i32> = __zr_concrete_18(((*(pp).__zr_borrow())).clone_ptr());
        println!("{}", (*(r).__zr_borrow()));
    };
    let mut nombre: String = String::from("antes");
    let q: ::zrrt::pointer::Ptr<String> = ::zrrt::pointer::Ptr::__zr_addr(&raw mut nombre);
    let antes: String = copiar::<String>((q).clone_ptr());
    escribir::<String>(q, String::from("después"));
    println!("{} {}", antes, nombre);
}

pub(crate) fn __zr_concrete_18(valor: ::zrrt::pointer::Ptr<i32>) -> ::zrrt::pointer::Ptr<i32> {
    return valor;
}
