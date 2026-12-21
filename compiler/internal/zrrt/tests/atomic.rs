use std::sync::atomic::Ordering::*;
use zrrt::{atomic::Atomic, owner::Owned};

#[test]
fn cambio_y_valores_anteriores() {
    let a = Atomic::new(u8::MAX);
    assert_eq!(a.add(1, Relaxed), u8::MAX);
    assert_eq!(a.get(Acquire), 0);
    for order in [Relaxed, Acquire, Release, AcqRel, SeqCst] {
        assert!(a.change((0, 1), order));
        assert!(!a.change((0, 2), order));
        assert_eq!(a.get(SeqCst), 1);
        a.set(0, Release);
    }
    let flag = Atomic::new(true);
    assert!(flag.and(false, Release));
    assert!(!flag.or(true, AcqRel));
    assert!(flag.get(Acquire));
    flag.wait_while_eq(false, SeqCst);
}

#[test]
fn compara_la_direccion_sin_seguirla() {
    let left = Owned::new(1);
    let right = Owned::new(1);
    let a = Atomic::new(left.ptr());
    assert!(!a.change((right.ptr(), left.ptr()), Release));
    assert!(a.change((left.ptr(), right.ptr()), AcqRel));
    a.wait_while_eq(left.ptr(), Acquire);
    assert_eq!(a.get(Relaxed).addr(), right.addr());
}
