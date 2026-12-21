#![forbid(unsafe_code)]
// Generado por zer desde c04_bucles.zr. No editar.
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
#[allow(non_upper_case_globals)]
static __zr_global_0: ::zrrt::global::Global<i32> = ::zrrt::global::Global::__zr_new(|| 0);

fn usar(n: i32) {
    println!("{}", n);
}

fn mostrar(i: usize, x: i32) {
    println!("{}:{}", i, x);
}

fn hayMas() -> bool {
    return crate::__zr_global_0.__zr_copy() < 1;
}

fn procesar() {
    {
        let __zr_tmp_1 = 1;
        (*crate::__zr_global_0.__zr_write()) += __zr_tmp_1;
    }
    println!("procesado");
}

fn terminado() -> bool {
    return crate::__zr_global_0.__zr_copy() == 1;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let xs: Vec<i32> = vec![10, 20, 30];
    for x in (&(xs)).iter() {
        usar((*x));
    }
    for (i, x) in (&(xs)).iter().enumerate() {
        mostrar(i, (*x));
    }
    for i in 0..10 {
        usar(i);
    }
    for i in 0..=10 {
        usar(i);
    }
    while hayMas() {
        procesar();
    }
    loop {
        if terminado() {
            break;
        }
    }
}
