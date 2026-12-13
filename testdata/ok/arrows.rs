#![forbid(unsafe_code)]
// Generado por zer desde arrows.zr. No editar.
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

fn double(x: i32) -> i32 {
    return x * 2;
}

fn apply<'zr, T: ::std::clone::Clone + 'static>(x: &'zr T, f: &impl for<'zr_cb> Fn(&'zr_cb T) -> ::std::result::Result<&'zr_cb T, T>) -> ::std::result::Result<&'zr T, T> {
    return (f)(x);
}

fn map(xs: &[i32], f: &impl Fn(i32) -> i32) -> Vec<i32> {
    let mut out: Vec<i32> = vec![];
    for x in (xs).iter() {
        { let __zr_tmp_0 = (f)((*x)); let __zr_tmp_1 = &mut (out); __zr_tmp_1.push(__zr_tmp_0);  };
    }
    return out;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let helper: ::std::boxed::Box<dyn Fn(i32) -> i32 + '_> = ::std::boxed::Box::new(|x: i32| x * 2);
    let inferred: ::std::boxed::Box<dyn Fn(i32) -> i32 + '_> = ::std::boxed::Box::new(|x: i32| x + 1);
    let empty: ::std::boxed::Box<dyn Fn() -> i32 + '_> = ::std::boxed::Box::new(|| 7);
    let blocked: ::std::boxed::Box<dyn Fn(i32) -> i32 + '_> = ::std::boxed::Box::new(|x: i32| x + 3);
    println!("{}", (helper)(3));
    println!("{}", (inferred)(3));
    println!("{}", (empty)());
    println!("{}", (blocked)(3));
    println!("{}", __zr_concrete_7(3, &(::std::boxed::Box::new(double))));
    println!("{}", (map(&(vec![1, 2]), &(::std::boxed::Box::new(|x: i32| x + 1))))[(1) as usize]);
}

pub(crate) fn __zr_concrete_7(x: i32, f: &impl Fn(i32) -> i32) -> i32 {
    return (f)(x);
}
