#![forbid(unsafe_code)]
// Generado por zer desde c11_identidad_manijas.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn main() {
    let a: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(5);
    let b: ::zrrt::refs::Ref<i32> = <::zrrt::refs::Ref<i32> as ::std::clone::Clone>::clone(&(a));
    let c: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(5);
    let mismaCaja: bool = ((a).__zr_read()).__zr_same_box((b).__zr_read());
    let otraCaja: bool = ((a).__zr_read()).__zr_same_box((c).__zr_read());
    let mismaManija: bool = ::std::ptr::eq(::std::ptr::from_ref(&(a)).cast::<()>(), ::std::ptr::from_ref(&(b)).cast::<()>());
    println!("{} {} {}", mismaCaja, otraCaja, mismaManija);
}
