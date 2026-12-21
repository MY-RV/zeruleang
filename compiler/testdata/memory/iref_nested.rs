#![forbid(unsafe_code)]
// Generado por zer desde iref_nested.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone)]
struct Config {
    nombre: String,
    visitas: ::zrrt::refs::Ref<i32>,
}

#[derive(Clone)]
struct Perfil {
    config: ::zrrt::refs::IRef<Config>,
}

fn portilla(p: &::zrrt::refs::WriteLock<i32>) {
    println!("escritura");
}

fn mostrar(perfil: &::zrrt::refs::IRef<Perfil>) {
    println!("{}", (*((*(perfil).__zr_get()).config).__zr_get()).nombre);
    portilla(&(*((*((*(perfil).__zr_get()).config).__zr_get()).visitas).__zr_write()));
}

fn main() {
    let config: ::zrrt::refs::IRef<Config> = ::zrrt::refs::IRef::__zr_new(Config { nombre: String::from("zerulean"), visitas: ::zrrt::refs::Ref::__zr_new(0) });
    let perfil: ::zrrt::refs::IRef<Perfil> = ::zrrt::refs::IRef::__zr_new(Perfil { config: config });
    mostrar(&perfil);
}
