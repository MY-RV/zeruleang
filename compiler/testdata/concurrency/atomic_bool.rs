#![forbid(unsafe_code)]
// Generado por zer desde atomic_bool.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn main() {
    let b: ::zrrt::atomic::Atomic<bool> = ::zrrt::atomic::Atomic::<bool>::new(false);
    println!("{}", (b).or(true, ::std::sync::atomic::Ordering::Acquire));
    println!("{}", (b).and(false, ::std::sync::atomic::Ordering::Release));
    println!("{}", (b).change((true, false), ::std::sync::atomic::Ordering::SeqCst));
    println!("{}", (b).change((false, true), ::std::sync::atomic::Ordering::SeqCst));
    println!("{}", (b).get(::std::sync::atomic::Ordering::SeqCst));
}
