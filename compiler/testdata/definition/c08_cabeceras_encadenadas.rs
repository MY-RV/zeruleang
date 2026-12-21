#![forbid(unsafe_code)]
// Generado por zer desde c08_cabeceras_encadenadas.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn main() {
    let filas: Vec<Vec<i32>> = vec![vec![1, 2], vec![3, 4]];
    let existe: bool = (match {
        '__zr_blk_1: {
            for fila in (&(filas)).iter() {
                for n in (fila).iter() {
                    if (*n) == 3 {
                        break '__zr_blk_1 Some(true);
                    }
                }
            }
            break '__zr_blk_1 None;
        }
    } { Some(__zr_tmp_0) => __zr_tmp_0, None => false });
    println!("{}", existe);
}
