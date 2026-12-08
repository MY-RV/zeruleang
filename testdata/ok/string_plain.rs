#![forbid(unsafe_code)]
// Generado por zer desde string_plain.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone)]
struct Settings {
    retries: i32,
    name: String,
    message: Option<String>,
}

fn main() {
    let text = (("  Hello  ")).trim();
    println!("{}", text);
    println!("{}", (&((("  Hello  ")).trim_start()).to_lowercase()).replace("h", "H"));
    println!("{}", (6));
    println!("{}", (true));
    println!("{}", (-7));
    let view = (("ab")).trim();
    println!("{}", view);
    println!("{}", (false));
    println!("{}", (7));
    println!("{}", (Settings { retries: 7, name: String::from("ab"), message: None }).name);
}
