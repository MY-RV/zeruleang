#![forbid(unsafe_code)]
// Generado por zer desde view_arguments.zr. No editar.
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

fn view<'zr>(x: &'zr [String]) -> &'zr [String] {
    return x;
}

fn observe(first: &[String], mut second: Vec<String>) {
    {
        let __zr_tmp_0 = String::from("b");
        let __zr_tmp_1 = (0) as usize;
        let _ = &((second)[__zr_tmp_1]);
        (second)[__zr_tmp_1] = __zr_tmp_0;
    }
    println!("{} {}", ((first)[(0) as usize]).as_str(), ((second)[(0) as usize]).as_str());
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let xs: Vec<String> = vec![String::from("a")];
    observe(view(&(&(xs))[..]), (&(xs)).to_vec());
}
