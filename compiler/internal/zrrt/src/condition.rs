//! Entrada protegida. Una vuelta nunca conserva el permiso al dormir.

use super::{task, Group, GroupPermit, GroupRead, Mode, RefLock, Round};
use crate::lock::Watching;
use crate::lock_word::LockWord;
use crate::wait::{block, Deadline, TIMEOUT};

// También cubre el prefijo de una ronda incompleta, la marca y el pánico
// de la condición. Solo un permiso entregado al cuerpo publica escrituras.
pub(super) struct Attempt<'a>(pub(super) GroupPermit<'a>);

impl<'a> Attempt<'a> {
    pub(super) fn accept(mut self) -> GroupPermit<'a> {
        GroupPermit {
            held: std::mem::take(&mut self.0.held),
            targets: self.0.targets,
            parent: self.0.parent,
            task: self.0.task.clone(),
            token: std::mem::take(&mut self.0.token),
        }
    }
}

impl Drop for Attempt<'_> {
    fn drop(&mut self) {
        for held in &self.0.held {
            // Lo que presta el token lo tomó un lock de arriba, que sí pudo
            // escribir: su versión no es de este intento.
            if held.mode == Mode::Write && held.own {
                held.word.discard_write();
            }
        }
    }
}

/// La condición no recibe el permiso que acepta __zr_get_mut.
///
/// ```compile_fail
/// use zrrt::refs::{Group, Ref};
/// let r = Ref::__zr_new(0);
/// let w = r.__zr_write();
/// let g = Group::new(vec![w.__zr_target()]);
/// let _ = g.__zr_lock_until(None, |view| {
///     *w.__zr_get_mut(view) = 1;
///     true
/// });
/// ```
pub struct View<'p, 'a>(pub(super) &'p GroupPermit<'a>);

impl View<'_, '_> {
    pub fn __zr_get<'b, T>(&'b self, port: &'b RefLock<T>) -> GroupRead<'b, T> {
        port.__zr_get(self.0)
    }
}

const HOLDING: &str = "no se espera una condición con otro candado tomado";

type Watch<'a> = Vec<(&'a LockWord, u64)>;

fn watch_of<'a>(permit: &GroupPermit<'a>) -> Watch<'a> {
    permit.held.iter().map(|p| (p.word, p.word.version())).collect()
}

pub(super) async fn wait_change(watch: &[(&LockWord, u64)]) -> Result<(), &'static str> {
    loop {
        let watching = Watching::new(watch.iter().map(|&(word, _)| word));
        if watch.iter().any(|&(word, version)| word.watch() != version) {
            return Ok(());
        }
        watching.wait().await;
        // Puede llegar el aviso de una suelta que ya vimos al tomar la
        // foto, si el escritor tardó en retirar la cola del registro.
        if watch.iter().any(|&(word, version)| word.version() != version) {
            return Ok(());
        }
    }
}

enum Probe<'a> {
    Ready(GroupPermit<'a>),
    Retry(Retry<'a>),
}

enum Retry<'a> {
    Busy(usize),
    Change(Watch<'a>),
}

// Mantener los guardianes locales fuera del futuro suspendible.
fn probe<'a>(
    group: &'a Group<'_>,
    waited: Option<usize>,
    deadline: Deadline<'_>,
    condition: &mut impl FnMut(&View<'_, '_>) -> bool,
) -> Result<Probe<'a>, &'static str> {
    deadline.check()?;
    let attempt = match group.round(waited, true)? {
        Round::Wait(i) => return Ok(Probe::Retry(Retry::Busy(i))),
        Round::Ready(permit) => Attempt(permit),
    };
    deadline.check()?;
    let enter = condition(&View(&attempt.0));
    deadline.check()?;
    if enter {
        return Ok(Probe::Ready(attempt.accept()));
    }
    if deadline.immediate() {
        return Err(TIMEOUT);
    }
    Ok(Probe::Retry(Retry::Change(watch_of(&attempt.0))))
}

impl Group<'_> {
    pub fn __zr_lock_until(
        &self,
        timeout_ns: Option<i128>,
        condition: impl FnMut(&View<'_, '_>) -> bool,
    ) -> Result<GroupPermit<'_>, &'static str> {
        block(self.acquire_until(Deadline::new(timeout_ns), condition))
    }

    pub async fn __zr_lock_until_async(
        &self,
        timeout_ns: Option<i128>,
        condition: impl FnMut(&View<'_, '_>) -> bool,
    ) -> Result<GroupPermit<'_>, &'static str> {
        let deadline = Deadline::new(timeout_ns);
        self.acquire_until(deadline, condition).await
    }

    pub fn __zr_lock_until_cancel(
        &self,
        options: &(Option<i128>, crate::cancel::CancelToken),
        condition: impl FnMut(&View<'_, '_>) -> bool,
    ) -> Result<GroupPermit<'_>, &'static str> {
        block(self.__zr_lock_until_cancel_async(options, condition))
    }

    pub async fn __zr_lock_until_cancel_async(
        &self,
        options: &(Option<i128>, crate::cancel::CancelToken),
        condition: impl FnMut(&View<'_, '_>) -> bool,
    ) -> Result<GroupPermit<'_>, &'static str> {
        self.acquire_until(Deadline::cancellable(options), condition).await
    }

    // Los [lock] propios reciben el mismo Deadline, no otra duración.
    pub(crate) async fn acquire_until(
        &self,
        deadline: Deadline<'_>,
        mut condition: impl FnMut(&View<'_, '_>) -> bool,
    ) -> Result<GroupPermit<'_>, &'static str> {
        if self.targets.is_empty() {
            return Err("la condición necesita un destino con candado");
        }
        let mut waited = None;
        let mut queued = None;
        loop {
            let retry = match probe(self, waited, deadline, &mut condition)? {
                Probe::Ready(permit) => return Ok(permit),
                Probe::Retry(retry) => retry,
            };
            deadline.check_cancel()?;
            match retry {
                Retry::Busy(index) => {
                    if deadline.immediate() {
                        return Err(TIMEOUT);
                    }
                    let target = &self.targets[index];
                    let again = waited == Some(index);
                    if !again {
                        queued = Some(target.word().queue(target.mode));
                    }
                    task::wait_until(target.word(), target.mode, again, deadline).await?;
                    waited = Some(index);
                }
                Retry::Change(watch) => {
                    // Dormir aquí dejaría parados los candados de fuera, que
                    // quizá necesita quien haría verdadera la condición.
                    if task::holding() {
                        return Err(HOLDING);
                    }
                    // La preferencia del escritor acaba con la vuelta. Si
                    // siguiera en la fila bloquearía a lectores nuevos.
                    drop(queued.take());
                    waited = None;
                    deadline.wait(wait_change(&watch)).await?;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{lock, refs::{Ref, WordPermit}, task::__zr_task};
    use std::cell::Cell;
    use std::future::Future;
    use std::panic::{catch_unwind, AssertUnwindSafe};
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
    use std::sync::{mpsc, Arc};
    use std::task::{Context, Poll, Wake, Waker};
    use std::thread;
    use std::time::Duration;

    #[derive(Default)]
    struct Count(AtomicUsize);

    impl Wake for Count {
        fn wake(self: Arc<Self>) {
            self.0.fetch_add(1, Relaxed);
        }
    }

    #[test]
    fn cero_prueba_una_vez_y_entrega_el_mismo_permiso() {
        let r = Ref::__zr_new(1);
        let w = r.__zr_write();
        let group = Group::new(vec![w.__zr_target()]);
        let calls = Cell::new(0);
        let word = &r.boxed().word;
        for ns in [0, -1] {
            let failed = group.__zr_lock_until(Some(ns), |view| {
                calls.set(calls.get() + 1);
                *view.__zr_get(w.__zr_read()) == 2
            });
            assert_eq!(failed.err(), Some(TIMEOUT));
            assert_eq!(word.version(), 0);
            assert_eq!(lock::waiting(word), 0);
        }
        assert_eq!(calls.get(), 2);
        let p = group.__zr_lock_until(Some(0), |view| {
            *view.__zr_get(w.__zr_read()) == 1
        }).unwrap();
        assert_eq!(word.version(), 0);
        *w.__zr_get_mut(&p) += 1;
        drop(p);
        assert_eq!(word.version(), 1);
    }

    // h15. Incluso al volver a sondear las dos tareas, ni una suelta
    // de lectura ni la condición ajena generan un solo aviso o evaluación.
    #[test]
    fn dos_falsas_solo_despiertan_por_escritura() {
        let r = Ref::__zr_new(0);
        let g = Group::new(vec![r.__zr_write().__zr_target()]);
        let calls = Cell::new(0);
        let count = Arc::<Count>::default();
        let waker = Waker::from(count.clone());
        let mut cx = Context::from_waker(&waker);
        let attempt = |n| {
            let calls = &calls;
            let read = r.__zr_read();
            __zr_task(g.__zr_lock_until_async(None, move |v| {
                calls.set(calls.get() + 1);
                *v.__zr_get(read) == n
            }))
        };
        let mut a = Box::pin(attempt(1));
        let mut b = Box::pin(attempt(2));
        for _ in 0..3 {
            assert!(a.as_mut().poll(&mut cx).is_pending());
            assert!(b.as_mut().poll(&mut cx).is_pending());
            drop(r.__zr_read().__zr_lock().unwrap());
        }
        assert_eq!(calls.get(), 2);
        assert_eq!(count.0.load(Relaxed), 0);
        drop(r.__zr_write().__zr_lock().unwrap());
        assert_eq!(count.0.load(Relaxed), 2);
        assert!(a.as_mut().poll(&mut cx).is_pending());
        assert!(b.as_mut().poll(&mut cx).is_pending());
        assert_eq!(calls.get(), 4);
        assert_eq!(count.0.load(Relaxed), 2);
        drop((a, b));
        assert_eq!(lock::waiting(&r.boxed().word), 0);
    }

    // h24. Parar en el límite real entre la ronda y wait_change.
    #[test]
    fn escritura_antes_del_registro_y_antes_del_primer_poll() {
        let r = Ref::__zr_new(0);
        let g = Group::new(vec![r.__zr_write().__zr_target()]);
        let word = &r.boxed().word;
        let mut cx = Context::from_waker(Waker::noop());
        let Probe::Retry(Retry::Change(watch)) = probe(&g, None, Deadline::new(None), &mut |_| false).unwrap()
            else { panic!() };
        assert_eq!(lock::waiting(word), 0);
        drop(r.__zr_write().__zr_lock().unwrap());
        let mut change = std::pin::pin!(wait_change(&watch));
        assert!(matches!(change.as_mut().poll(&mut cx), Poll::Ready(Ok(()))));
        assert_eq!(lock::waiting(word), 0);

        let watching = Watching::new(std::iter::once(word));
        word.watch();
        drop(r.__zr_write().__zr_lock().unwrap());
        let mut change = std::pin::pin!(watching.wait());
        assert!(change.as_mut().poll(&mut cx).is_ready());
        assert_eq!(lock::waiting(word), 0);
    }

    #[test]
    fn cualquiera_despierta_y_la_marca_se_revisa_antes_de_repetir() {
        let a = Ref::__zr_new(0);
        let b = Ref::__zr_new(0);
        let g = Group::new(vec![a.__zr_write().__zr_target(), b.__zr_read().__zr_target()]);
        let strict = Group::new(g.targets.clone()).__zr_options(crate::refs::LockOptions {
            poisoned_error: true, ..Default::default()
        });
        let calls = Cell::new(0);
        let mut cx = Context::from_waker(Waker::noop());
        let mut f = Box::pin(__zr_task(strict.__zr_lock_until_async(None, |v| {
            calls.set(calls.get() + 1);
            *v.__zr_get(a.__zr_read()) + *v.__zr_get(b.__zr_read()) > 1
        })));
        assert!(f.as_mut().poll(&mut cx).is_pending());
        *b.__zr_write().__zr_lock().unwrap().__zr_get_mut() = 1;
        assert!(f.as_mut().poll(&mut cx).is_pending());
        assert_eq!(calls.get(), 2);
        assert!(catch_unwind(AssertUnwindSafe(|| {
            let p = a.__zr_write().__zr_lock().unwrap();
            let _body = p.__zr_body();
            *p.__zr_get_mut() = 1;
            panic!("escritor");
        })).is_err());
        assert!(matches!(f.as_mut().poll(&mut cx), Poll::Ready(Err("candado envenenado"))));
        assert_eq!(calls.get(), 2);
        assert_eq!(lock::waiting(&a.boxed().word), 0);
        assert_eq!(lock::waiting(&b.boxed().word), 0);
        assert!(g.__zr_lock_until(Some(0), |_| true).is_ok());
    }

    // h06 y h14.
    #[test]
    fn panico_de_condicion_y_despertador_no_dejan_permisos() {
        struct Broken;
        impl Wake for Broken {
            fn wake(self: Arc<Self>) { panic!("despertador roto") }
        }

        let a = Ref::__zr_new(0);
        let b = Ref::__zr_new(0);
        let g = Group::new(vec![a.__zr_write().__zr_target(), b.__zr_write().__zr_target()]);
        assert!(catch_unwind(AssertUnwindSafe(|| {
            let _ = g.__zr_lock_until(None, |_| panic!("condición"));
        })).is_err());
        assert_eq!(a.boxed().word.version(), 0);
        assert_eq!(b.boxed().word.version(), 0);
        let broken = Waker::from(Arc::new(Broken));
        let count = Arc::<Count>::default();
        let waker = Waker::from(count.clone());
        let mut first = Box::pin(__zr_task(g.__zr_lock_until_async(None, |_| false)));
        let mut last = Box::pin(__zr_task(g.__zr_lock_until_async(None, |_| false)));
        assert!(first.as_mut().poll(&mut Context::from_waker(&broken)).is_pending());
        assert!(last.as_mut().poll(&mut Context::from_waker(&waker)).is_pending());
        let p = g.__zr_lock().unwrap();
        assert!(catch_unwind(AssertUnwindSafe(|| drop(p))).is_err());
        assert!(count.0.load(Relaxed) > 0);
        drop((first, last));
        for t in &g.targets {
            assert_eq!(lock::waiting(t.word()), 0);
            assert_eq!(t.word().version(), 1);
        }
        let g = g.__zr_options(crate::refs::LockOptions {
            poisoned_error: true, ..Default::default()
        });
        assert!(g.__zr_lock_until(Some(0), |_| true).is_ok());
    }

    struct Ring(mpsc::Sender<()>);

    impl Wake for Ring {
        fn wake(self: Arc<Self>) {
            let _ = self.0.send(());
        }
    }

    #[test]
    fn cancelar_con_un_destino_ocupado_retira_la_fila_y_el_prefijo() {
        use crate::cancel::{CancelToken, CANCELLED};
        let a = Ref::__zr_new(0);
        let b = Ref::__zr_new(0);
        let g = Group::new(vec![a.__zr_write().__zr_target(), b.__zr_write().__zr_target()]);
        let word = g.targets[1].word();
        let held = WordPermit::try_take(word, Mode::Read, false, None).unwrap().unwrap();
        let options = (None, CancelToken::new());
        let (tx, rx) = mpsc::channel();
        let waker = Waker::from(Arc::new(Ring(tx)));
        let mut cx = Context::from_waker(&waker);
        let mut f = Box::pin(__zr_task(g.__zr_lock_until_cancel_async(&options, |_| panic!())));
        assert!(f.as_mut().poll(&mut cx).is_pending());
        assert_eq!(lock::waiting(word), 1);
        let token = options.1.clone();
        thread::spawn(move || token.cancel()).join().unwrap();
        rx.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(matches!(f.as_mut().poll(&mut cx), Poll::Ready(Err(CANCELLED))));
        assert_eq!(lock::waiting(word), 0);
        assert!(word.try_acquire(Mode::Read, false));
        word.release(Mode::Read);
        drop(held);
        assert!(g.__zr_lock_until(Some(0), |_| true).is_ok());
    }

    // h07 y h11. Mantener al dueño dentro hasta que el temporizador
    // despierte por sí solo a la otra tarea, sin soltar para que progrese.
    #[test]
    fn vence_en_el_primero_o_el_ultimo_y_se_retira_la_fila() {
        let a = Ref::__zr_new(0);
        let b = Ref::__zr_new(0);
        let g = Group::new(vec![a.__zr_write().__zr_target(), b.__zr_write().__zr_target()]);
        for t in &g.targets {
            let word = t.word();
            let parent = WordPermit::try_take(word, Mode::Read, false, None).unwrap().unwrap();
            let (tx, rx) = mpsc::channel();
            let waker = Waker::from(Arc::new(Ring(tx)));
            let mut cx = Context::from_waker(&waker);
            let attempt = |ns| __zr_task(g.__zr_lock_until_async(Some(ns), |_| panic!()));
            let mut zero = Box::pin(attempt(0));
            assert!(matches!(zero.as_mut().poll(&mut cx), Poll::Ready(Err(TIMEOUT))));
            let mut cancelled = Box::pin(attempt(60_000_000_000));
            assert!(cancelled.as_mut().poll(&mut cx).is_pending());
            drop(cancelled);
            assert_eq!(lock::waiting(word), 0);
            let mut f = Box::pin(attempt(50_000_000));
            assert!(f.as_mut().poll(&mut cx).is_pending());
            assert_eq!(lock::waiting(word), 1);
            assert!(!word.try_acquire(Mode::Read, false));
            for other in &g.targets {
                if !std::ptr::eq(other.word(), word) {
                    assert!(other.word().try_acquire(Mode::Read, false));
                    other.word().release(Mode::Read);
                    assert_eq!(other.word().version(), 0);
                }
            }
            rx.recv_timeout(Duration::from_secs(5)).unwrap();
            assert!(matches!(f.as_mut().poll(&mut cx), Poll::Ready(Err(TIMEOUT))));
            assert_eq!(lock::waiting(word), 0);
            assert!(word.try_acquire(Mode::Read, false));
            word.release(Mode::Read);
            drop(parent);
        }
    }

    #[test]
    fn cancelar_tras_un_aviso_retira_todos_los_destinos() {
        let a = Ref::__zr_new(0);
        let b = Ref::__zr_new(0);
        let g = Group::new(vec![a.__zr_write().__zr_target(), b.__zr_read().__zr_target()]);
        let mut cx = Context::from_waker(Waker::noop());
        for notified in [false, true] {
            let mut f = Box::pin(__zr_task(g.__zr_lock_until_async(None, |_| false)));
            assert!(f.as_mut().poll(&mut cx).is_pending());
            if notified {
                drop(a.__zr_write().__zr_lock().unwrap());
            }
            assert_eq!(lock::waiting(&b.boxed().word), 1);
            drop(f);
            assert_eq!(lock::waiting(&a.boxed().word), 0);
            assert_eq!(lock::waiting(&b.boxed().word), 0);
        }
    }

    // h12. El ejecutor reanuda tarde a la tarea, cuando ya coinciden
    // el aviso de escritura y el vencimiento.
    #[test]
    fn un_cambio_tardio_no_habilita_la_entrada() {
        let r = Ref::__zr_new(false);
        let g = Group::new(vec![r.__zr_write().__zr_target()]);
        let (tx, rx) = mpsc::channel();
        let waker = Waker::from(Arc::new(Ring(tx)));
        let mut cx = Context::from_waker(&waker);
        let calls = Cell::new(0);
        let mut f = Box::pin(__zr_task(g.__zr_lock_until_async(Some(50_000_000), |v| {
            calls.set(calls.get() + 1);
            *v.__zr_get(r.__zr_read())
        })));
        assert!(f.as_mut().poll(&mut cx).is_pending());
        rx.recv_timeout(Duration::from_secs(5)).unwrap();
        *r.__zr_write().__zr_lock().unwrap().__zr_get_mut() = true;
        assert!(matches!(f.as_mut().poll(&mut cx), Poll::Ready(Err(TIMEOUT))));
        assert_eq!(calls.get(), 1);
        assert_eq!(lock::waiting(&r.boxed().word), 0);
    }

    #[test]
    fn cambia_en_otro_hilo_y_entra_con_todo_tomado() {
        let a = Ref::__zr_new(0);
        let b = Ref::__zr_new(0);
        let g = Group::new(vec![a.__zr_write().__zr_target(), b.__zr_read().__zr_target()]);
        fn send(_: impl Send) {}
        send(g.__zr_lock_until_async(None, |_| true));
        let (tx, rx) = mpsc::channel();
        thread::scope(|scope| {
            let b = &b;
            scope.spawn(move || {
                rx.recv_timeout(Duration::from_secs(5)).unwrap();
                *b.__zr_write().__zr_lock().unwrap().__zr_get_mut() = 42;
            });
            let p = g.__zr_lock_until(Some(5_000_000_000), |view| {
                if *view.__zr_get(b.__zr_read()) == 0 {
                    tx.send(()).unwrap();
                    return false;
                }
                true
            }).unwrap();
            *a.__zr_write().__zr_get_mut(&p) = *b.__zr_read().__zr_get(&p);
            assert_eq!(*a.__zr_read().__zr_get(&p), 42);
        });
    }

    #[test]
    fn con_otro_candado_no_se_espera_y_el_plazo_vence() {
        let a = Ref::__zr_new(0);
        let b = Ref::__zr_new(0);
        let g = Group::new(vec![b.__zr_write().__zr_target()]);
        let mut cx = Context::from_waker(Waker::noop());
        let held = a.__zr_write().__zr_lock().unwrap();
        for ns in [None, Some(60_000_000_000)] {
            let failed = g.__zr_lock_until(ns, |_| false);
            assert_eq!(failed.err(), Some(HOLDING));
        }
        assert!(g.__zr_lock_until(None, |_| true).is_ok());
        let (enter, entered) = mpsc::channel();
        let (leave, left) = mpsc::channel();
        thread::scope(|scope| {
            let b = &b;
            scope.spawn(move || {
                let _busy = b.__zr_write().__zr_lock().unwrap();
                enter.send(()).unwrap();
                left.recv_timeout(Duration::from_secs(5)).unwrap();
            });
            entered.recv_timeout(Duration::from_secs(5)).unwrap();
            let mut f = std::pin::pin!(g.__zr_lock_until_async(Some(50_000_000), |_| panic!()));
            assert!(matches!(f.as_mut().poll(&mut cx), Poll::Ready(Err(TIMEOUT))));
            assert_eq!(lock::waiting(&b.boxed().word), 0);
            leave.send(()).unwrap();
        });
        drop(held);
    }

    // h09 durante la adquisición. Con un permiso previo, ni siquiera la
    // entrada async puede devolver Pending. El detector rompe un solo lado.
    #[test]
    fn ciclo_al_tomar_otro_destino_con_condicion() {
        let a = Ref::__zr_new(0);
        let b = Ref::__zr_new(0);
        let gate = Arc::new(std::sync::Barrier::new(2));
        let (tx, rx) = mpsc::channel();
        let mut workers = Vec::new();
        for (outer, inner) in [(a.clone(), b.clone()), (b, a)] {
            let gate = gate.clone();
            let tx = tx.clone();
            workers.push(thread::spawn(move || {
                let _held = outer.__zr_write().__zr_lock().unwrap();
                let g = Group::new(vec![inner.__zr_write().__zr_target()]);
                gate.wait();
                let mut f = std::pin::pin!(g.__zr_lock_until_async(None, |_| true));
                let mut cx = Context::from_waker(Waker::noop());
                let Poll::Ready(result) = f.as_mut().poll(&mut cx) else {
                    panic!("se suspendió con un permiso tomado");
                };
                tx.send(result.err()).unwrap();
            }));
        }
        let mut errors = Vec::new();
        for _ in 0..2 {
            if let Some(err) = rx.recv_timeout(Duration::from_secs(5)).unwrap() {
                errors.push(err);
            }
        }
        for worker in workers {
            worker.join().unwrap();
        }
        assert_eq!(errors, ["deadlock entre tareas"]);
    }
}
