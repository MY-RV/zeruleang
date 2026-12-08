#![forbid(unsafe_code)]
// Generado por zer desde hola.zr. No editar.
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

fn saludo(nombre: &str) -> String {
    return format!("hola, {}", nombre);
}

fn fib(n: i64) -> i64 {
    if n < 2i64 {
        return n;
    }
    return fib(n - 1i64) + fib(n - 2i64);
}

fn clasifica(n: i32) -> String {
    if n < 0 {
        return String::from("negativo");
    } else if n == 0 {
        return String::from("cero");
    }
    return if n % 2 == 0 { String::from("par") } else { String::from("impar") };
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    println!("{}", saludo("zerulean"));
    let mut total: i32 = 0;
    for i in 1..=10 {
        total += i;
    }
    println!("suma 1..=10 = {}", total);
    'fuera: for i in 0..5 {
        for j in 0..5 {
            if j > i {
                continue 'fuera;
            }
            if i == 4 {
                break 'fuera;
            }
            print!("{}{} ", i, j);
        }
    }
    println!();
    println!("fib(30) = {}", fib(30i64));
    for n in -1..3 {
        println!("{} es {}", n, clasifica(n));
    }
    let nombre: String = String::from("Minor");
    let copia: String = nombre.clone();
    let movido: String = nombre;
    println!("{} / {}", copia, movido);
    let x: f64 = 2.5;
    eprintln!("esto va a stderr: {}", x * 2.0);
}
