//! Caja compartida y permiso de bloque. La caja y su palabra son privadas:
//! no se puede obtener otro candado para la misma caja por la ruta de @.
//!
//! ```compile_fail
//! let r = zrrt::refs::Ref::__zr_new(0);
//! let _ = &r.boxed().word;
//! ```
//!
//! Una vista no devuelve la escritura. El dato congelado solo se presta para leer.
//!
//! ```compile_fail
//! *zrrt::refs::IRef::__zr_new(1).__zr_get() = 2;
//! ```
//!
//! ```compile_fail
//! zrrt::refs::Ref::__zr_new(1).__zr_view().__zr_write();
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

#[path = "group.rs"]
mod group;
pub use group::{ActiveLock, Batch, Options, dynamic, dynamic_async, Group, GroupPermit, GroupRead, LockKey, LockOptions, LockToken, Target};
pub use crate::lock_word::Mode;
use crate::{lock, lock_word::LockWord, task};
use std::cell::{RefCell, UnsafeCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::mem::ManuallyDrop;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;

// La dirección de la caja es la de su palabra, nunca la del contenido.
#[repr(C)]
struct RefBox<T> {
    word: LockWord,
    value: UnsafeCell<T>,
}

// SAFETY: la palabra excluye escritores concurrentes y lectores con escritor.
// Compartir permite leer T en paralelo y transferirlo mediante una escritura.
unsafe impl<T: Send + Sync> Sync for RefBox<T> {}

impl<T> RefBox<T> {
    #[cfg(test)]
    fn addr(&self) -> usize {
        self as *const Self as usize
    }
}

// Ni un token ni una caja comparten identidad con uno anterior, incluso
// si código Rust olvida un permiso y el asignador reutiliza la dirección.
fn next_id() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed) // 64 bits no se agotan
}

// La identidad va tras la caja mutable. No agranda la manija ni el IRef.
#[repr(C)]
struct Stored<T, I = ()>(ManuallyDrop<T>, I);

impl<T, I> Stored<T, I> {
    fn new(value: T, id: I) -> Arc<Self> {
        Arc::new(Self(ManuallyDrop::new(value), id))
    }
}

impl<T, I> std::ops::Deref for Stored<T, I> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T, I> Drop for Stored<T, I> {
    fn drop(&mut self) {
        // Incluso si T falla al destruirse, retirar las esperas interiores
        // después de su destructor y antes de devolver la reserva del Arc.
        let _cleanup = lock::Retire(self as *mut Self as usize, std::mem::size_of::<Self>());
        // SAFETY: el último Arc tiene acceso exclusivo. ManuallyDrop impide
        // que Rust vuelva a destruir el valor, también durante un pánico.
        unsafe { ManuallyDrop::drop(&mut self.0) };
    }
}

// Cada manija conserva un solo Arc. Las portillas se prestan sin duplicarlo.
// Solo la construcción de Ref puede envolver una lectura con WriteLock.
enum Source<T> {
    Shared(Arc<Stored<RefBox<T>, u64>>),
    Frozen(Arc<Stored<T>>),
}

#[doc(hidden)]
pub struct RefLock<T>(Source<T>);

#[doc(hidden)]
pub struct WriteLock<T> {
    read: RefLock<T>,
}

#[doc(hidden)]
pub struct Ref<T> {
    write: WriteLock<T>,
}

#[doc(hidden)]
pub struct IRef<T> {
    read: RefLock<T>,
}

#[doc(hidden)]
pub struct VRef<T> {
    read: RefLock<T>,
}

// Ninguna de estas copias necesita T: Clone.
impl<T> Clone for RefLock<T> {
    fn clone(&self) -> Self {
        Self(match &self.0 {
            Source::Shared(b) => Source::Shared(b.clone()),
            Source::Frozen(b) => Source::Frozen(b.clone()),
        })
    }
}

impl<T> Clone for WriteLock<T> {
    fn clone(&self) -> Self {
        Self { read: self.read.clone() }
    }
}

impl<T> Clone for Ref<T> {
    fn clone(&self) -> Self {
        Self { write: self.write.clone() }
    }
}

impl<T> Clone for IRef<T> {
    fn clone(&self) -> Self {
        Self { read: self.read.clone() }
    }
}

impl<T> Clone for VRef<T> {
    fn clone(&self) -> Self {
        Self { read: self.read.clone() }
    }
}

#[doc(hidden)]
pub fn __zr_same_handle<T>(left: &T, right: &T) -> bool {
    std::ptr::eq(left, right)
}

impl<T> RefLock<T> {
    #[doc(hidden)]
    pub fn __zr_same_box(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Source::Shared(left), Source::Shared(right)) => Arc::ptr_eq(left, right),
            (Source::Frozen(left), Source::Frozen(right)) => Arc::ptr_eq(left, right),
            _ => false,
        }
    }
}

impl<T> WriteLock<T> {
    #[doc(hidden)]
    pub fn __zr_read(&self) -> &RefLock<T> {
        &self.read
    }
}

impl<T> IRef<T> {
    pub fn __zr_new(value: T) -> Self {
        Self { read: RefLock(Source::Frozen(Stored::new(value, ()))) }
    }

    pub fn __zr_get(&self) -> &T {
        match &self.read.0 {
            Source::Frozen(b) => b,
            Source::Shared(_) => unreachable!("un IRef siempre está congelado"),
        }
    }

    pub fn __zr_read(&self) -> &RefLock<T> {
        &self.read
    }

    pub fn __zr_view(&self) -> VRef<T> {
        VRef { read: self.read.clone() }
    }
}

impl<T> VRef<T> {
    pub fn __zr_read(&self) -> &RefLock<T> {
        &self.read
    }
}

impl<T> Ref<T> {
    #[doc(hidden)]
    pub fn __zr_new(value: T) -> Self {
        let b = Stored::new(RefBox {
            word: LockWord::default(),
            value: UnsafeCell::new(value),
        }, next_id());
        Self { write: WriteLock { read: RefLock(Source::Shared(b)) } }
    }

    fn boxed(&self) -> &Arc<Stored<RefBox<T>, u64>> {
        match &self.write.read.0 {
            Source::Shared(b) => b,
            Source::Frozen(_) => unreachable!("un Ref siempre tiene candado"),
        }
    }

    pub fn __zr_read(&self) -> &RefLock<T> {
        &self.write.read
    }

    pub fn __zr_write(&self) -> &WriteLock<T> {
        &self.write
    }

    pub fn __zr_view(&self) -> VRef<T> {
        VRef { read: self.write.read.clone() }
    }

    #[doc(hidden)]
    pub fn __zr_same_box(&self, other: &Self) -> bool {
        self.__zr_read().__zr_same_box(other.__zr_read())
    }

    #[doc(hidden)]
    pub fn __zr_lock(&self, mode: Mode) -> Result<Permit<'_, T>, &'static str> {
        self.boxed().lock(mode)
    }

    #[doc(hidden)]
    pub async fn __zr_lock_async(&self, mode: Mode) -> Result<Permit<'_, T>, &'static str> {
        self.boxed().lock_async(mode).await
    }
}

impl<T> WriteLock<T> {
    fn boxed(&self) -> &Stored<RefBox<T>, u64> {
        match &self.read.0 {
            Source::Shared(b) => b,
            Source::Frozen(_) => unreachable!("solo Ref ofrece escritura"),
        }
    }

    pub fn __zr_lock(&self) -> Result<Permit<'_, T>, &'static str> {
        self.boxed().lock(Mode::Write)
    }

    pub async fn __zr_lock_async(&self) -> Result<Permit<'_, T>, &'static str> {
        self.boxed().lock_async(Mode::Write).await
    }
}

// La misma portilla sirve para ambas procedencias. En la congelada solo
// adaptamos la vista a Seen, sin consultar la tarea ni tomar una palabra.
#[doc(hidden)]
pub enum ReadPermit<'a, T> {
    Shared(Permit<'a, T>),
    Frozen(RefCell<&'a T>),
}

impl<T> ReadPermit<'_, T> {
    pub fn __zr_get(&self) -> Seen<'_, T> {
        match self {
            Self::Shared(permit) => permit.__zr_get(),
            Self::Frozen(value) => Seen::map(value.borrow(), |v| *v),
        }
    }
}

impl<T> RefLock<T> {
    pub fn __zr_lock(&self) -> Result<ReadPermit<'_, T>, &'static str> {
        match &self.0 {
            Source::Shared(b) => b.lock(Mode::Read).map(ReadPermit::Shared),
            Source::Frozen(b) => Ok(ReadPermit::Frozen(RefCell::new(b))),
        }
    }

    pub async fn __zr_lock_async(&self) -> Result<ReadPermit<'_, T>, &'static str> {
        match &self.0 {
            Source::Shared(b) => b.lock_async(Mode::Read).await.map(ReadPermit::Shared),
            Source::Frozen(b) => Ok(ReadPermit::Frozen(RefCell::new(b))),
        }
    }
}

impl<T> RefBox<T> {
    fn try_lock(&self, mode: Mode, waited: bool) -> Result<Option<Permit<'_, T>>, &'static str> {
        Ok(WordPermit::try_take(&self.word, mode, waited, None)?
            .map(|held| Permit { boxed: self, held }))
    }

    /// Solo para el camino bloqueante de un hilo dedicado.
    fn lock(&self, mode: Mode) -> Result<Permit<'_, T>, &'static str> {
        if let Some(permit) = self.try_lock(mode, false)? {
            return Ok(permit);
        }
        let word = &self.word;
        let _queued = word.queue(mode);
        let mut waited = false;
        loop {
            task::wait(word, mode, waited)?;
            waited = true;
            if let Some(permit) = self.try_lock(mode, true)? {
                return Ok(permit);
            }
        }
    }

    /// Para async y fiber. Solo la espera puede migrar, nunca el permiso.
    async fn lock_async(&self, mode: Mode) -> Result<Permit<'_, T>, &'static str> {
        if let Some(permit) = self.try_lock(mode, false)? {
            return Ok(permit);
        }
        let word = &self.word;
        let _queued = word.queue(mode);
        let mut waited = false;
        loop {
            task::wait_async(word, mode, waited).await?;
            waited = true;
            if let Some(permit) = self.try_lock(mode, true)? {
                return Ok(permit);
            }
        }
    }
}

pub type Seen<'a, T> = std::cell::Ref<'a, T>;
pub type Held<'a, T> = std::cell::RefMut<'a, T>;

/// El permiso cubre una sola caja y se suelta al salir del bloque.
#[doc(hidden)]
pub struct Permit<'a, T> {
    boxed: &'a RefBox<T>,
    held: WordPermit<'a>,
}

// Se instala después de entrar y antes de ejecutar el cuerpo. Los defer
// y dispose terminan primero. Solo el fallo que aún se propaga al salir
// atraviesa este guardián, antes de soltar la primera palabra.
#[doc(hidden)]
pub struct Body<'a>(&'a [WordPermit<'a>], bool);

impl Drop for Body<'_> {
    fn drop(&mut self) {
        if !self.1 && std::thread::panicking() {
            for p in self.0 {
                if p.own && p.mode == Mode::Write {
                    p.word.poison();
                }
            }
        }
    }
}

impl<T> Permit<'_, T> {
    pub fn __zr_body(&self) -> Body<'_> {
        Body(std::slice::from_ref(&self.held), std::thread::panicking())
    }

    #[doc(hidden)]
    pub fn __zr_get(&self) -> Seen<'_, T> {
        self.held.get(self.boxed)
    }

    #[doc(hidden)]
    pub fn __zr_get_mut(&self) -> Held<'_, T> {
        self.held.get_mut(self.boxed)
    }
}

// Una adquisición física por palabra. Los permisos que la comparten
// conservan una referencia propia a la palabra y un único contador de
// préstamos. Rc impide llevar el permiso a otro hilo.
struct Acquisition {
    mode: Mode,
    task: Arc<task::Task>,
    loans: RefCell<()>,
}

// Solo un grupo puede dar un token. La portilla directa rápida guarda
// el contador en el permiso, sin reservar un Rc que nadie compartiría.
enum Acquired {
    Direct(Acquisition),
    Shared(Rc<Acquisition>),
}

impl Acquired {
    fn shared(&self) -> &Rc<Acquisition> {
        match self {
            Self::Shared(a) => a,
            Self::Direct(_) => unreachable!("una portilla directa no comparte su permiso"),
        }
    }
}

impl std::ops::Deref for Acquired {
    type Target = Acquisition;

    fn deref(&self) -> &Acquisition {
        match self {
            Self::Direct(a) => a,
            Self::Shared(a) => a,
        }
    }
}

struct WordPermit<'a> {
    word: &'a LockWord,
    mode: Mode, // puede ser solo lectura aunque se tomara para escribir
    acquired: Acquired,
    own: bool,
}

impl<'a> WordPermit<'a> {
    fn try_take(
        word: &'a LockWord,
        mode: Mode,
        waited: bool,
        group: Option<task::Route>,
    ) -> Result<Option<Self>, &'static str> {
        let task = task::current();
        let route = group.unwrap_or_else(|| task.route(!waited));
        if !route.take(&task, word, mode, waited)? {
            return Ok(None);
        }
        let acquisition = Acquisition { mode, task, loans: RefCell::new(()) };
        let acquired = if group.is_none() && route == task::Route::Fast {
            Acquired::Direct(acquisition)
        } else {
            Acquired::Shared(Rc::new(acquisition))
        };
        Ok(Some(Self { word, mode, acquired, own: true }))
    }

    fn check_task(&self) {
        assert!(task::is_current(&self.acquired.task), "permiso de otra tarea");
    }

    fn get<'b, T>(&'b self, boxed: &'b RefBox<T>) -> Seen<'b, T> {
        self.check_task();
        assert!(std::ptr::eq(self.word, &boxed.word), "permiso de otra caja");
        let loan = self.acquired.loans.try_borrow().expect("ya hay un préstamo exclusivo");
        Seen::map(loan, |_| {
            // SAFETY: el permiso mantiene la caja viva y excluye otros
            // escritores. El préstamo de loans impide escribir por este permiso.
            unsafe { &*boxed.value.get() }
        })
    }

    fn get_mut<'b, T>(&'b self, boxed: &'b RefBox<T>) -> Held<'b, T> {
        self.check_task();
        assert!(std::ptr::eq(self.word, &boxed.word), "permiso de otra caja");
        assert!(
            self.mode == Mode::Write,
            "un permiso de lectura no permite escribir"
        );
        let loan = self.acquired.loans.try_borrow_mut().expect("ya hay otro préstamo vivo");
        Held::map(loan, |_| {
            // SAFETY: el escritor es único y try_borrow_mut excluye todo otro
            // préstamo de este permiso hasta que se suelte el Held.
            unsafe { &mut *boxed.value.get() }
        })
    }
}

impl Drop for WordPermit<'_> {
    fn drop(&mut self) {
        // Normalmente suelta el padre. Incluso si Rust lo destruye primero,
        // la palabra sigue tomada hasta que salga el último hijo.
        if matches!(&self.acquired, Acquired::Shared(a) if Rc::strong_count(a) != 1) {
            return;
        }
        self.acquired.task.remove(self.word as *const LockWord as usize);
        let release = || self.word.release(self.acquired.mode);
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
        let addr = r.boxed().addr();
        assert_eq!(addr, &r.boxed().word as *const LockWord as usize);
        let p = r.__zr_lock(Mode::Write).unwrap();
        let value = {
            let held = p.__zr_get_mut();
            &*held as *const Value as usize
        };
        assert_ne!(addr, value);
        let handles = vec![r.clone(); 4096];
        assert_eq!(Arc::strong_count(r.boxed()), handles.len() + 1);
        drop(p);
        drop(r);
        for handle in &handles {
            assert!(handles[0].__zr_same_box(handle));
            assert_eq!(handle.boxed().addr(), addr);
            assert_eq!(size_of_val(&handle.boxed().word), 8);
            let p = handle.__zr_lock(Mode::Read).unwrap();
            assert_eq!(&*p.__zr_get() as *const Value as usize, value);
        }
        assert_eq!(drops.load(Relaxed), 0);
        drop(handles);
        assert_eq!(drops.load(Relaxed), 1);
    }

    #[test]
    fn portillas_de_una_sola_caja() {
        let r = Ref::__zr_new(1);
        assert!(std::ptr::eq(r.__zr_read(), &r.__zr_write().read));
        assert_eq!(Arc::strong_count(r.boxed()), 1);
        let v = r.__zr_view();
        let Source::Shared(b) = &v.__zr_read().0 else { panic!() };
        assert!(Arc::ptr_eq(b, r.boxed()));
        assert_eq!(Arc::strong_count(b), 2);
        *r.__zr_lock(Mode::Write).unwrap().__zr_get_mut() = 2;
        drop(r);
        assert_eq!(Arc::strong_count(b), 1);
    }

    #[test]
    fn permisos_por_portilla() {
        let r = Ref::__zr_new(1);
        let v = r.__zr_view();
        {
            let write = r.__zr_write().__zr_lock().unwrap();
            *write.__zr_get_mut() += 2;
            assert!(v.__zr_read().__zr_lock().is_err());
        }
        let read = v.__zr_read().__zr_lock().unwrap();
        assert_eq!(*read.__zr_get(), 3);
        assert!(r.__zr_write().__zr_lock().is_err());

        let i = IRef::__zr_new(4);
        let view = i.__zr_view();
        let a = view.__zr_read().__zr_lock().unwrap();
        let b = i.__zr_read().__zr_lock().unwrap();
        assert!(std::ptr::eq(&*a.__zr_get(), &*b.__zr_get()));
    }

    #[test]
    fn identidad_y_clon_con_escritura_activa() {
        struct Value(u8);

        let r = Ref::__zr_new(Value(1));
        let permit = r.__zr_lock(Mode::Write).unwrap();
        let mut value = permit.__zr_get_mut();
        let s = r.clone();
        let v = r.__zr_view();
        let read = r.__zr_read().clone();
        let write = r.__zr_write().clone();
        let frozen = IRef::__zr_new(Value(1));

        assert!(__zr_same_handle(&r, &r));
        assert!(!__zr_same_handle(&r, &s));
        assert!(__zr_same_handle(r.__zr_read(), r.__zr_read()));
        assert!(!__zr_same_handle(r.__zr_read(), &read));
        assert!(r.__zr_read().__zr_same_box(v.__zr_read()));
        assert!(read.__zr_same_box(write.__zr_read()));
        assert!(!read.__zr_same_box(frozen.__zr_read()));
        value.0 = 2;

        drop(value);
        drop(permit);
        drop(r);
        assert!(read.__zr_same_box(s.__zr_read()));
        assert_eq!(s.__zr_lock(Mode::Read).unwrap().__zr_get().0, 2);
    }

    #[test]
    fn una_caja_que_guarda_otra_manija() {
        let a = Ref::__zr_new(5);
        let b = a.clone();
        let outer = Ref::__zr_new(a);
        let permit = outer.__zr_lock(Mode::Read).unwrap();
        let inner = permit.__zr_get();
        assert!(inner.__zr_same_box(&b));
        assert_ne!(outer.boxed().addr(), b.boxed().addr());
        *inner.__zr_lock(Mode::Write).unwrap().__zr_get_mut() = 7;
        assert_eq!(*b.__zr_lock(Mode::Read).unwrap().__zr_get(), 7);
    }

    #[test]
    fn vista_congelada_sin_candado() {
        use crate::atomic::Atomic;
        assert_eq!(size_of::<Stored<u8>>(), 1);
        let i = IRef::__zr_new(Atomic::new(false));
        let Source::Frozen(original) = &i.__zr_read().0 else { panic!() };
        assert_eq!(Arc::strong_count(original), 1);
        let v = i.__zr_view();
        let Source::Frozen(b) = &v.__zr_read().0 else { panic!() };
        assert!(Arc::ptr_eq(original, b));
        let other = i.clone();
        assert!(std::ptr::eq(i.__zr_get(), other.__zr_get()));
        other.__zr_get().set(true, Relaxed);
        assert!(i.__zr_get().get(Relaxed));
        drop(other);
        drop(i);
        assert_eq!(Arc::strong_count(b), 1);
        assert!(b.get(Relaxed));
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
            assert_eq!(lock::waiting(&r.boxed().word), 2);
            drop(a);
            assert_eq!(lock::waiting(&r.boxed().word), 1);
            drop(p);
            drop(b);
            assert_eq!(lock::waiting(&r.boxed().word), 0);
            assert!(r.boxed().try_lock(Mode::Write, false).unwrap().is_some());
        }
    }
}
