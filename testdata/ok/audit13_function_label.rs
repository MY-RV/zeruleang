#![forbid(unsafe_code)]
// Generado por zer desde audit13_function_label.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn calcular() -> i32 {
    let n: i32 = {
        '__zr_blk_0: {
            if true {
                return 4;
            } else {
                break '__zr_blk_0 0;
            }
        }
    };
    return n;
}

fn main() {
    println!("{}", calcular());
}
