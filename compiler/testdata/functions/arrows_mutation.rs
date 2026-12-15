#![forbid(unsafe_code)]
// Generado por zer desde arrows_mutation.zr. No editar.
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

fn run(f: &mut impl FnMut() -> i32) -> i32 {
    return (f)();
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut n: i32 = 0;
    let mut f: ::std::boxed::Box<dyn FnMut() -> i32 + '_> = ::std::boxed::Box::new(|| {
        n += 1;
        return n;
    });
    println!("{}", (f)());
    println!("{}", run(&mut (f)));
    let mut g: ::std::boxed::Box<dyn FnMut() -> i32 + '_> = f;
    println!("{}", (g)());
    {
        '__zr_blk_0: {
            let mut m: i32 = 4;
            println!("{}", run(&mut (::std::boxed::Box::new(|| {
                m += 1;
                return m;
            }))));
        }
    };
}
