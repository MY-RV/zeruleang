#![forbid(unsafe_code)]
// Generado por zer desde generic_context.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Copy)]
struct Box<T: ::std::clone::Clone + 'static> {
    value: T,
}

impl<T: ::std::clone::Clone + 'static> Box<T> {
    fn copy(&self) -> Box<T> {
        return Box::<T> { value: (self.value).clone() };
    }
}

fn id<T: ::std::clone::Clone + 'static>(x: &T) -> T {
    return (*x).clone();
}

fn max<T: ::std::clone::Clone + 'static + ::std::cmp::PartialOrd>(a: &T, b: &T) -> T {
    return if { let __zr_tmp_0 = &a; let __zr_tmp_1 = &b; __zr_tmp_1 < __zr_tmp_0 } { (*a).clone() } else { (*b).clone() };
}

fn main() {
    let n: i64 = id::<i64>(&(1i64));
    let nested: i64 = id::<i64>(&(id::<i64>(&(2i64))));
    let b: Box<i64> = id::<Box<i64>>(&(Box::<i64> { value: 3i64 }));
    let c: i64 = max::<i64>(&(1i64), &(2i64));
    println!("{}/{}/{}/{}", n, nested, b.value, c);
    let copy: Box<i64> = b.copy();
    println!("{}", copy.value);
}
