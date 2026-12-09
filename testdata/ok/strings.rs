#![forbid(unsafe_code)]
// Generado por zer desde strings.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn eco(s: &str) -> String {
    return s.to_string();
}

fn largo(a: &str, b: &str) -> bool {
    return a < b;
}

fn main() {
    let mut a: String = String::from("uno");
    a += " dos";
    let b: String = format!("{}{}", (&a).to_string(), ("!").to_string());
    println!("{}", b);
    println!("{}", eco(&b));
    println!("llaves: {{ }} y {}", a);
    println!("{}", if largo("a", "b") { String::from("menor") } else { String::from("mayor") });
    let _r: String = eco("x");
    let _r: i32 = 3;
    println!("{}", _r);
    if ((&a).to_string() == ("uno dos").to_string()) && ((&b).to_string() != (&a).to_string()) {
        println!("iguales");
    }
}
