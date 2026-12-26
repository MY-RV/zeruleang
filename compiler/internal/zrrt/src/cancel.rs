//! Una familia comparte un índice plano. Las aristas son identificadores,
//! nunca dueños: ni cancelar ni soltar una cadena recorre la pila de Rust.

use crate::{lock, wait};
use std::collections::{BTreeMap, BTreeSet};
use std::future::{poll_fn, Future};
use std::sync::atomic::{AtomicBool, Ordering::{Acquire, Release}};
use std::sync::{Arc, Mutex, Weak};
use std::task::Poll;

pub const CANCELLED: &str = "la espera fue cancelada";

#[derive(Clone)]
#[repr(transparent)]
pub struct CancelToken(Arc<Handle>);

struct Handle {
    family: Arc<Mutex<Family>>,
    id: u64,
    cancelled: AtomicBool,
}

#[derive(Default)]
struct Family {
    next: u64,
    nodes: BTreeMap<u64, Node>,
}

struct Node {
    handle: Weak<Handle>,
    parent: Option<u64>,
    children: BTreeSet<u64>,
}

impl Drop for Handle {
    fn drop(&mut self) {
        let mut family = self.family.lock().unwrap();
        let Some(node) = family.nodes.remove(&self.id) else { return };
        // Los nietos aún vivos siguen recibiendo el aviso del abuelo.
        for child in &node.children {
            family.nodes.get_mut(child).unwrap().parent = node.parent;
        }
        if let Some(parent) = node.parent {
            let siblings = &mut family.nodes.get_mut(&parent).unwrap().children;
            siblings.remove(&self.id);
            siblings.extend(node.children);
        }
    }
}

impl CancelToken {
    pub fn new() -> Self {
        Self::insert(&Arc::default(), None)
    }

    pub fn child(&self) -> Self {
        Self::insert(&self.0.family, Some(self.0.id))
    }

    fn insert(family: &Arc<Mutex<Family>>, parent: Option<u64>) -> Self {
        let mut index = family.lock().unwrap();
        let id = index.next;
        index.next += 1;
        // La ausencia del padre bajo este mismo mutex significa que ya se canceló.
        let cancelled = if let Some(p) = parent {
            if let Some(node) = index.nodes.get_mut(&p) {
                node.children.insert(id);
                false
            } else {
                true
            }
        } else {
            false
        };
        let handle = Arc::new(Handle {
            family: family.clone(), id, cancelled: AtomicBool::new(cancelled),
        });
        if !cancelled {
            index.nodes.insert(id, Node {
                handle: Arc::downgrade(&handle), parent, children: BTreeSet::new(),
            });
        }
        Self(handle)
    }

    pub fn cancelled(&self) -> bool {
        self.0.cancelled.load(Acquire)
    }

    pub fn cancel(&self) {
        let mut wake = Vec::new();
        {
            let mut family = self.0.family.lock().unwrap();
            let Some(root) = family.nodes.remove(&self.0.id) else { return };
            if let Some(parent) = root.parent {
                family.nodes.get_mut(&parent).unwrap().children.remove(&self.0.id);
            }
            let mut pending = vec![root];
            while let Some(node) = pending.pop() {
                if let Some(handle) = node.handle.upgrade() {
                    handle.cancelled.store(true, Release);
                    wake.push(handle);
                }
                for id in node.children {
                    pending.push(family.nodes.remove(&id).unwrap());
                }
            }
        }
        // Tanto un despertador como el último Drop pueden volver a entrar.
        lock::wake_many(wake.iter().map(|h| &h.cancelled));
    }

    // El registro de while_eq_async comprueba otra vez después de inscribirse
    // y se retira al soltar el futuro, incluso si ganó el resultado o el plazo.
    pub async fn __zr_wait<F: Future>(&self, future: F) -> Result<F::Output, &'static str> {
        let mut future = std::pin::pin!(future);
        let mut notice = std::pin::pin!(wait::while_eq_async(&self.0.cancelled, || !self.cancelled()));
        poll_fn(|cx| {
            // Incluso al ver la señal se prueba el resultado una última vez.
            let cancelled = notice.as_mut().poll(cx).is_ready();
            match future.as_mut().poll(cx) {
                Poll::Ready(value) => Poll::Ready(Ok(value)),
                Poll::Pending if cancelled => Poll::Ready(Err(CANCELLED)),
                Poll::Pending => Poll::Pending,
            }
        }).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::{pending, ready};
    use std::task::{Context, Wake, Waker};

    #[test]
    fn cien_mil_esperas_e_hijos_no_dejan_entradas() {
        let parent = CancelToken::new();
        let mut cx = Context::from_waker(Waker::noop());
        for _ in 0..100_000 {
            let child = parent.child();
            let weak = Arc::downgrade(&child.0);
            drop(child);
            assert!(weak.upgrade().is_none());

            let mut first = true;
            let result = poll_fn(|_| {
                if std::mem::take(&mut first) { Poll::Pending } else { Poll::Ready(42) }
            });
            let mut f = Box::pin(parent.__zr_wait(result));
            assert!(f.as_mut().poll(&mut cx).is_pending());
            assert_eq!(lock::waiting(&parent.0.cancelled), 1);
            assert_eq!(f.as_mut().poll(&mut cx), Poll::Ready(Ok(42)));
            assert_eq!(lock::waiting(&parent.0.cancelled), 0);
        }
        let index = parent.0.family.lock().unwrap();
        assert_eq!(index.nodes.len(), 1);
        assert!(index.nodes[&parent.0.id].children.is_empty());
    }

    #[test]
    fn cancelar_y_soltar_cadenas_profundas() {
        for cancel in [false, true] {
            let root = CancelToken::new();
            let mut chain = vec![root.clone()];
            for _ in 0..100_000 {
                chain.push(chain.last().unwrap().child());
            }
            if cancel {
                root.cancel();
                assert!(chain.last().unwrap().cancelled());
            }
            drop(chain);
            assert_eq!(root.0.family.lock().unwrap().nodes.len(), if cancel { 0 } else { 1 });
        }
    }

    struct Reenter(CancelToken);

    impl Wake for Reenter {
        fn wake(self: Arc<Self>) {
            assert!(self.0.child().cancelled());
            self.0.cancel();
        }
    }

    #[test]
    fn aviso_reentrante_y_preferencia_del_resultado() {
        let root = CancelToken::new();
        let child = root.child().child();
        let waker = Waker::from(Arc::new(Reenter(root.clone())));
        let mut cx = Context::from_waker(&waker);
        let mut wait = Box::pin(child.__zr_wait(pending::<()>()));
        assert!(wait.as_mut().poll(&mut cx).is_pending());
        root.cancel();
        assert_eq!(wait.as_mut().poll(&mut cx), Poll::Ready(Err(CANCELLED)));
        assert_eq!(wait::block(child.__zr_wait(ready(42))), Ok(42));
    }
}
