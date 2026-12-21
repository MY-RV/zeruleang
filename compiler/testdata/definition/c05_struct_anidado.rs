#![forbid(unsafe_code)]
// Generado por zer desde c05_struct_anidado.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone)]
struct Usuario {
    nombre: String,
    direccion: Usuario_direccion,
}

#[derive(Clone)]
struct Usuario_direccion {
    calle: String,
}

fn main() {
    let casa: Usuario_direccion = Usuario_direccion { calle: String::from("Sol") };
    let ana: Usuario = Usuario { nombre: String::from("Ana"), direccion: casa };
    println!("{} {}", ana.nombre, ana.direccion.calle);
}
