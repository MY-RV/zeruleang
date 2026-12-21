#![forbid(unsafe_code)]
// Generado por zer desde sync_import.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn leer(c: &::zrrt::atomic::Atomic<usize>) -> usize {
    return (c).get(::std::sync::atomic::Ordering::SeqCst);
}

fn main() {
    let a: ::zrrt::atomic::Atomic<usize> = ::zrrt::atomic::Atomic::<usize>::new(41usize);
    (a).add(1usize, ::std::sync::atomic::Ordering::SeqCst);
    println!("{}", leer(&a));
}
