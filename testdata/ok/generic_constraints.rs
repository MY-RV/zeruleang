#![forbid(unsafe_code)]
// Generado por zer desde generic_constraints.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Copy)]
struct Rank {
    n: i32,
}

#[derive(Clone, Copy)]
struct Code {
    n: i32,
}

impl Rank {
    fn __zr_lt(&self, other: &Rank) -> bool {
        return self.n < other.n;
    }
}

impl Code {
    fn __zr_eq(&self, other: &Code) -> bool {
        return self.n == other.n;
    }
}

impl ::std::cmp::PartialEq for Rank {
    fn eq(&self, other: &Self) -> bool { !self.__zr_lt(other) && !other.__zr_lt(self) }
}

impl ::std::cmp::PartialOrd for Rank {
    fn partial_cmp(&self, other: &Self) -> ::std::option::Option<::std::cmp::Ordering> {
        if self.__zr_lt(other) { ::std::option::Option::Some(::std::cmp::Ordering::Less) }
        else if other.__zr_lt(self) { ::std::option::Option::Some(::std::cmp::Ordering::Greater) }
        else { ::std::option::Option::Some(::std::cmp::Ordering::Equal) }
    }
    fn lt(&self, other: &Self) -> bool { self.__zr_lt(other) }
    fn gt(&self, other: &Self) -> bool { other.__zr_lt(self) }
    fn le(&self, other: &Self) -> bool { !other.__zr_lt(self) }
    fn ge(&self, other: &Self) -> bool { !self.__zr_lt(other) }
}

impl ::std::cmp::PartialEq for Code {
    fn eq(&self, other: &Self) -> bool { self.__zr_eq(other) }
}

fn max<'zr, T: ::std::clone::Clone + 'static + ::std::cmp::PartialOrd>(a: &'zr T, b: &'zr T) -> &'zr T {
    return if { let __zr_tmp_0 = &a; let __zr_tmp_1 = &b; __zr_tmp_1 < __zr_tmp_0 } { a } else { b };
}

fn equal<T: ::std::clone::Clone + 'static + ::std::cmp::PartialEq>(a: &T, b: &T) -> bool {
    return a == b;
}

fn main() {
    let a: Rank = max::<Rank>(&(Rank { n: 2 }), &(Rank { n: 7 })).clone();
    println!("{}", a.n);
    println!("{}", equal::<Code>(&(Code { n: 3 }), &(Code { n: 3 })));
    println!("{}", __zr_concrete_4("a", "z"));
}

pub(crate) fn __zr_concrete_4<'zr>(a: &'zr str, b: &'zr str) -> &'zr str {
    return if a > b { a } else { b };
}
