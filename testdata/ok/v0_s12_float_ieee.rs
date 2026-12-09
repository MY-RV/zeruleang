#![forbid(unsafe_code)]
// Generado por zer desde v0_s12_float_ieee.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn main() {
    let zero32: f32 = 0f32;
    let positive32: f32 = 1.0f32 / zero32;
    let negative32: f32 = -1.0f32 / zero32;
    let nan32: f32 = zero32 / zero32;
    println!("{} {} {} {} {}", positive32, negative32, nan32 != nan32, positive32 > 0.0f32, negative32 < 0.0f32);
    let zero64: f64 = 0f64;
    let positive64: f64 = 1.0 / zero64;
    let negative64: f64 = -1.0 / zero64;
    let nan64: f64 = zero64 / zero64;
    println!("{} {} {} {} {}", positive64, negative64, nan64 != nan64, positive64 > 0.0, negative64 < 0.0);
}
