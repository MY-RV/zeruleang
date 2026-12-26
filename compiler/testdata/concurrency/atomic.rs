#![forbid(unsafe_code)]
// Generado por zer desde atomic.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

pub(crate) trait ZrTypeListInteger {}
impl ZrTypeListInteger for i8 {}
impl ZrTypeListInteger for i16 {}
impl ZrTypeListInteger for i32 {}
impl ZrTypeListInteger for i64 {}
impl ZrTypeListInteger for isize {}
impl ZrTypeListInteger for u8 {}
impl ZrTypeListInteger for u16 {}
impl ZrTypeListInteger for u32 {}
impl ZrTypeListInteger for u64 {}
impl ZrTypeListInteger for usize {}

struct Contador {
    valor: ::zrrt::atomic::Atomic<u8>,
}

fn sumar<T: ::std::clone::Clone + 'static + ::zrrt::atomic::Integer + crate::ZrTypeListInteger + ::std::cmp::Ord + ::std::cmp::PartialEq + ::std::fmt::Display>(a: &::zrrt::atomic::Atomic<T>, n: &T) -> T {
    return (a).add((*n).clone(), ::std::sync::atomic::Ordering::Relaxed);
}

fn actualizar(c: &Contador) {
    (c.valor).set(255u8, ::std::sync::atomic::Ordering::Release);
    println!("{}", sumar::<u8>(&c.valor, &(1u8)));
    println!("{}", (c.valor).get(::std::sync::atomic::Ordering::Acquire));
    println!("{}", (c.valor).change((0u8, 5u8), ::std::sync::atomic::Ordering::AcqRel));
    println!("{}", (c.valor).change((0u8, 9u8), ::std::sync::atomic::Ordering::Release));
    println!("{}", (c.valor).get(::std::sync::atomic::Ordering::SeqCst));
}

fn main() {
    let valor: ::zrrt::atomic::Atomic<u8> = ::zrrt::atomic::Atomic::<u8>::new(1u8);
    let fijo: Contador = Contador { valor: valor };
    actualizar(&fijo);
    let a: ::zrrt::atomic::Atomic<i8> = ::zrrt::atomic::Atomic::<i8>::new(127i8);
    println!("{}", (a).add(1i8, ::std::sync::atomic::Ordering::SeqCst));
    println!("{}", (a).get(::std::sync::atomic::Ordering::Relaxed));
    let z: ::zrrt::atomic::Atomic<isize> = ::zrrt::atomic::Atomic::<isize>::new(-3isize);
    println!("{}", sumar::<isize>(&z, &(5isize)));
    println!("{}", (z).get(::std::sync::atomic::Ordering::SeqCst));
}
