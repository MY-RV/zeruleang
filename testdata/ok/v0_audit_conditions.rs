#![forbid(unsafe_code)]
// Generado por zer desde v0_audit_conditions.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn main() {
    if { let _ = 0; true } && true {
        println!("cero");
    }
    if false || { let _ = ""; true } {
        println!("vacío");
    }
    if 1 == 1 {
        println!("igual");
    }
    if !false {
        println!("cierto");
    }
    if 16777216f32 == 16777217f32 {
        println!("redondeado");
    }
    let n: i32 = {
        '__zr_blk_0: {
            loop {
                if 0 > 10 {
                }
                break '__zr_blk_0 7;
            }
        }
    };
    println!("{}", n);
}
