#![forbid(unsafe_code)]
// Generado por zer desde ordered_total.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone)]
pub(crate) enum __zr_union_1 {
    Case0(char),
    Case1(String),
}

pub(crate) trait ZrTypeListLetrasOTexto {}
impl ZrTypeListLetrasOTexto for char {}
impl ZrTypeListLetrasOTexto for String {}

fn menor<T: ::std::clone::Clone + 'static + ::std::cmp::PartialOrd>(a: &T, b: &T) -> bool {
    return { let __zr_tmp_0 = &a; let __zr_tmp_1 = &b; __zr_tmp_0 < __zr_tmp_1 };
}

fn menorDeLista<T: ::std::clone::Clone + 'static + crate::ZrTypeListLetrasOTexto + ::std::cmp::Ord + ::std::cmp::PartialEq + ::std::fmt::Display>(a: &T, b: &T) -> bool {
    return menor::<T>(a, b);
}

fn main() {
    println!("{}", menor::<char>(&('\u{61}'), &('\u{62}')));
    println!("{}", menor::<i32>(&(3), &(2)));
    println!("{}", menorDeLista::<char>(&('\u{61}'), &('\u{62}')));
    println!("{}", menorDeLista::<String>(&(String::from("abeja")), &(String::from("barco"))));
}
