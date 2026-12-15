#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn keep(value: String) {
    println!("{}", value);
}

fn main() {
    let value: String = String::from("owned");
    keep(value.clone());
    println!("{}", value);
}
