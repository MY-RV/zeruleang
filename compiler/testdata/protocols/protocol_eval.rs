#![forbid(unsafe_code)]
// Generado por zer desde protocol_eval.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Copy)]
struct Count {
    n: i32,
}

impl Count {
    fn __zr_lt(&self, other: &Count) -> bool {
        return self.n < other.n;
    }
}

impl ::std::cmp::PartialEq for Count {
    fn eq(&self, other: &Self) -> bool { !self.__zr_lt(other) && !other.__zr_lt(self) }
}

impl ::std::cmp::PartialOrd for Count {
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

fn make(n: i32) -> Count {
    print!("{}", n);
    return Count { n: n };
}

fn main() {
    println!("{}", { let __zr_tmp_0 = &make(1); let __zr_tmp_1 = &make(2); __zr_tmp_1.__zr_lt(__zr_tmp_0) });
    println!("{}", { let __zr_tmp_2 = &make(1); let __zr_tmp_3 = &make(2); !__zr_tmp_3.__zr_lt(__zr_tmp_2) });
    println!("{}", { let __zr_tmp_4 = &make(1); let __zr_tmp_5 = &make(2); !__zr_tmp_4.__zr_lt(__zr_tmp_5) });
}
