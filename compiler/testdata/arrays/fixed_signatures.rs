#![forbid(unsafe_code)]
// Generado por zer desde fixed_signatures.zr. No editar.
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

fn conCopia(x: [String; 1], mut y: [String; 1]) {
    {
        let __zr_tmp_0 = String::from("b");
        let __zr_tmp_1 = (0) as usize;
        let _ = &((y)[__zr_tmp_1]);
        (y)[__zr_tmp_1] = __zr_tmp_0;
    }
    println!("{} {}", ((x)[(0) as usize]).as_str(), ((y)[(0) as usize]).as_str());
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    { let __zr_arg_3 = [String::from("a")]; let __zr_tmp_2 = __zr_default_4(&(__zr_arg_3)); conCopia(__zr_arg_3, __zr_tmp_2) };
    let f: ::std::boxed::Box<dyn Fn([i32; 1]) -> usize + '_> = ::std::boxed::Box::new(|x: [i32; 1]| ((x).len()));
    println!("{}", (f)([1]));
}

pub(crate) fn __zr_default_4(x: &[String; 1]) -> [String; 1] {
    return (x).clone();
}
