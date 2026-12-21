#![forbid(unsafe_code)]
// Generado por zer desde v0_s02_widen_context.zr. No editar.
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

fn echo<'zr, T: ::std::clone::Clone + 'static>(x: &'zr T) -> &'zr T {
    return x;
}

fn take(n: i64) -> i64 {
    return n;
}

fn takeFloat(n: f64) -> f64 {
    return n;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let a: i32 = 10;
    let b: i64 = 20i64;
    println!("{}", i64::from(a) + b);
    println!("{}", b - i64::from(a));
    println!("{}", i64::from(a) * b);
    println!("{}", b / i64::from(a));
    println!("{}", b % i64::from(a));
    println!("{}", i64::from(a) < b);
    println!("{}", b > i64::from(a));
    println!("{}", i64::from(a) == 10i64);
    println!("{}", i64::from(a) != b);
    let mut assigned: i64 = i64::from(a);
    assigned = i64::from(a + 1);
    println!("{}", assigned);
    assigned += i64::from(a);
    println!("{}", assigned);
    let mut decimal: f64 = 0.5;
    decimal += f64::from(a);
    println!("{}", decimal);
    println!("{}", take(i64::from(a)));
    println!("{}", (*(echo::<i64>(&(i64::from(2) + 3i64)))));
    let literal: u8 = 255u8;
    println!("{}", literal + 0u8);
    let optional: Option<i64> = Some(i64::from(a));
    if (optional).is_some() {
        println!("{}", (optional).unwrap());
    }
    let key: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(2);
    '__zr_acquire_0: {
        let __zr_port_2 = &(key);
        let __zr_port_2 = __zr_port_2.__zr_read();
        let __zr_permit_3 = match __zr_port_2.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_0 };
        let __zr_locked_1 = &*__zr_permit_3.__zr_get();
        {
            println!("{}", take(i64::from((*__zr_locked_1))));
        }
    };
    for i in i64::from(0)..2i64 {
        println!("{}", i);
    }
    for j in 0i64..i64::from(2) {
        println!("{}", j);
    }
    println!("{}", (3));
    println!("{}", (7i64));
    println!("{}", (0.10000000149011612));
    println!("{}", takeFloat((2f64)));
}
