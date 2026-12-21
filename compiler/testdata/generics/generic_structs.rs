#![forbid(unsafe_code)]
// Generado por zer desde generic_structs.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Copy)]
struct Caja<T: ::std::clone::Clone + 'static> {
    v: T,
}

impl<T: ::std::clone::Clone + 'static> Caja<T> {
    fn get<'zr>(&'zr self) -> &'zr T {
        return &(self.v);
    }

    fn pick<'zr, U: ::std::clone::Clone + 'static>(&self, other: &'zr U) -> &'zr U {
        return other;
    }
}

fn main() {
    let b: Caja<String> = Caja::<String> { v: String::from("hola") };
    println!("{}", (b.get()).as_str());
    println!("{}", (*(b.pick::<i32>(&(9)))));
    let nested: Caja<Caja<i32>> = Caja::<Caja<i32>> { v: Caja::<i32> { v: 3 } };
    println!("{}", nested.v.v);
}
