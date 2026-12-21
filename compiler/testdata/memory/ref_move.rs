#![forbid(unsafe_code)]
// Generado por zer desde ref_move.zr. No editar.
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
struct Counter {
    n: i32,
}

#[derive(Clone)]
struct State {
    label: String,
    counter: ::zrrt::refs::Ref<Counter>,
}

fn deliver(r: ::zrrt::refs::Ref<Counter>) {
    '__zr_acquire_0: {
        let __zr_port_2 = &(r);
        let __zr_port_2 = __zr_port_2.__zr_write();
        let __zr_permit_3 = match __zr_port_2.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_0 };
        let __zr_locked_1 = &mut *__zr_permit_3.__zr_get_mut();
        let __zr_permit_3_body = __zr_permit_3.__zr_body();
        {
            (*__zr_locked_1).n += 1;
        }
    };
    '__zr_acquire_4: {
        let __zr_port_6 = &(r);
        let __zr_port_6 = __zr_port_6.__zr_read();
        let __zr_permit_7 = match __zr_port_6.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_4 };
        let __zr_locked_5 = &*__zr_permit_7.__zr_get();
        {
            println!("{}", (*__zr_locked_5).n);
        }
    };
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let original: ::zrrt::refs::Ref<Counter> = ::zrrt::refs::Ref::__zr_new(Counter { n: 3 });
    let moved: ::zrrt::refs::Ref<Counter> = original;
    let mut state: State = State { label: String::from("se conserva"), counter: moved };
    deliver(state.counter);
    println!("{}", state.label);
    state.counter = ::zrrt::refs::Ref::__zr_new(Counter { n: 8 });
    deliver(state.counter);
}
