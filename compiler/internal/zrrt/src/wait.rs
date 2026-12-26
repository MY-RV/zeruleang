//! La misma condición sirve para la espera bloqueante y la que suspende
//! solo la tarea. El registro es de un solo uso, incluso si el valor no cambió.

use crate::cancel::CancelToken;
use crate::lock::{register, Registration};
use std::collections::BTreeMap;
use std::future::{poll_fn, Future};
use std::sync::{Arc, Mutex, OnceLock};
use std::task::{Context, Poll, Wake, Waker};
use std::thread;
use std::time::{Duration, Instant};

fn prepare<'a, T>(target: &'a T, equal: &mut impl FnMut() -> bool) -> Option<Registration<'a>> {
    if !equal() {
        return None;
    }
    // Si el aviso se adelantó al registro, la segunda lectura ve el cambio.
    // Desde el registro, Signal conserva el aviso aunque aún no durmamos.
    let registration = register(target);
    equal().then_some(registration)
}

pub(crate) fn while_eq<T>(target: &T, mut equal: impl FnMut() -> bool) {
    while let Some(registration) = prepare(target, &mut equal) {
        registration.wait();
    }
}

pub(crate) async fn while_eq_async<T>(target: &T, mut equal: impl FnMut() -> bool) {
    while let Some(registration) = prepare(target, &mut equal) {
        registration.wait_async().await;
    }
}

pub(crate) fn block<F: Future>(future: F) -> F::Output {
    struct Unpark(thread::Thread);
    impl Wake for Unpark {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }
    let waker = Waker::from(Arc::new(Unpark(thread::current())));
    let mut future = std::pin::pin!(future);
    loop {
        if let Poll::Ready(result) = future.as_mut().poll(&mut Context::from_waker(&waker)) {
            return result;
        }
        thread::park();
    }
}

// Como Timer de backend/rust/time.go, un solo hilo perezoso para los dos
// ejecutores. El crate no depende del programa emitido ni de tokio::time.
fn now() -> u128 {
    static ORIGIN: OnceLock<Instant> = OnceLock::new();
    ORIGIN.get_or_init(Instant::now).elapsed().as_nanos()
}

pub(crate) const TIMEOUT: &str = "se acabó el tiempo";

#[derive(Clone, Copy)]
pub(crate) struct Deadline<'a> {
    limit: Limit,
    cancel: Option<&'a CancelToken>,
}

#[derive(Clone, Copy)]
enum Limit {
    Forever,
    Immediate,
    At(u128),
}

impl<'a> Deadline<'a> {
    // El plazo absoluto y la misma señal llegan a cada [lock] del grupo.
    pub(crate) fn new(nanos: Option<i128>) -> Self {
        let limit = match nanos {
            None => Limit::Forever,
            Some(n) if n <= 0 => Limit::Immediate,
            Some(n) => Limit::At(now() + n as u128),
        };
        Self { limit, cancel: None }
    }

    pub(crate) fn cancellable((nanos, token): &'a (Option<i128>, CancelToken)) -> Self {
        Self { cancel: Some(token), ..Self::new(*nanos) }
    }

    pub(crate) fn immediate(self) -> bool {
        matches!(self.limit, Limit::Immediate)
    }

    // Solo se consulta después de intentar entrar con todos los permisos.
    pub(crate) fn check_cancel(self) -> Result<(), &'static str> {
        if self.cancel.is_some_and(CancelToken::cancelled) {
            return Err(crate::cancel::CANCELLED);
        }
        Ok(())
    }

    pub(crate) fn check(self) -> Result<(), &'static str> {
        if matches!(self.limit, Limit::At(at) if now() >= at) {
            return Err(TIMEOUT);
        }
        Ok(())
    }

    pub(crate) async fn wait(
        self,
        future: impl Future<Output = Result<(), &'static str>>,
    ) -> Result<(), &'static str> {
        let wait = self.wait_limit(future);
        match self.cancel {
            Some(token) => token.__zr_wait(wait).await?,
            None => wait.await,
        }
    }

    async fn wait_limit(
        self,
        future: impl Future<Output = Result<(), &'static str>>,
    ) -> Result<(), &'static str> {
        let at = match self.limit {
            Limit::Forever => return future.await,
            Limit::Immediate => return Err(TIMEOUT),
            Limit::At(at) => at,
        };
        let mut future = std::pin::pin!(future);
        let mut timer = Timer(None);
        poll_fn(|cx| {
            // También al reanudar tras un aviso: h12, puede haber llegado tarde.
            if now() >= at {
                return Poll::Ready(Err(TIMEOUT));
            }
            if let Poll::Ready(result) = future.as_mut().poll(cx) {
                return Poll::Ready(result);
            }
            timer.arm(at, cx.waker());
            Poll::Pending
        }).await
    }
}

type TimerKey = (u128, u64);

struct Timers {
    next: u64,
    pending: BTreeMap<TimerKey, Waker>,
}

static TIMERS: Mutex<Timers> = Mutex::new(Timers { next: 0, pending: BTreeMap::new() });

fn timer_thread() -> &'static thread::Thread {
    static THREAD: OnceLock<thread::Thread> = OnceLock::new();
    THREAD.get_or_init(|| thread::spawn(run_timers).thread().clone())
}

fn run_timers() {
    loop {
        let mut queue = TIMERS.lock().unwrap();
        let Some((&key, _)) = queue.pending.first_key_value() else {
            drop(queue);
            thread::park();
            continue;
        };
        let left = key.0.saturating_sub(now());
        if left != 0 {
            drop(queue);
            thread::park_timeout(Duration::from_nanos(left.min(86_400_000_000_000) as u64));
            continue;
        }
        let waker = queue.pending.remove(&key).unwrap();
        drop(queue);
        if let Err(payload) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| waker.wake())) {
            std::mem::forget(payload);
        }
    }
}

struct Timer(Option<TimerKey>);

impl Timer {
    fn arm(&mut self, at: u128, waker: &Waker) {
        let worker = timer_thread();
        let waker = waker.clone();
        let mut queue = TIMERS.lock().unwrap();
        let key = *self.0.get_or_insert_with(|| {
            queue.next = queue.next.wrapping_add(1);
            (at, queue.next)
        });
        let old = queue.pending.insert(key, waker);
        drop(queue);
        if old.is_none() {
            worker.unpark();
        }
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        if let Some(key) = self.0 {
            let old = TIMERS.lock().unwrap().pending.remove(&key);
            if old.is_some() {
                timer_thread().unpark();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{atomic::Atomic, lock::waiting};
    use std::future::Future;
    use std::sync::atomic::{AtomicUsize, Ordering::*};
    use std::sync::{Arc, Barrier};
    use std::task::{Context, Wake, Waker};
    use std::thread;

    // Frenar justo después de la primera o segunda lectura. Para la tarea,
    // el aviso ya se dio antes de que el futuro pueda devolver Pending.
    #[test]
    fn cambio_antes_del_registro_o_antes_de_dormir() {
        for task in [false, true] {
            for pause_at in [1, 2] {
                let gate = Barrier::new(2);
                let value = Atomic::new(false);
                thread::scope(|scope| {
                    scope.spawn(|| {
                        let mut reads = 0;
                        let equal = || {
                            let old = value.get(Relaxed);
                            reads += 1;
                            if reads == pause_at {
                                gate.wait();
                                gate.wait();
                            }
                            !old
                        };
                        if task {
                            let mut future = std::pin::pin!(while_eq_async(&value, equal));
                            let mut cx = Context::from_waker(Waker::noop());
                            assert!(future.as_mut().poll(&mut cx).is_ready());
                        } else {
                            while_eq(&value, equal);
                        }
                    });
                    gate.wait();
                    value.set(true, Relaxed);
                    value.wake();
                    gate.wait();
                });
                assert_eq!(waiting(&value), 0);
            }
        }
    }

    #[test]
    fn un_aviso_por_lector_y_luego_todos() {
        const READERS: usize = 6;
        const ROUNDS: usize = 500;
        let value = Atomic::new(0usize);
        let gate = Barrier::new(READERS + 1);
        thread::scope(|scope| {
            for _ in 0..READERS {
                scope.spawn(|| {
                    for round in 0..ROUNDS {
                        let mut reads = 0;
                        while_eq(&value, || {
                            let old = value.get(Acquire);
                            reads += 1;
                            if reads == 2 {
                                gate.wait();
                            }
                            old == round
                        });
                        assert_eq!(value.get(Acquire), round + 1);
                        gate.wait();
                    }
                });
            }
            for round in 0..ROUNDS {
                gate.wait();
                value.set(round + 1, Release);
                value.wake();
                assert_eq!(waiting(&value), READERS - 1);
                value.wake();
                assert_eq!(waiting(&value), READERS - 2);
                value.wake_all();
                assert_eq!(waiting(&value), 0);
                gate.wait();
            }
        });
    }

    #[test]
    fn un_panico_en_la_segunda_lectura_retira_el_registro() {
        let target = 0u8;
        let result = std::panic::catch_unwind(|| {
            while_eq(&target, || {
                assert_eq!(waiting(&target), 0);
                true
            });
        });
        assert!(result.is_err());
        assert_eq!(waiting(&target), 0);
    }

    #[derive(Default)]
    struct Counter(AtomicUsize);

    impl Wake for Counter {
        fn wake(self: Arc<Self>) {
            self.0.fetch_add(1, Relaxed);
        }
    }

    // Se ejecuta con el Waker de std y con Notify al activar la feature tokio.
    #[test]
    fn cancelar_recomprobar_y_despertar_tareas() {
        let value = Atomic::new(false);
        let other = Atomic::new(false);
        let count = Arc::<Counter>::default();
        let waker = Waker::from(count.clone());
        let mut cx = Context::from_waker(&waker);
        let mut cancelled = Box::pin(value.wait_while_eq_async(false, SeqCst));
        let mut first = Box::pin(value.wait_while_eq_async(false, SeqCst));
        let mut second = Box::pin(value.wait_while_eq_async(false, SeqCst));
        assert!(cancelled.as_mut().poll(&mut cx).is_pending());
        assert!(first.as_mut().poll(&mut cx).is_pending());
        assert!(second.as_mut().poll(&mut cx).is_pending());
        drop(cancelled);
        assert_eq!(waiting(&value), 2);
        other.wake_all();
        assert_eq!(count.0.load(Relaxed), 0);
        value.wake();
        assert_eq!(count.0.load(Relaxed), 1);
        assert!(first.as_mut().poll(&mut cx).is_pending());
        assert_eq!(waiting(&value), 2);
        value.set(true, SeqCst);
        value.wake_all();
        assert_eq!(count.0.load(Relaxed), 3);
        assert!(first.as_mut().poll(&mut cx).is_ready());
        assert!(second.as_mut().poll(&mut cx).is_ready());
        assert_eq!(waiting(&value), 0);
    }

    // El aviso elige al registro más antiguo. Si ese no llega a dormir, le toca al siguiente.
    #[test]
    fn un_aviso_sin_usar_pasa_al_siguiente() {
        let value = Atomic::new(false);
        let count = Arc::<Counter>::default();
        let waker = Waker::from(count.clone());
        let mut cx = Context::from_waker(&waker);
        let unused = register(&value);
        let mut cancelled = Box::pin(value.wait_while_eq_async(false, SeqCst));
        let mut asleep = Box::pin(value.wait_while_eq_async(false, SeqCst));
        assert!(cancelled.as_mut().poll(&mut cx).is_pending());
        assert!(asleep.as_mut().poll(&mut cx).is_pending());
        value.set(true, SeqCst);
        value.wake();
        assert_eq!(count.0.load(Relaxed), 0);
        drop(unused);
        assert_eq!(count.0.load(Relaxed), 1);
        drop(cancelled);
        assert_eq!(count.0.load(Relaxed), 2);
        assert!(asleep.as_mut().poll(&mut cx).is_ready());
        assert_eq!(waiting(&value), 0);
    }
}
