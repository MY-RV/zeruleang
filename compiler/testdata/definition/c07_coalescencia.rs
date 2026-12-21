#![forbid(unsafe_code)]
// Generado por zer desde c07_coalescencia.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone)]
struct Usuario {
    nombre: String,
}

fn mostrar(usuario: &Option<Usuario>, bandera: &Option<bool>) {
    let nombre: String = (match (usuario).as_ref().map(|__zr_tmp_1| (__zr_tmp_1.nombre).clone()) { Some(__zr_tmp_0) => __zr_tmp_0, None => String::from("anónimo") });
    let activa: bool = (match (*bandera).clone() { Some(__zr_tmp_2) => __zr_tmp_2, None => true });
    if (bandera).is_some() {
        println!("{} ya eligió", nombre);
    }
    println!("{}", activa);
}

fn main() {
    mostrar(&None, &Some(false));
    mostrar(&Some(Usuario { nombre: String::from("Ana") }), &Some(true));
    mostrar(&None, &None);
}
