//! Caja compartida y permiso de bloque. La caja y su palabra son privadas:
//! no se puede obtener otro candado para la misma caja por la ruta de @.
//!
//! ```compile_fail
//! let r = zrrt::refs::Ref::__zr_new(0);
//! let _ = &r.0.word;
//! ```
//!
//! El préstamo no sobrevive al permiso, ni el permiso a la manija prestada.
//!
//! ```compile_fail
//! use zrrt::refs::{Mode, Ref};
//! let r = Ref::__zr_new(0);
//! let p = r.__zr_lock(Mode::Write).unwrap();
//! let mut v = p.__zr_get_mut();
//! drop(p);
//! *v = 1;
//! ```
//!
//! ```compile_fail
//! use zrrt::refs::{Mode, Ref};
//! let r = Ref::__zr_new(0);
//! let p = r.__zr_lock(Mode::Read).unwrap();
//! drop(r);
//! drop(p);
//! ```
//!
//! ```compile_fail
//! use zrrt::refs::{Mode, Ref};
//! let r = Ref::__zr_new(0);
//! let p = r.__zr_lock(Mode::Write).unwrap();
//! std::thread::scope(|s| { s.spawn(move || drop(p)); });
//! ```
//!
//! La caja admite valores locales, pero solo se comparte si T es Send + Sync.
//!
//! ```compile_fail
//! let r = zrrt::refs::Ref::__zr_new(std::cell::Cell::new(0));
//! std::thread::spawn(move || drop(r));
//! ```

pub use crate::lock_word::Mode;
use crate::{lock, lock_word::LockWord, task, wait};
use std::cell::{RefCell, UnsafeCell};
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;

// La dirección de la caja es la de su palabra, nunca la del contenido.
#[repr(C)]
struct RefBox<T> {
    word: LockWord,
    value: ManuallyDrop<UnsafeCell<T>>,
}

// SAFETY: la palabra excluye escritores concurrentes y lectores con escritor.
// Compartir permite leer T en paralelo y transferirlo mediante una escritura.
unsafe impl<T: Send + Sync> Sync for RefBox<T> {}

impl<T> RefBox<T> {
    fn addr(&self) -> usize {
        self as *const Self as usize
    }
}

impl<T> Drop for RefBox<T> {
    fn drop(&mut self) {
        // Incluso si T falla al destruirse, retirar las esperas interiores
        // después de su destructor y antes de devolver la reserva del Arc.
        struct Cleanup(usize, usize);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                lock::freed(self.0, self.1);
            }
        }
        let _cleanup = Cleanup(self.addr(), std::mem::size_of::<Self>());
        // SAFETY: el último Arc tiene acceso exclusivo. ManuallyDrop impide
        // que Rust vuelva a destruir el valor, también durante un pánico.
        unsafe { ManuallyDrop::drop(&mut self.value) };
    }
}

#[doc(hidden)]
pub struct Ref<T>(Arc<RefBox<T>>);

impl<T> Clone for Ref<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T> Ref<T> {
    #[doc(hidden)]
    pub fn __zr_new(value: T) -> Self {
        Self(Arc::new(RefBox {
            word: LockWord::default(),
            value: ManuallyDrop::new(UnsafeCell::new(value)),
        }))
    }

    #[doc(hidden)]
    pub fn __zr_same_box(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    fn try_lock(&self, mode: Mode, waited: bool) -> Result<Option<Permit<'_, T>>, &'static str> {
        let task = task::current();
        if !task.try_take(self.0.addr(), || self.0.word.try_acquire(mode, waited))? {
            return Ok(None);
        }
        Ok(Some(Permit {
            boxed: &self.0,
            mode,
            task,
            loans: RefCell::new(()),
            _local: PhantomData,
        }))
    }

    /// Solo para el camino bloqueante de un hilo dedicado.
    #[doc(hidden)]
    pub fn __zr_lock(&self, mode: Mode) -> Result<Permit<'_, T>, &'static str> {
        if let Some(permit) = self.try_lock(mode, false)? {
            return Ok(permit);
        }
        let word = &self.0.word;
        let _queued = word.queue(mode);
        let mut checks = 0;
        loop {
            wait::while_eq(word, || busy(word, mode, &mut checks));
            if let Some(permit) = self.try_lock(mode, true)? {
                return Ok(permit);
            }
        }
    }

    /// Para async y fiber. Solo la espera puede migrar, nunca el permiso.
    #[doc(hidden)]
    pub async fn __zr_lock_async(&self, mode: Mode) -> Result<Permit<'_, T>, &'static str> {
        if let Some(permit) = self.try_lock(mode, false)? {
            return Ok(permit);
        }
        let word = &self.0.word;
        let _queued = word.queue(mode);
        let mut checks = 0;
        loop {
            wait::while_eq_async(word, || busy(word, mode, &mut checks)).await;
            if let Some(permit) = self.try_lock(mode, true)? {
                return Ok(permit);
            }
        }
    }
}

// wait comprueba antes y después de registrarse. Desde la tercera vez ya durmió.
fn busy(word: &LockWord, mode: Mode, checks: &mut u32) -> bool {
    *checks = checks.saturating_add(1);
    word.busy(mode, *checks > 2)
}

pub type Seen<'a, T> = std::cell::Ref<'a, T>;
pub type Held<'a, T> = std::cell::RefMut<'a, T>;

/// El permiso cubre una sola caja y se suelta al salir del bloque. El contador
/// de préstamos pertenece al permiso. Una reentrada futura con token deberá
/// compartir este mismo contador con el padre.
#[doc(hidden)]
pub struct Permit<'a, T> {
    boxed: &'a RefBox<T>,
    mode: Mode,
    task: Arc<task::Task>,
    loans: RefCell<()>,
    _local: PhantomData<*const ()>,
}

impl<T> Permit<'_, T> {
    fn check_task(&self) {
        assert!(
            Arc::ptr_eq(&self.task, &task::current()),
            "permiso de otra tarea"
        );
    }

    #[doc(hidden)]
    pub fn __zr_get(&self) -> Seen<'_, T> {
        self.check_task();
        let loan = self.loans.try_borrow().expect("ya hay un préstamo exclusivo");
        Seen::map(loan, |_| {
            // SAFETY: el permiso mantiene la caja viva y excluye otros
            // escritores. El préstamo de loans impide escribir por este permiso.
            unsafe { &*self.boxed.value.get() }
        })
    }

    #[doc(hidden)]
    pub fn __zr_get_mut(&self) -> Held<'_, T> {
        self.check_task();
        assert!(
            self.mode == Mode::Write,
            "un permiso de lectura no permite escribir"
        );
        let loan = self.loans.try_borrow_mut().expect("ya hay otro préstamo vivo");
        Held::map(loan, |_| {
            // SAFETY: el escritor es único y try_borrow_mut excluye todo otro
            // préstamo de este permiso hasta que se suelte el Held.
            unsafe { &mut *self.boxed.value.get() }
        })
    }
}

impl<T> Drop for Permit<'_, T> {
    fn drop(&mut self) {
        self.task.remove(self.boxed.addr());
        let release = || self.boxed.word.release(self.mode);
        if std::thread::panicking() {
            // La palabra ya está libre cuando se invoca al primer despertador.
            // Su fallo no debe abortar el proceso ni sustituir al fallo original.
            if let Err(payload) = catch_unwind(AssertUnwindSafe(release)) {
                std::mem::forget(payload);
            }
        } else {
            release();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::Future;
    use std::mem::{size_of, size_of_val};
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
    use std::task::{Context, Waker};

    #[test]
    fn palabra_fija_direccion_estable_y_una_destruccion() {
        struct Value(Arc<AtomicUsize>);

        impl Drop for Value {
            fn drop(&mut self) {
                self.0.fetch_add(1, Relaxed);
            }
        }

        assert_eq!(size_of::<LockWord>(), 8);
        assert_eq!(size_of::<RefBox<()>>(), 8);
        assert_eq!(size_of::<RefBox<u64>>(), 16);
        let drops = Arc::<AtomicUsize>::default();
        let r = Ref::__zr_new(Value(drops.clone()));
        let addr = r.0.addr();
        assert_eq!(addr, &r.0.word as *const LockWord as usize);
        let p = r.__zr_lock(Mode::Write).unwrap();
        let value = {
            let held = p.__zr_get_mut();
            &*held as *const Value as usize
        };
        assert_ne!(addr, value);
        let handles = vec![r.clone(); 4096];
        assert_eq!(Arc::strong_count(&r.0), handles.len() + 1);
        drop(p);
        drop(r);
        for handle in &handles {
            assert!(handles[0].__zr_same_box(handle));
            assert_eq!(handle.0.addr(), addr);
            assert_eq!(size_of_val(&handle.0.word), 8);
            let p = handle.__zr_lock(Mode::Read).unwrap();
            assert_eq!(&*p.__zr_get() as *const Value as usize, value);
        }
        assert_eq!(drops.load(Relaxed), 0);
        drop(handles);
        assert_eq!(drops.load(Relaxed), 1);
    }

    // h07: tanto antes del aviso como después, descartar el futuro no deja
    // una espera en la cola ni un permiso tomado por la tarea.
    #[test]
    fn cancelar_una_adquisicion_pendiente() {
        let r = Ref::__zr_new(0);
        let mut cx = Context::from_waker(Waker::noop());
        for _ in 0..100 {
            let p = r.__zr_lock(Mode::Write).unwrap();
            let mut a = Box::pin(task::__zr_task(r.__zr_lock_async(Mode::Read)));
            let mut b = Box::pin(task::__zr_task(r.__zr_lock_async(Mode::Write)));
            assert!(a.as_mut().poll(&mut cx).is_pending());
            assert!(b.as_mut().poll(&mut cx).is_pending());
            assert_eq!(lock::waiting(&r.0.word), 2);
            drop(a);
            assert_eq!(lock::waiting(&r.0.word), 1);
            drop(p);
            drop(b);
            assert_eq!(lock::waiting(&r.0.word), 0);
            assert!(r.try_lock(Mode::Write, false).unwrap().is_some());
        }
    }
}
