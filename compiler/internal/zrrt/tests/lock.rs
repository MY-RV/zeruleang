use std::sync::{mpsc, Arc};
use std::thread;
use std::time::Duration;
use zrrt::lock::{register, wake_all};

#[test]
fn conserva_el_aviso_entre_el_registro_y_la_espera() {
    let target = Arc::new(0u8);
    let peer = target.clone();
    let (registered, did_register) = mpsc::channel();
    let (start_waiting, after_wake) = mpsc::channel();
    let (done, did_finish) = mpsc::channel();
    let worker = thread::spawn(move || {
        let waiting = register(&*peer);
        registered.send(()).unwrap();
        after_wake.recv().unwrap();
        waiting.wait();
        done.send(()).unwrap();
    });

    let timeout = Duration::from_secs(5);
    did_register.recv_timeout(timeout).unwrap();
    wake_all(&*target);
    start_waiting.send(()).unwrap();
    did_finish.recv_timeout(timeout).unwrap();
    worker.join().unwrap();
}

#[cfg(feature = "tokio")]
#[test]
fn despierta_futuros_registrados_en_la_dirección() {
    use std::future::Future;
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
    use std::task::{Context, Wake, Waker};

    #[derive(Default)]
    struct Counter(AtomicUsize);

    impl Wake for Counter {
        fn wake(self: Arc<Self>) {
            self.0.fetch_add(1, Relaxed);
        }
    }

    let target = 0u8;
    let other = 1u8;
    let count = Arc::<Counter>::default();
    let waker = Waker::from(count.clone());
    let mut context = Context::from_waker(&waker);
    let mut first = std::pin::pin!(register(&target).wait_async());
    let mut second = std::pin::pin!(register(&target).wait_async());
    let mut unrelated = std::pin::pin!(register(&other).wait_async());
    assert!(first.as_mut().poll(&mut context).is_pending());
    assert!(second.as_mut().poll(&mut context).is_pending());
    assert!(unrelated.as_mut().poll(&mut context).is_pending());

    wake_all(&target);
    assert_eq!(count.0.load(Relaxed), 2);
    assert!(first.as_mut().poll(&mut context).is_ready());
    assert!(second.as_mut().poll(&mut context).is_ready());
    assert!(unrelated.as_mut().poll(&mut context).is_pending());
}

#[cfg(feature = "tokio")]
#[test]
fn tokio_conserva_el_aviso_antes_del_primer_poll() {
    use std::future::Future;
    use std::task::{Context, Waker};

    let target = 0u8;
    let mut waiting = std::pin::pin!(register(&target).wait_async());
    wake_all(&target);

    let mut context = Context::from_waker(Waker::noop());
    assert!(waiting.as_mut().poll(&mut context).is_ready());
}

#[cfg(feature = "tokio")]
#[test]
fn tokio_avisa_a_todos_y_propaga_el_primer_panico() {
    use std::future::Future;
    use std::panic::{catch_unwind, panic_any};
    use std::task::{Context, Wake, Waker};

    struct SecondPanic;

    impl Drop for SecondPanic {
        fn drop(&mut self) {
            panic!("destructor del segundo pánico");
        }
    }

    enum PanickingWaker {
        First,
        Second,
    }

    impl Wake for PanickingWaker {
        fn wake(self: Arc<Self>) {
            match *self {
                Self::First => panic_any("primer despertador"),
                Self::Second => panic_any(SecondPanic),
            }
        }
    }

    let target = 0u8;
    let mut first = std::pin::pin!(register(&target).wait_async());
    let mut second = std::pin::pin!(register(&target).wait_async());
    let mut last = std::pin::pin!(register(&target).wait_async());
    let first_waker = Waker::from(Arc::new(PanickingWaker::First));
    let second_waker = Waker::from(Arc::new(PanickingWaker::Second));
    let mut first_context = Context::from_waker(&first_waker);
    let mut second_context = Context::from_waker(&second_waker);
    let mut last_context = Context::from_waker(Waker::noop());
    assert!(first.as_mut().poll(&mut first_context).is_pending());
    assert!(second.as_mut().poll(&mut second_context).is_pending());
    assert!(last.as_mut().poll(&mut last_context).is_pending());

    let panic = catch_unwind(|| wake_all(&target)).unwrap_err();
    assert_eq!(panic.downcast_ref::<&str>(), Some(&"primer despertador"));
    assert!(first.as_mut().poll(&mut first_context).is_ready());
    assert!(second.as_mut().poll(&mut second_context).is_ready());
    assert!(last.as_mut().poll(&mut last_context).is_ready());
}
