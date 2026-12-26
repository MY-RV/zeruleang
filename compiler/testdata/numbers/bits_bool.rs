#![forbid(unsafe_code)]
// Generado por zer desde bits_bool.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn marca(nombre: &str, valor: bool) -> bool {
    print!("{}", nombre);
    return valor;
}

fn main() {
    println!("{}", marca("a", false) & marca("b", true));
    println!("{}", marca("c", true) | marca("d", false));
    println!("{}", marca("e", true) ^ marca("f", true));
    let mut activo: bool = false;
    activo &= marca("g", true);
    activo |= marca("h", true);
    activo ^= marca("i", false);
    println!("{}", activo);
}
