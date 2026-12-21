#![forbid(unsafe_code)]
// Generado por zer desde c01_saludo.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn saludar(nombre: &str) {
    println!("Hola, {}", nombre);
}

fn main() {
    saludar("Ana");
}
