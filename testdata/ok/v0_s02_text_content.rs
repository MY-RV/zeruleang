#![forbid(unsafe_code)]
// Generado por zer desde v0_s02_text_content.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn same(left: &str, right: &str) -> bool {
    return left == right;
}

fn main() {
    let owned: String = String::from("año");
    println!("{} {} {}", same(&owned, "año"), "é" == "é", "é" != "é");
    let empty: String = String::from("");
    let mut joined: String = format!("{}{}", empty, "ñ");
    joined += &empty;
    println!("{} {} {}", joined, (&joined).len(), (&empty).len());
    let grapheme: String = String::from("👨‍👩‍👧‍👦");
    let scalar: char = '\u{1f600}';
    println!("{} {} {}", grapheme, (&grapheme).len(), scalar);
}
