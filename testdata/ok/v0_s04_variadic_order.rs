#![forbid(unsafe_code)]
// Generado por zer desde v0_s04_variadic_order.zr. No editar.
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
struct Logger {
    id: i32,
}

impl Logger {
    fn log(&self, items: &[&str]) {
        println!("{}", self.id);
        { let __zr_variadic_20: &[&str] = items; let __zr_tmp_0: &[&str] = __zr_variadic_20; texts(__zr_tmp_0) };
    }
}

fn texts(items: &[&str]) {
    for item in (items).iter().copied() {
        println!("{}", item);
    }
}

fn index() -> usize {
    println!("index");
    return 0usize;
}

fn make() -> String {
    println!("make");
    return String::from("made");
}

fn logger() -> Logger {
    println!("receiver");
    return Logger { id: 1 };
}

fn primitives(items: &[i32]) {
    for item in (items).iter() {
        println!("{}", (*item));
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let xs: Vec<String> = vec![String::from("first")];
    { let __zr_variadic_9: &str = ((xs)[(index()) as usize]).as_str(); let __zr_variadic_10: &str = &make(); let __zr_tmp_1: &[&str] = &[__zr_variadic_9, __zr_variadic_10]; texts(__zr_tmp_1) };
    { let __zr_receiver_2 = &logger(); let __zr_variadic_11: &str = &make(); let __zr_tmp_3: &[&str] = &[__zr_variadic_11]; __zr_receiver_2.log(__zr_tmp_3) };
    let output: ::std::boxed::Box<dyn Fn(&[&str]) -> () + '_> = ::std::boxed::Box::new(|items: &[&str]| {
        { let __zr_variadic_13: &[&str] = items; let __zr_tmp_4: &[&str] = __zr_variadic_13; texts(__zr_tmp_4) };
    });
    { let __zr_callable_5 = &(output); let __zr_variadic_14: &str = ((xs)[(index()) as usize]).as_str(); let __zr_variadic_15: &str = &make(); let __zr_tmp_6: &[&str] = &[__zr_variadic_14, __zr_variadic_15]; (__zr_callable_5)(__zr_tmp_6) };
    let n: i32 = 1;
    { let __zr_variadic_16: i32 = 0; let __zr_variadic_17: i32 = n; let __zr_variadic_18: i32 = 2; let __zr_tmp_7: &[i32] = &[__zr_variadic_16, __zr_variadic_17, __zr_variadic_18]; primitives(__zr_tmp_7) };
}
