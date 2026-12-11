#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]
use crate::rust_strsim::jaro;

fn main() {
    println!("{}", jaro("hola", "hola"));
}

mod rust_strsim {

    pub fn jaro(arg0: &str, arg1: &str) -> f64 {
        ::strsim::jaro(arg0, arg1)
    }
}
