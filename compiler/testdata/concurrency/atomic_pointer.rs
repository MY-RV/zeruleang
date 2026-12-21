#![forbid(unsafe_code)]
// Generado por zer desde atomic_pointer.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn main() {
    let mut uno: i32 = 1;
    let mut dos: i32 = 2;
    let p: ::zrrt::atomic::Atomic<::zrrt::pointer::Ptr<i32>> = ::zrrt::atomic::Atomic::<::zrrt::pointer::Ptr<i32>>::new(::zrrt::pointer::Ptr::__zr_addr(&raw mut uno));
    println!("{}", (p).change((::zrrt::pointer::Ptr::__zr_addr(&raw mut dos), ::zrrt::pointer::Ptr::__zr_addr(&raw mut uno)), ::std::sync::atomic::Ordering::SeqCst));
    println!("{}", (p).change((::zrrt::pointer::Ptr::__zr_addr(&raw mut uno), ::zrrt::pointer::Ptr::__zr_addr(&raw mut dos)), ::std::sync::atomic::Ordering::AcqRel));
    let actual: ::zrrt::pointer::Ptr<i32> = (p).get(::std::sync::atomic::Ordering::SeqCst);
    {
        println!("{}", (*(actual).__zr_borrow()));
    };
    (p).set(::zrrt::pointer::Ptr::__zr_addr(&raw mut uno), ::std::sync::atomic::Ordering::SeqCst);
    {
        println!("{}", (*((p).get(::std::sync::atomic::Ordering::SeqCst)).__zr_borrow()));
    };
}
