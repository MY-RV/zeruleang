#![forbid(unsafe_code)]
// Generado por zer desde generic_context.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Copy)]
struct Caja<T: ::std::clone::Clone + 'static> {
    value: T,
}

impl<T: ::std::clone::Clone + 'static> Caja<T> {
    fn copy(&self) -> Caja<T> {
        return Caja::<T> { value: (self.value).clone() };
    }
}

fn id<'zr, T: ::std::clone::Clone + 'static>(x: &'zr T) -> &'zr T {
    return x;
}

fn max<'zr, T: ::std::clone::Clone + 'static + ::std::cmp::PartialOrd>(a: &'zr T, b: &'zr T) -> &'zr T {
    return if { let __zr_tmp_0 = &a; let __zr_tmp_1 = &b; __zr_tmp_1 < __zr_tmp_0 } { a } else { b };
}

fn main() {
    let n: i64 = (id::<i64>(&(1i64))).to_owned();
    let nested: i64 = (id::<i64>(&((id::<i64>(&(2i64))).to_owned()))).to_owned();
    let b: Caja<i64> = id::<Caja<i64>>(&(Caja::<i64> { value: 3i64 })).clone();
    let c: i64 = (max::<i64>(&(1i64), &(2i64))).to_owned();
    println!("{}/{}/{}/{}", n, nested, b.value, c);
    let copy: Caja<i64> = b.copy();
    println!("{}", copy.value);
}
