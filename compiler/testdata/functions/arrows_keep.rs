#![forbid(unsafe_code)]
// Generado por zer desde arrows_keep.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Copy)]
struct Keeper {
}

impl Keeper {
    fn store(f: impl FnOnce() -> String + 'static) -> ::std::boxed::Box<dyn FnOnce() -> String> {
        return ::std::boxed::Box::new(f);
    }
}

fn make() -> ::std::boxed::Box<dyn FnOnce() -> String> {
    let content: String = String::from("owned");
    let f: ::std::boxed::Box<dyn Fn() -> String + '_> = ::std::boxed::Box::new(move || format!("{}", content));
    return Keeper::store(f);
}

fn callback() -> ::std::boxed::Box<dyn FnOnce() -> String> {
    let keep: ::std::boxed::Box<dyn Fn(::std::boxed::Box<dyn FnOnce() -> String>) -> ::std::boxed::Box<dyn FnOnce() -> String> + '_> = ::std::boxed::Box::new(|f: ::std::boxed::Box<dyn FnOnce() -> String>| ::std::boxed::Box::new(f));
    let content: String = String::from("callback");
    let read: ::std::boxed::Box<dyn Fn() -> String + '_> = ::std::boxed::Box::new(move || format!("{}", content));
    return (keep)(read);
}

fn main() {
    let f: ::std::boxed::Box<dyn FnOnce() -> String + '_> = make();
    println!("{}", (f)());
    let g: ::std::boxed::Box<dyn FnOnce() -> String + '_> = callback();
    println!("{}", (g)());
}
