#![forbid(unsafe_code)]
// Generado por zer desde generic_methods.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Copy)]
struct Caja<T: ::std::clone::Clone + 'static> {
    v: T,
}

impl<T: ::std::clone::Clone + 'static> Caja<T> {
    fn new(v: &T) -> Caja<T> {
        return Caja::<T> { v: (*v).clone() };
    }

    fn choose<'zr, U: ::std::clone::Clone + 'static>(v: &T, other: &'zr U) -> &'zr U {
        return other;
    }

    fn get<'zr>(&'zr self) -> &'zr T {
        return &(self.v);
    }
}

fn main() {
    let a: Caja<i64> = Caja::<i64>::new(&(4i64));
    let b: Caja<String> = Caja::<String>::new(&(("cinco").to_string()));
    let c: Caja<i32> = Caja::<i32>::new(&(6));
    println!("{}/{}/{}", (*(a.get())), (b.get()).as_str(), (*(c.get())));
    println!("{}", (Caja::<i64>::choose::<String>(&(3i64), &(("siete").to_string()))).as_str());
}
