#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]
use crate::lib::Caja as Crate;
use crate::lib::max as greater;

fn main() {
    let b: Crate<String> = Crate::<String>::new(&(("hola").to_string()));
    println!("{}", (b.get()).as_str());
    println!("{}", (*(crate::lib::max::<i32>(&(3), &(7)))));
    let nested: Crate<Crate<i32>> = Crate::<Crate<i32>> { v: Crate::<i32> { v: 9 } };
    println!("{}", nested.v.v);
}

mod lib {

    #[derive(Clone, Copy)]
    pub(crate) struct Caja<T: ::std::clone::Clone + 'static> {
        pub(crate) v: T,
    }

    impl<T: ::std::clone::Clone + 'static> Caja<T> {
        pub(crate) fn new(v: &T) -> Caja<T> {
            return Caja::<T> { v: (*v).clone() };
        }

        pub(crate) fn get<'zr>(&'zr self) -> &'zr T {
            return &(self.v);
        }
    }

    pub(crate) fn max<'zr, T: ::std::clone::Clone + 'static + ::std::cmp::PartialOrd>(a: &'zr T, b: &'zr T) -> &'zr T {
        return if { let __zr_tmp_0 = &a; let __zr_tmp_1 = &b; __zr_tmp_1 < __zr_tmp_0 } { a } else { b };
    }
}
