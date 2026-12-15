#![forbid(unsafe_code)]
// Generado por zer desde arrows_receiver.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Copy)]
struct Item {
    n: i32,
}

impl Item {
    fn read(&self) -> i32 {
        let f: ::std::boxed::Box<dyn Fn() -> i32 + '_> = ::std::boxed::Box::new(|| self.n);
        let implicit: ::std::boxed::Box<dyn Fn() -> i32 + '_> = ::std::boxed::Box::new(|| self.n);
        println!("{}", (implicit)());
        return (f)();
    }
}

fn main() {
    let x: Item = Item { n: 5 };
    println!("{}", x.read());
}
