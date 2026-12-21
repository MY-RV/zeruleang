#![forbid(unsafe_code)]
// Generado por zer desde c04_saltos_etiquetados.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn usar(n: i32) {
    println!("{}", n);
}

fn main() {
    let filas: Vec<Vec<i32>> = vec![vec![1, 2], vec![-1, 5], vec![3, 0]];
    'filas: for fila in (&(filas)).iter() {
        for n in (fila).iter() {
            if (*n) < 0 {
                continue 'filas;
            }
            if (*n) == 0 {
                break 'filas;
            }
            usar((*n));
        }
    }
}
