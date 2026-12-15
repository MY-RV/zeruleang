#![forbid(unsafe_code)]
// Generado por zer desde generic_owned.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn identity<'zr, T: ::std::clone::Clone + 'static>(value: &'zr T) -> &'zr T {
    return value;
}

fn main() {
    let word: String = String::from("hola");
    let a = (identity::<String>(&(word))).as_str();
    let b = (identity::<String>(&(word))).as_str();
    println!("{}/{}/{}", a, b, word);
}
