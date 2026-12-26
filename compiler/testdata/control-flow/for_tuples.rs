#![forbid(unsafe_code)]
// Generado por zer desde for_tuples.zr. No editar.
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

fn mostrar(nombre: &str, datos: &[i32]) {
    println!("{}:{}", nombre, (datos)[(0) as usize]);
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let filas: Vec<(String, Vec<i32>)> = vec![(String::from("uno"), vec![10]), (String::from("dos"), vec![20])];
    for fila in (&(filas)).iter() {
        println!("{}", fila.0);
    }
    for (i, fila) in (&(filas)).iter().enumerate() {
        println!("{}:{}", i, fila.0);
    }
    for __zr_tuple_5 in (&(filas)).iter() {
        let nombre = &__zr_tuple_5.0;
        let datos = &__zr_tuple_5.1;
        mostrar(nombre.as_str(), datos);
    }
    for (i, __zr_tuple_7) in (&(filas)).iter().enumerate() {
        let nombre = &__zr_tuple_7.0;
        let datos = &__zr_tuple_7.1;
        println!("{}:{}:{}", i, nombre.as_str(), (datos)[(0) as usize]);
    }
    for (i, __zr_tuple_9) in (&(&(filas))[(1) as usize..]).iter().enumerate() {
        let nombre = &__zr_tuple_9.0;
        println!("{}:{}", i, nombre.as_str());
    }
    println!("{}", ((filas)[(0) as usize].1)[(0) as usize]);
    let pares: Vec<((String, i32), i32)> = vec![((String::from("a"), 4), 40), ((String::from("b"), 5), 50), ((String::from("c"), 6), 60), ((String::from("d"), 7), 70)];
    'filas: for (pos, __zr_tuple_12) in (&(pares)).iter().enumerate() {
        let letra = &__zr_tuple_12.0.0;
        let valor = &__zr_tuple_12.1;
        if pos == 0usize {
            continue 'filas;
        }
        if pos == 2usize {
            break 'filas;
        }
        println!("{}:{}:{}", pos, letra.as_str(), (*valor));
    }
    let encontrado: Option<i32> = {
        '__zr_blk_0: {
            for __zr_tuple_17 in (&(pares)).iter() {
                let n = &__zr_tuple_17.0.1;
                if (*n) > 5 {
                    break '__zr_blk_0 Some((*n));
                }
            }
            break '__zr_blk_0 None;
        }
    };
    println!("{}", (encontrado).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}
