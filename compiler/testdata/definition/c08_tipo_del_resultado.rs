#![forbid(unsafe_code)]
// Generado por zer desde c08_tipo_del_resultado.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn hayDatos() -> bool {
    return true;
}

fn main() {
    let listo: bool = hayDatos();
    let n: i32 = {
        '__zr_blk_0: {
            if listo {
                break '__zr_blk_0 1;
            } else {
                break '__zr_blk_0 0;
            }
        }
    };
    let nombre: String = {
        '__zr_blk_1: {
            if listo {
                break '__zr_blk_1 String::from("sí");
            } else {
                break '__zr_blk_1 String::from("no");
            }
        }
    };
    println!("{} {}", n, nombre);
}
