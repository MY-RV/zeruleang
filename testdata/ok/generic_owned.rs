#![forbid(unsafe_code)]
// Generado por zer desde generic_owned.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn identity<T: ::std::clone::Clone + 'static>(value: &T) -> T {
    return (*value).clone();
}

fn main() {
    let word: String = String::from("hola");
    let a: String = identity::<String>(&(word));
    let b: String = identity::<String>(&(word));
    println!("{}/{}/{}", a, b, word);
}
