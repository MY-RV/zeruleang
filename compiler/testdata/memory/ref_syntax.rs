#![forbid(unsafe_code)]
// Generado por zer desde ref_syntax.zr. No editar.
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
struct Contador {
    n: i32,
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let x: Contador = Contador { n: 0 };
    let a: ::zrrt::refs::Ref<Contador> = ::zrrt::refs::Ref::__zr_new(x);
    let b: ::zrrt::refs::Ref<Contador> = <::zrrt::refs::Ref<Contador> as ::std::clone::Clone>::clone(&(a));
    let c: ::zrrt::refs::Ref<Contador> = <::zrrt::refs::Ref<Contador> as ::std::clone::Clone>::clone(&(b));
    '__zr_acquire_0: {
        let __zr_port_2 = &(a);
        let __zr_port_2 = __zr_port_2.__zr_write();
        let __zr_permit_3 = match __zr_port_2.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_0 };
        let __zr_locked_1 = &mut *__zr_permit_3.__zr_get_mut();
        let __zr_permit_3_body = __zr_permit_3.__zr_body();
        {
            (*__zr_locked_1).n += 1;
        }
    };
    '__zr_acquire_4: {
        let __zr_port_6 = &(b);
        let __zr_port_6 = __zr_port_6.__zr_read();
        let __zr_permit_7 = match __zr_port_6.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_4 };
        let __zr_locked_5 = &*__zr_permit_7.__zr_get();
        {
            println!("{}", (*__zr_locked_5).n);
        }
    };
    println!("{} {}", ((a).__zr_read()).__zr_same_box((c).__zr_read()), ::std::ptr::eq(::std::ptr::from_ref(&(a)).cast::<()>(), ::std::ptr::from_ref(&(c)).cast::<()>()));
    let otra: ::zrrt::refs::Ref<::zrrt::refs::Ref<Contador>> = ::zrrt::refs::Ref::__zr_new(b);
    '__zr_acquire_8: {
        let __zr_port_10 = &(otra);
        let __zr_port_10 = __zr_port_10.__zr_read();
        let __zr_permit_11 = match __zr_port_10.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_8 };
        let __zr_locked_9 = &*__zr_permit_11.__zr_get();
        {
            println!("{}", (((*__zr_locked_9)).__zr_read()).__zr_same_box((a).__zr_read()));
        }
    };
    let par: ::zrrt::refs::Ref<(i32, i32)> = ::zrrt::refs::Ref::__zr_new((3, 4));
    '__zr_acquire_12: {
        let __zr_port_14 = &(par);
        let __zr_port_14 = __zr_port_14.__zr_read();
        let __zr_permit_15 = match __zr_port_14.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_12 };
        let __zr_locked_13 = &*__zr_permit_15.__zr_get();
        {
            println!("{}", (*__zr_locked_13).0 + (*__zr_locked_13).1);
        }
    };
    let n: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(7);
    '__zr_acquire_16: {
        let __zr_port_18 = &(n);
        let __zr_port_18 = __zr_port_18.__zr_read();
        let __zr_permit_19 = match __zr_port_18.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_16 };
        let __zr_locked_17 = &*__zr_permit_19.__zr_get();
        {
            println!("{}", (*__zr_locked_17));
        }
    };
}
