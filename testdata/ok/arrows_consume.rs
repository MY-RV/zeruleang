#![forbid(unsafe_code)]
// Generado por zer desde arrows_consume.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn finish(f: impl FnOnce() -> String + 'static) -> String {
    return (f)();
}

fn main() {
    let content: String = String::from("gone");
    let take: ::std::boxed::Box<dyn FnOnce() -> String + '_> = ::std::boxed::Box::new(move || content);
    println!("{}", finish(take));
}
