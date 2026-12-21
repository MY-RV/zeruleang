#![forbid(unsafe_code)]
// Generado por zer desde c08_return_de_bucle.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn main() {
    let numeros: Vec<i32> = vec![-3, 5, 8];
    let primero: Option<i32> = {
        '__zr_blk_0: {
            for n in (&(numeros)).iter() {
                if (*n) > 0 {
                    break '__zr_blk_0 Some((*n));
                }
            }
            break '__zr_blk_0 None;
        }
    };
    let resultado: Option<i32> = primero;
    println!("{}", (resultado).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}
