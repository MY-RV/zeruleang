#![forbid(unsafe_code)]
// Generado por zer desde c03_variadicos.zr. No editar.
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

fn aplicar(f: &impl Fn(i32) -> i32, n: i32) -> i32 {
    return (f)(n);
}

fn contar(xs: &[i32]) -> usize {
    return ((xs).len());
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let seis: i32 = aplicar(&(::std::boxed::Box::new(|x: i32| x * 2)), 3);
    let numeros: Vec<i32> = vec![4, 5, 6];
    let a: usize = { let __zr_variadic_4: i32 = 1; let __zr_variadic_5: i32 = 2; let __zr_tmp_0: &[i32] = &[__zr_variadic_4, __zr_variadic_5]; contar(__zr_tmp_0) };
    let b: usize = { let __zr_variadic_6: &[i32] = &(numeros); let __zr_tmp_1: &[i32] = __zr_variadic_6; contar(__zr_tmp_1) };
    println!("{} {} {}", seis, a, b);
}
