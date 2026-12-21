#![forbid(unsafe_code)]
// Generado por zer desde c04_condicionales.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn describir(n: i32) {
    if n < 0 {
        println!("negativo");
    } else if n == 0 {
        println!("cero");
    } else {
        println!("{}", if n > 100 { String::from("grande") } else { String::from("pequeño") });
    }
}

fn main() {
    describir(-1);
    describir(0);
    describir(100);
    describir(101);
}
