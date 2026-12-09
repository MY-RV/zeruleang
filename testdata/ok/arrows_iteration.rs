#![forbid(unsafe_code)]
// Generado por zer desde arrows_iteration.zr. No editar.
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

fn make() -> Vec<::std::boxed::Box<dyn Fn() -> i32>> {
    let xs: Vec<i32> = vec![1, 2];
    let mut out: Vec<::std::boxed::Box<dyn Fn() -> i32>> = vec![];
    for n in (&(xs)).iter() {
        { let __zr_tmp_0 = { let __zr_capture_1 = (*n); ::std::boxed::Box::new(move || __zr_capture_1) }; let __zr_tmp_2 = &mut (out); __zr_tmp_2.push(__zr_tmp_0);  };
    }
    return out;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let fs: Vec<::std::boxed::Box<dyn Fn() -> i32>> = make();
    println!("{}", ((fs)[(0) as usize])());
    println!("{}", ((fs)[(1) as usize])());
}
