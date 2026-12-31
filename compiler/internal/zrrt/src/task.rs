//! Una identidad por ejecución de zerulean, independiente del hilo y de Tokio.

mod fast;
mod graph;
pub(crate) use fast::Route;

use crate::lock;
use crate::lock_word::{LockWord, Mode};
use crate::wait::{block, Deadline};
use std::cell::RefCell;
use std::future::{poll_fn, Future};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy)]
struct HeldEntry {
    addr: usize,
    mode: Mode,
}

#[derive(Default)]
pub(crate) struct Task {
    held: Mutex<Vec<HeldEntry>>,
    // Solo la tarea modifica sus permisos. El detector lee held bajo el
    // mutex y no consulta esta copia de !held.is_empty().
    registered: AtomicBool,
}

thread_local! {
    // Ejecución raíz de main o de un thread, también entre sondeos de fibras.
    static CURRENT: RefCell<Arc<Task>> = RefCell::default();
}

pub(crate) fn current() -> Arc<Task> {
    CURRENT.with(|slot| slot.borrow().clone())
}

pub(crate) fn is_current(task: &Arc<Task>) -> bool {
    CURRENT.with(|slot| Arc::ptr_eq(&slot.borrow(), task))
}

struct Restore(Arc<Task>);

impl Drop for Restore {
    fn drop(&mut self) {
        fast::publish();
        CURRENT.with(|slot| std::mem::swap(&mut *slot.borrow_mut(), &mut self.0));
    }
}

/// Envolver una vez el futuro raíz de cada Runnable o fiber, antes del primer
/// sondeo. Las llamadas y callbacks de la tarea heredan la identidad. Al salir
/// del poll, incluso con pánico, vuelve la tarea anterior del trabajador.
#[doc(hidden)]
pub async fn __zr_task<F: Future>(future: F) -> F::Output {
    let task = Arc::<Task>::default();
    let mut future = std::pin::pin!(future);
    poll_fn(|cx| {
        fast::publish();
        let _restore = Restore(CURRENT.with(|slot| slot.replace(task.clone())));
        future.as_mut().poll(cx)
    })
    .await
}

impl Task {
    pub(crate) fn has_permissions(&self) -> bool {
        // La espera bloqueante puede publicar la arista inmediatamente.
        fast::publish();
        self.registered.load(Relaxed)
    }

    // Sin token, incluso una segunda lectura de la misma tarea es reentrada.
    // Reservar antes de tomar la palabra: después solo queda publicar la dirección.
    pub(crate) fn try_take(
        &self,
        addr: usize,
        mode: Mode,
        take: impl FnOnce() -> bool,
    ) -> Result<bool, &'static str> {
        let mut held = self.held.lock().unwrap();
        if held.iter().any(|h| h.addr == addr) {
            return Err("task would deadlock with itself");
        }
        held.reserve(1);
        if !take() {
            return Ok(false);
        }
        held.push(HeldEntry { addr, mode });
        self.registered.store(true, Relaxed);
        Ok(true)
    }
}

// El primer intento ya falló. Sin candados tomados, la tarea cede su hilo.
// Con uno en la mano lo bloquea: así quien tiene un candado siempre está
// corriendo, nunca aparcado, y no puede dejar sin hilo a quien lo espera.
pub(crate) async fn wait_async(word: &LockWord, mode: Mode, waited: bool) -> Result<(), &'static str> {
    if !current().has_permissions() {
        let registration = lock::register(word);
        if word.busy(mode, waited) {
            registration.wait_async().await;
        }
        return Ok(());
    }
    wait(word, mode, waited)
}

pub(crate) fn wait(word: &LockWord, mode: Mode, waited: bool) -> Result<(), &'static str> {
    let task = current();
    if !task.has_permissions() {
        let registration = lock::register(word);
        if word.busy(mode, waited) {
            registration.wait();
        }
        return Ok(());
    }
    block(graph::wait(task, word, mode))
}

pub(crate) fn holding() -> bool {
    current().has_permissions()
}

// Como wait, con el plazo de una entrada con condición. También vence
// mientras el hilo está bloqueado por tener otro candado en la mano.
pub(crate) async fn wait_until(
    word: &LockWord,
    mode: Mode,
    waited: bool,
    deadline: Deadline<'_>,
) -> Result<(), &'static str> {
    if holding() {
        return block(deadline.wait(graph::wait(current(), word, mode)));
    }
    deadline.wait(wait_async(word, mode, waited)).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::refs::{Mode, Ref};
    use std::task::{Context, Waker};
    use std::thread;

    #[test]
    fn la_espera_migra_con_su_tarea_y_la_tarea_se_retira() {
        let r = Ref::__zr_new(0);
        let root = current();
        let p = r.__zr_lock(Mode::Write).unwrap();
        let mut future = Box::pin(__zr_task(async {
            let before = current();
            let p = r.__zr_lock_async(Mode::Read).await.unwrap();
            assert!(Arc::ptr_eq(&before, &current()));
            assert!(r.__zr_lock(Mode::Read).is_err());
            drop(p);
            Arc::downgrade(&before)
        }));
        let mut cx = Context::from_waker(Waker::noop());
        assert!(future.as_mut().poll(&mut cx).is_pending());
        assert!(Arc::ptr_eq(&root, &current()));
        drop(p);
        thread::scope(|scope| {
            scope.spawn(move || {
                let worker = current();
                let mut cx = Context::from_waker(Waker::noop());
                let std::task::Poll::Ready(weak) = future.as_mut().poll(&mut cx) else {
                    panic!("wakeup lost while changing threads");
                };
                assert!(Arc::ptr_eq(&worker, &current()));
                drop(future);
                assert!(weak.upgrade().is_none());
            });
        });
    }

    #[test]
    fn muchas_tareas_cortas_no_dejan_registro() {
        let r = Ref::__zr_new(0);
        let mut cx = Context::from_waker(Waker::noop());
        for _ in 0..4096 {
            let mut future = Box::pin(__zr_task(async {
                let _p = r.__zr_lock(Mode::Read).unwrap();
                Arc::downgrade(&current())
            }));
            let std::task::Poll::Ready(weak) = future.as_mut().poll(&mut cx) else {
                panic!("task is not contended");
            };
            drop(future);
            assert!(weak.upgrade().is_none());
        }
    }
}
