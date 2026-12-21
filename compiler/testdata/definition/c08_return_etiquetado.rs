#![forbid(unsafe_code)]
// Generado por zer desde c08_return_etiquetado.zr. No editar.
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

fn buscar(filas: &[Vec<i32>], x: i32) -> String {
    let donde: Option<String> = {
        '__zr_blk_0: {
            'filas: for fila in (filas).iter() {
                if ((fila).len()) == 0usize {
                    return String::from("hay una fila vacía");
                }
                let posicion: Option<usize> = {
                    '__zr_blk_1: {
                        for (i, n) in (fila).iter().enumerate() {
                            if (*n) < 0 {
                                break '__zr_blk_0 Some(String::from("fila descartada"));
                            }
                            if (*n) == x {
                                break '__zr_blk_1 Some(i);
                            }
                        }
                        break '__zr_blk_1 None;
                    }
                };
                if (posicion).is_some() {
                    break '__zr_blk_0 Some(format!("en la posición {}", (posicion).unwrap()));
                }
            }
            break '__zr_blk_0 None;
        }
    };
    return (match donde { Some(__zr_tmp_2) => __zr_tmp_2, None => String::from("no está") });
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    println!("{}", buscar(&(vec![vec![1, 7]]), 7));
    println!("{}", buscar(&(vec![vec![-1, 7]]), 7));
    let vacia: Vec<i32> = vec![];
    println!("{}", buscar(&(vec![vacia]), 7));
    println!("{}", buscar(&(vec![vec![1, 2]]), 7));
}
