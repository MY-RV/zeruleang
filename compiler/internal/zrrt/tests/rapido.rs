//! La misma batería con y sin el camino rápido. Desde compiler/internal/zrrt:
//! ./run-vm.sh test --release
//! ./run-vm.sh test --release --features slow-locks
//! Repetir con --features tokio y --features tokio,slow-locks.

use std::future::Future;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{mpsc, Arc, Barrier};
use std::task::{Context, Poll, Wake, Waker};
use std::thread;
use std::time::Duration;
use zrrt::refs::{Group, LockKey, LockOptions, Mode, Ref};
use zrrt::task::__zr_task;

fn bounded(test: impl FnOnce() + Send + 'static) {
    let (tx, rx) = mpsc::channel();
    let worker = thread::spawn(move || {
        test();
        let _ = tx.send(());
    });
    if let Err(mpsc::RecvTimeoutError::Timeout) = rx.recv_timeout(Duration::from_secs(15)) {
        panic!("la prueba no terminó en quince segundos");
    }
    worker.join().unwrap();
}

fn immediate<'a>() -> LockOptions<'a> {
    LockOptions { immediate: true, ..Default::default() }
}

#[test]
fn promocion_con_prestamo_y_reentrada_por_clon() {
    bounded(|| {
        let x = Ref::__zr_new(1);
        let y = Ref::__zr_new(2);
        let alias = x.clone();
        let p = x.__zr_lock(Mode::Write).unwrap();
        let mut n = p.__zr_get_mut();
        *n += 1;
        drop(y.__zr_lock(Mode::Read).unwrap());
        assert!(catch_unwind(AssertUnwindSafe(|| drop(p.__zr_get()))).is_err());
        assert_eq!(alias.__zr_lock(Mode::Read).err(), Some("task would deadlock with itself"));
        *n += 1;
        drop(n);
        assert_eq!(*p.__zr_get(), 3);
        drop(p);
        let _read = alias.__zr_lock(Mode::Read).unwrap();
        assert_eq!(x.__zr_lock(Mode::Read).err(), Some("task would deadlock with itself"));
        let g = Group::new(vec![y.__zr_write().__zr_target()]);
        assert_eq!(g.__zr_lock_until(None, |_| false).err(),
            Some("cannot wait on a condition while holding another lock"));
    });
}

#[test]
fn token_con_vista_viva_y_fallo_del_hijo() {
    bounded(|| {
        let x = Ref::__zr_new(1);
        let y = Ref::__zr_new(0);
        let alias = x.__zr_write().clone();
        let g = Group::new(vec![x.__zr_write().__zr_target()]);
        let parent = g.__zr_lock().unwrap();
        let view = x.__zr_read().__zr_get(&parent);
        let h = Group::new(vec![alias.__zr_target(), y.__zr_write().__zr_target()])
            .__zr_options(LockOptions { token: Some(parent.__zr_token()), ..immediate() });
        let child = h.__zr_lock().unwrap();
        assert!(catch_unwind(AssertUnwindSafe(|| drop(alias.__zr_get_mut(&child)))).is_err());
        assert_eq!(*view, 1);
        drop(view);
        assert!(catch_unwind(AssertUnwindSafe(|| {
            let _body = child.__zr_body();
            *alias.__zr_get_mut(&child) += 2;
            panic!("falló el hijo");
        })).is_err());
        drop(child);
        assert!(!parent.__zr_key().__zr_any_poisoned());
        assert!(LockKey::__zr_keys(vec![y.__zr_read().__zr_target()]).__zr_any_poisoned());
        let strict = h.__zr_options(LockOptions {
            token: Some(parent.__zr_token()), poisoned_error: true, ..immediate()
        });
        assert_eq!(strict.__zr_lock().err(), Some("poisoned lock"));
        assert_eq!(*alias.__zr_get_mut(&parent), 3);
        thread::scope(|s| {
            s.spawn(|| {
                assert_eq!(Group::new(vec![alias.__zr_target()]).__zr_options(immediate())
                    .__zr_lock().err(), Some("lock is busy"));
                assert!(Group::new(vec![y.__zr_write().__zr_target()])
                    .__zr_options(immediate()).__zr_lock().is_ok());
            });
        });
    });
}

#[test]
fn marca_y_liberacion_sin_segunda_toma() {
    bounded(|| {
        let r = Ref::__zr_new(0);
        let alias = r.clone();
        let keys = LockKey::__zr_keys(vec![alias.__zr_read().__zr_target()]);
        for mode in [Mode::Read, Mode::Write] {
            assert!(catch_unwind(AssertUnwindSafe(|| {
                let p = r.__zr_lock(mode).unwrap();
                let _body = p.__zr_body();
                panic!("falló el cuerpo");
            })).is_err());
            assert_eq!(keys.__zr_any_poisoned(), mode == Mode::Write);
        }
        let strict = Group::new(keys.__zr_targets()).__zr_options(LockOptions {
            poisoned_error: true, ..immediate()
        });
        assert_eq!(strict.__zr_lock().err(), Some("poisoned lock"));
        assert!(r.__zr_lock(Mode::Write).is_ok());
        keys.__zr_clear_poison();
        assert!(strict.__zr_lock().is_ok());
    });
}

// Las dos orientaciones fuerzan el choque en el último destino sea cual
// sea el orden físico. El dueño corre en un hilo distinto del que prueba.
#[test]
fn inmediato_no_retiene_el_prefijo() {
    bounded(|| {
        let x = Ref::__zr_new(1);
        let y = Ref::__zr_new(2);
        for (free, busy) in [(&x, &y), (&y, &x)] {
            let owner = busy.__zr_lock(Mode::Write).unwrap();
            thread::scope(|s| {
                s.spawn(|| {
                    for target in [busy.__zr_read().__zr_target(), busy.__zr_write().__zr_target()] {
                        let g = Group::new(vec![free.__zr_write().__zr_target(), target])
                            .__zr_options(immediate());
                        assert_eq!(g.__zr_lock().err(), Some("lock is busy"));
                        assert!(Group::new(vec![free.__zr_write().__zr_target()])
                            .__zr_options(immediate()).__zr_lock().is_ok());
                    }
                });
            });
            drop(owner);
            assert!(Group::new(vec![busy.__zr_write().__zr_target()])
                .__zr_options(immediate()).__zr_lock().is_ok());
        }
    });
}

#[test]
fn ciclo_publica_todo_el_grupo_sin_suspender() {
    bounded(|| {
        let a = Ref::__zr_new(0);
        let b = Ref::__zr_new(0);
        let gate = Barrier::new(2);
        let run = |own: &Ref<i32>, other: &Ref<i32>| {
            let extra = Ref::__zr_new(0);
            let g = Group::new(vec![own.__zr_write().__zr_target(), extra.__zr_read().__zr_target()]);
            let _p = g.__zr_lock().unwrap();
            gate.wait();
            let mut nested = std::pin::pin!(other.__zr_lock_async(Mode::Write));
            match nested.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
                Poll::Ready(result) => result.err(),
                Poll::Pending => panic!("suspended while holding the lock group"),
            }
        };
        thread::scope(|s| {
            let left = s.spawn(|| run(&a, &b));
            let right = s.spawn(|| run(&b, &a));
            let errors = [left.join().unwrap(), right.join().unwrap()];
            assert_eq!(errors.into_iter().flatten().collect::<Vec<_>>(), ["deadlock between tasks"]);
        });
        assert!(a.__zr_lock(Mode::Write).is_ok());
        assert!(b.__zr_lock(Mode::Write).is_ok());
    });
}

// Ambas variantes de Signal se prueban con el mismo ejecutor.
struct Unpark(thread::Thread);
impl Wake for Unpark {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

#[test]
fn escritores_async_con_contencion() {
    bounded(|| {
        let x = Ref::__zr_new(0);
        let gate = Barrier::new(4);
        thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| {
                    let waker = Waker::from(Arc::new(Unpark(thread::current())));
                    let mut cx = Context::from_waker(&waker);
                    let mut task = std::pin::pin!(__zr_task(async {
                        let w = x.__zr_write();
                        let group = Group::new(vec![w.__zr_target()]);
                        for _ in 0..1000 {
                            let p = group.__zr_lock_async().await.unwrap();
                            *w.__zr_get_mut(&p) += 1;
                        }
                    }));
                    gate.wait();
                    while task.as_mut().poll(&mut cx).is_pending() {
                        thread::park();
                    }
                });
            }
        });
        assert_eq!(*x.__zr_lock(Mode::Read).unwrap().__zr_get(), 4000);
    });
}
