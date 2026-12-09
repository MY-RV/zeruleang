#![forbid(unsafe_code)]
// Generado por zer desde v0_literals.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn main() {
    let letter: char = '\u{f1}';
    let emoji: char = '\u{1f600}';
    let newline: char = '\u{a}';
    let apostrophe: char = '\u{27}';
    println!("{} {} {} {}", letter, emoji, newline == '\u{a}', apostrophe);
    println!("Aé😀 {{literal}} \\\"");
    let escaped: String = String::from("\n\t\r\0\\\"{}\0\0􏿿");
    println!("{}", (&escaped).len());
    let name: String = String::from("zerulean");
    let sql: String = format!("SELECT {}\n  FROM users", name);
    println!("{}", sql);
    println!("kept\n  exactly");
    println!("{{x}} A {}", name);
    let blank: String = String::from("\nok\n");
    println!("{}", blank);
}
