#![forbid(unsafe_code)]
// Generado por zer desde arrows_fields.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone)]
struct Pair {
    left: String,
    right: String,
}

fn main() {
    let p: Pair = Pair { left: String::from("L"), right: String::from("R") };
    let take: ::std::boxed::Box<dyn FnOnce() -> String + '_> = ::std::boxed::Box::new(move || p.left);
    println!("{}", p.right);
    println!("{}", (take)());
}
