#![forbid(unsafe_code)]
// Generado por zer desde v0_s02_literal_context.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn small(value: i8) -> i8 {
    return value;
}

fn large(value: u64) -> u64 {
    return value;
}

fn fraction(value: f32) -> f32 {
    return value;
}

fn main() {
    println!("{} {} {}", small(-128i8), small(127i8), large(18446744073709551615u64));
    println!("{} {}", fraction(1.25f32), fraction(0f32));
    let decimal: f32 = 2f32;
    let inferred: f64 = 1_000.5;
    let negativeZero: f64 = -0.0;
    println!("{} {} {}", decimal, inferred, negativeZero == 0.0);
}
