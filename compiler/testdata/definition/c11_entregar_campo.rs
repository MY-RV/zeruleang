#![forbid(unsafe_code)]
// Generado por zer desde c11_entregar_campo.zr. No editar.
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

fn guardar(direccion: Usuario_direccion) {
    println!("{}", direccion.calle);
}

fn guardarUsuario(u: Usuario) {
    println!("{}", u.direccion.calle);
}

fn mudar(mut u: Usuario, nueva: Usuario_direccion) {
    guardar(u.direccion);
    println!("{}", u.nombre);
    u.direccion = nueva;
    guardarUsuario(u);
}

fn main() {
    let casa: Usuario_direccion = Usuario_direccion { calle: String::from("Sol") };
    let nueva: Usuario_direccion = Usuario_direccion { calle: String::from("Luna") };
    mudar(Usuario { nombre: String::from("Ana"), direccion: casa }, nueva);
}
