#![forbid(unsafe_code)]
// Generado por zer desde arrows_void.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn run(f: &impl Fn() -> ()) {
    (f)();
}

fn main() {
    let say: ::std::boxed::Box<dyn Fn() -> () + '_> = ::std::boxed::Box::new(|| {
        println!("hola");
    });
    run(&(say));
    run(&(::std::boxed::Box::new(|| {
        println!("bloque");
    })));
}
