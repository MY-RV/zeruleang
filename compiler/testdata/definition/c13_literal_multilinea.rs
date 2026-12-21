#![forbid(unsafe_code)]
// Generado por zer desde c13_literal_multilinea.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn main() {
    let tabla: String = String::from("usuarios");
    let consulta: String = format!("SELECT *\n  FROM {}", tabla);
    println!("{}", consulta);
}
