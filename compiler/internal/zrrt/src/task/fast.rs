//! Solo una tarea que espera puede cerrar un ciclo. Hasta que pida otro
//! candado, su primera toma puede quedar fuera del registro del detector.
//! Los préstamos siguen en la misma Acquisition incluso al publicar.

use super::{current, HeldEntry, LockWord, Mode, Task};
use std::cell::RefCell;
use std::sync::atomic::Ordering::Relaxed;

thread_local! {
    // Siempre pertenece a CURRENT. Publicar antes de sustituir la tarea
    // deja libre el vector para otra fibra y permite soltar más tarde un
    // permiso devuelto por poll, incluso fuera del contexto que lo tomó.
    static LOCAL: RefCell<Vec<HeldEntry>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn publish() {
    LOCAL.with(|slot| {
        let mut local = slot.borrow_mut();
        if !local.is_empty() {
            let task = current();
            let mut held = task.held.lock().unwrap();
            debug_assert!(held.is_empty());
            held.append(&mut local);
            task.registered.store(true, Relaxed);
        }
    });
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Route {
    Fast,
    Registered,
    Nested,
}

impl Task {
    // Decidir una sola vez para todo el grupo ya normalizado. Tomar un
    // prefijo no da prioridad al resto de los destinos sobre la fila.
    pub(crate) fn route(&self, eligible: bool) -> Route {
        publish();
        if self.registered.load(Relaxed) {
            Route::Nested
        } else if eligible && !cfg!(feature = "slow-locks") {
            Route::Fast
        } else {
            Route::Registered
        }
    }

    pub(crate) fn remove(&self, addr: usize) {
        if self.registered.load(Relaxed) {
            let mut held = self.held.lock().unwrap();
            held.retain(|h| h.addr != addr);
            self.registered.store(!held.is_empty(), Relaxed);
        } else {
            LOCAL.with(|slot| slot.borrow_mut().retain(|h| h.addr != addr));
        }
    }
}

impl Route {
    pub(crate) fn take(
        self, task: &Task, word: &LockWord, mode: Mode, waited: bool,
    ) -> Result<bool, &'static str> {
        let addr = word as *const LockWord as usize;
        if self == Self::Fast {
            return Ok(try_fast(word, HeldEntry { addr, mode }));
        }
        // El lector anidado no cede el turno a un escritor en fila,
        // ni siquiera en el primer intento o con entrada inmediata.
        task.try_take(addr, mode, || word.try_acquire(mode, waited || self == Self::Nested))
    }
}

fn try_fast(word: &LockWord, entry: HeldEntry) -> bool {
    LOCAL.with(|slot| {
        let mut local = slot.borrow_mut();
        local.reserve(1);
        if !word.try_acquire(entry.mode, false) {
            return false;
        }
        local.push(entry);
        true
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::refs::{Group, LockOptions, Ref};
    use crate::task::__zr_task;
    use std::future::Future;
    use std::task::{Context, Poll, Waker};

    fn counts() -> (usize, usize) {
        let local = LOCAL.with(|slot| slot.borrow().len());
        let task = current();
        let held = task.held.lock().unwrap();
        assert_eq!(task.registered.load(Relaxed), !held.is_empty());
        (local, held.len())
    }

    fn first(n: usize) -> (usize, usize) {
        if cfg!(feature = "slow-locks") { (0, n) } else { (n, 0) }
    }

    #[test]
    fn publica_la_primera_toma_al_pedir_otra() {
        let x = Ref::__zr_new(0);
        let y = Ref::__zr_new(1);
        let p = x.__zr_write().__zr_lock().unwrap();
        let mut v = p.__zr_get_mut();
        assert_eq!(counts(), first(1));
        let q = y.__zr_read().__zr_lock().unwrap();
        assert_eq!(counts(), (0, 2));
        *v += *q.__zr_get();
        drop(q);
        assert_eq!(counts(), (0, 1));
        drop(v);
        drop(p);
        assert_eq!(counts(), (0, 0));
        let _again = x.__zr_read().__zr_lock().unwrap();
        assert_eq!(counts(), first(1));
    }

    #[test]
    fn publica_el_grupo_completo_al_reentrar_con_token() {
        let x = Ref::__zr_new(0);
        let y = Ref::__zr_new(1);
        let outer = Group::new(vec![x.__zr_write().__zr_target(), y.__zr_read().__zr_target()]);
        let p = outer.__zr_lock().unwrap();
        assert_eq!(counts(), first(2));
        let inner = Group::new(vec![x.__zr_read().__zr_target()]).__zr_options(LockOptions {
            token: Some(p.__zr_token()), ..Default::default()
        });
        let child = inner.__zr_lock().unwrap();
        assert_eq!(counts(), (0, 2));
        drop(child);
        drop(inner);
        assert_eq!(counts(), (0, 2));
        drop(p);
        assert_eq!(counts(), (0, 0));
        let _p = outer.__zr_lock_until(Some(0), |_| {
            assert_eq!(counts(), (0, 2));
            true
        }).unwrap();
    }

    #[test]
    fn al_cambiar_de_fibra_publica_solo_lo_de_la_tarea_saliente() {
        let x = Ref::__zr_new(0);
        let y = Ref::__zr_new(1);
        let p = x.__zr_read().__zr_lock().unwrap();
        assert_eq!(counts(), first(1));
        let mut future = std::pin::pin!(__zr_task(async {
            assert_eq!(counts(), (0, 0));
            let q = y.__zr_write().__zr_lock().unwrap();
            assert_eq!(counts(), first(1));
            q
        }));
        let mut cx = Context::from_waker(Waker::noop());
        let Poll::Ready(q) = future.as_mut().poll(&mut cx) else { panic!() };
        assert_eq!(counts(), (0, 1));
        drop(q);
        assert_eq!(counts(), (0, 1));
        drop(p);
        assert_eq!(counts(), (0, 0));
    }
}
