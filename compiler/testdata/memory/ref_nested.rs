#![forbid(unsafe_code)]
// Generado por zer desde ref_nested.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Copy)]
struct Contador {
    n: i32,
}

fn anidada(r: &::zrrt::refs::Ref<::zrrt::refs::Ref<Contador>>) {
    println!("dos cajas");
}

fn directa(r: &::zrrt::refs::Ref<Contador>) {
    println!("una caja");
}

fn main() {
    let a: ::zrrt::refs::Ref<Contador> = ::zrrt::refs::Ref::__zr_new(Contador { n: 0 });
    let b: ::zrrt::refs::Ref<Contador> = <::zrrt::refs::Ref<Contador> as ::std::clone::Clone>::clone(&(a));
    let caja: ::zrrt::refs::Ref<::zrrt::refs::Ref<Contador>> = ::zrrt::refs::Ref::__zr_new(a);
    anidada(&caja);
    directa(&b);
}
