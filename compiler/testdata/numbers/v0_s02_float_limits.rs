#![forbid(unsafe_code)]
// Generado por zer desde v0_s02_float_limits.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn main() {
    let high32: f32 = 3.4028234663852886e38f32;
    let normal32: f32 = 1.1754943508222875e-38f32;
    let tiny32: f32 = 1.401298464324817e-45f32;
    println!("{} {} {} {} {}", high32 < high32 + high32, -high32 < 0.0f32, normal32 > tiny32, tiny32 > 0.0f32, tiny32 / 2.0f32 == 0.0f32);
    let high64: f64 = 1.7976931348623157e308;
    let normal64: f64 = 2.2250738585072014e-308;
    let tiny64: f64 = 4.9406564584124654e-324;
    println!("{} {} {} {} {}", high64 < high64 + high64, -high64 < 0.0, normal64 > tiny64, tiny64 > 0.0, tiny64 / 2.0 == 0.0);
}
