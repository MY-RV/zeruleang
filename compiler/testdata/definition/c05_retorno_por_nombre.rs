#![forbid(unsafe_code)]
// Generado por zer desde c05_retorno_por_nombre.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn extremos(a: i32, b: i32) -> (i32, i32) {
    return if a > b { (a, b) } else { (b, a) };
}

fn main() {
    let (max, min) = extremos(3, 8);
    println!("{} {}", min, max);
}
