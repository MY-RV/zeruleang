#![forbid(unsafe_code)]
// Generado por zer desde atomic_wait.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn main() {
    let a: ::zrrt::atomic::Atomic<i32> = ::zrrt::atomic::Atomic::<i32>::new(0);
    (a).set(7, ::std::sync::atomic::Ordering::SeqCst);
    (a).wait_while_eq(0, ::std::sync::atomic::Ordering::Acquire);
    (a).wake();
    (a).wake_all();
    println!("{}", (a).get(::std::sync::atomic::Ordering::SeqCst));
}
