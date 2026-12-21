#![forbid(unsafe_code)]
// Generado por zer desde c11_layout_c.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Punto {
    x: f64,
    y: f64,
}

fn main() {
    let p: Punto = Punto { x: 1.0, y: 2.0 };
    println!("{} {}", p.x, p.y);
}
