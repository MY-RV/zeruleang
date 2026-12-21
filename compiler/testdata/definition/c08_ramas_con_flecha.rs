#![forbid(unsafe_code)]
// Generado por zer desde c08_ramas_con_flecha.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn leerNumero() -> i32 {
    return 0;
}

fn registrar(n: i32) {
    println!("{}", n);
}

fn avisar() {
    println!("aviso");
}

fn main() {
    let n: i32 = leerNumero();
    let signo: i32 = {
        '__zr_blk_0: {
            if n < 0 {
                break '__zr_blk_0 -1;
            } else if n > 0 {
                break '__zr_blk_0 1;
            } else {
                break '__zr_blk_0 0;
            }
        }
    };
    let precio: i32 = ('__zr_blk_1: {
    match n {
        0 => {
            break '__zr_blk_1 100;
        },
        1 | 2 => {
            registrar(n);
            break '__zr_blk_1 80;
        },
        _ => {
            break '__zr_blk_1 50;
        },
    }
});
    if n == 0 {
        avisar();
    }
    println!("{} {}", signo, precio);
}
