#![forbid(unsafe_code)]
// Generado por zer desde c16_clone.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

struct Sesion {
    id: i32,
    visitas: i32,
}

impl Sesion {
    fn __zr_clone(&self) -> Sesion {
        return Sesion { id: self.id, visitas: 0 };
    }
}

impl ::std::clone::Clone for Sesion {
    fn clone(&self) -> Self { self.__zr_clone() }
}

fn main() {
    let original: Sesion = Sesion { id: 3, visitas: 8 };
    let otra: Sesion = original.__zr_clone();
    println!("{} {} {}", otra.id, otra.visitas, original.visitas);
}
