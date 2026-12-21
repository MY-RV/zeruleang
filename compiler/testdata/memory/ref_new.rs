#![forbid(unsafe_code)]
// Generado por zer desde ref_new.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone)]
struct Dato {
    nombre: String,
}

fn guardar<T: ::std::clone::Clone + 'static>(valor: T) -> ::zrrt::refs::Ref<T> {
    return ::zrrt::refs::Ref::__zr_new(valor);
}

fn usar(r: &::zrrt::refs::Ref<Dato>) {
    println!("dato");
}

fn main() {
    let dato: Dato = Dato { nombre: String::from("zerulean") };
    let r: ::zrrt::refs::Ref<Dato> = ::zrrt::refs::Ref::__zr_new(dato);
    usar(&r);
    usar(&<::zrrt::refs::Ref<Dato> as ::std::clone::Clone>::clone(&(r)));
    usar(&guardar::<Dato>(Dato { nombre: String::from("otro") }));
}
