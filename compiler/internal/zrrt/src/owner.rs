//! Dueños con dirección fija, arena y punteros.

use crate::lock::freed;
use std::alloc::{alloc, dealloc, handle_alloc_error, Layout};
use std::cell::RefCell;
use std::marker::PhantomData;
use std::ptr::NonNull;

/// Dirección sin préstamo del dueño. La copia requiere `clone_ptr` explícito.
///
/// ```compile_fail
/// use zrrt::owner::Owned;
/// let owner = Owned::new(5);
/// let ptr = owner.ptr();
/// let moved = ptr;
/// assert_eq!(ptr.addr(), moved.addr());
/// ```
///
/// ```compile_fail
/// use zrrt::owner::Owned;
/// let owner = Owned::new(5);
/// let ptr = owner.ptr();
/// let _ = ptr.clone();
/// ```
#[repr(transparent)]
pub struct Ptr<T> {
    pub(crate) ptr: NonNull<T>,
}

impl<T> Ptr<T> {
    pub fn addr(&self) -> usize {
        self.ptr.as_ptr() as usize
    }

    pub fn clone_ptr(&self) -> Self {
        Self { ptr: self.ptr }
    }

    /// Presta el valor en esta dirección.
    ///
    /// # Safety
    /// El puntero debe estar alineado, conservar la procedencia de la reserva y apuntar a un
    /// `T` inicializado y válido durante todo el préstamo devuelto. Mientras dure el préstamo,
    /// todo acceso debe respetar las reglas de aliasing de `&T`, sin carreras de datos.
    ///
    /// ```compile_fail
    /// use zrrt::owner::Owned;
    /// let owner = Owned::new(5);
    /// let ptr = owner.ptr();
    /// assert_eq!(*ptr.follow_trusted(), 5);
    /// ```
    pub unsafe fn follow_trusted(&self) -> &T {
        // SAFETY: quien llama garantiza la validez del puntero durante todo el préstamo.
        unsafe { self.ptr.as_ref() }
    }

    /// Reemplaza el valor en esta dirección y destruye el anterior.
    ///
    /// # Safety
    /// El puntero debe estar alineado, conservar la procedencia de la reserva y permitir leer
    /// y escribir un `T` inicializado. La memoria debe permanecer reservada y el acceso ser
    /// exclusivo durante el reemplazo y la destrucción del valor anterior.
    ///
    /// ```compile_fail
    /// use zrrt::owner::Owned;
    /// let owner = Owned::new(5);
    /// owner.ptr().write_trusted(6);
    /// ```
    pub unsafe fn write_trusted(&self, value: T) {
        // SAFETY: quien llama garantiza una posición inicializada y accesible en exclusiva.
        let previous = unsafe { self.ptr.as_ptr().replace(value) };
        drop(previous);
    }
}

/// Dueño de un valor que conserva su dirección al mover el dueño.
pub struct Owned<T> {
    ptr: NonNull<T>,
    _own: PhantomData<T>,
}

// SAFETY: mover el dueño transfiere su reserva exclusiva, cuyo valor es `Send`.
unsafe impl<T: Send> Send for Owned<T> {}
// SAFETY: compartir el dueño solo presta `&T`. Seguir un puntero suelto exige su propio contrato.
unsafe impl<T: Sync> Sync for Owned<T> {}

impl crate::System {
    pub fn create<T>(&self, value: T) -> Owned<T> {
        Owned::new(value)
    }

    pub fn try_create<T>(&self, value: T) -> Option<Owned<T>> {
        Owned::try_new(value)
    }
}

impl<T> Owned<T> {
    pub fn new(value: T) -> Self {
        Self::try_new(value).unwrap_or_else(|| handle_alloc_error(Layout::new::<T>()))
    }

    pub fn try_new(value: T) -> Option<Self> {
        let layout = Layout::new::<T>();
        let ptr = if layout.size() == 0 {
            NonNull::dangling()
        } else {
            #[cfg(test)]
            if crate::fail_reservation() {
                return None;
            }
            // SAFETY: el layout es válido y no vacío. Si alloc devuelve un puntero
            // nulo se sale con None y se destruye value sin haberlo movido.
            NonNull::new(unsafe { alloc(layout) })?.cast::<T>()
        };
        // SAFETY: es una reserva exclusiva, alineada y del tamaño de T. Para
        // tamaño cero basta el puntero no nulo y alineado de dangling.
        unsafe { ptr.as_ptr().write(value) };
        Some(Self {
            ptr,
            _own: PhantomData,
        })
    }

    pub fn get(&self) -> &T {
        // SAFETY: el dueño prestado mantiene su valor inicializado y vivo.
        unsafe { self.ptr.as_ref() }
    }

    pub fn get_mut(&mut self) -> &mut T {
        // SAFETY: el préstamo exclusivo del dueño permite prestar su valor en exclusiva.
        unsafe { self.ptr.as_mut() }
    }

    pub fn addr(&self) -> usize {
        self.ptr.as_ptr() as usize
    }

    pub fn ptr(&self) -> Ptr<T> {
        Ptr { ptr: self.ptr }
    }

    pub fn dispose(self) {
        drop(self);
    }
}

impl<T> Drop for Owned<T> {
    fn drop(&mut self) {
        // El guardián retira los registros y libera la reserva incluso si `T::drop` falla.
        let _allocation = Allocation {
            ptr: self.ptr.cast(),
            layout: Layout::new::<T>(),
        };
        // SAFETY: la reserva es exclusiva y contiene el valor inicializado que debemos destruir.
        unsafe { self.ptr.as_ptr().drop_in_place() };
    }
}

struct Allocation {
    ptr: NonNull<u8>,
    layout: Layout,
}

impl Drop for Allocation {
    fn drop(&mut self) {
        if self.layout.size() != 0 {
            freed(self.ptr.as_ptr() as usize, self.layout.size());
            // SAFETY: es la reserva viva original del asignador global, con su mismo layout.
            unsafe { dealloc(self.ptr.as_ptr(), self.layout) };
        }
    }
}

/// Asignador que reparte bloques en tramos con dirección fija. La arena conserva las reservas
/// de sus bloques, y cada dueño destruye su valor al soltarse.
///
/// ```compile_fail
/// use zrrt::owner::Arena;
/// let arena = Arena::new();
/// let value = arena.create(5);
/// drop(arena);
/// assert_eq!(*value.get(), 5);
/// ```
#[derive(Default)]
pub struct Arena {
    chunks: RefCell<Vec<Chunk>>,
}

const CHUNK_SIZE: usize = 64 * 1024;

struct Chunk {
    allocation: Allocation,
    used: usize,
}

impl Chunk {
    fn new(required: Layout) -> Self {
        let layout = Layout::from_size_align(
            required.size().max(CHUNK_SIZE),
            required.align().max(16),
        )
        .unwrap_or(required);
        // SAFETY: `required` tiene tamaño positivo y `layout` es válido y no vacío.
        let ptr = unsafe { alloc(layout) };
        let ptr = NonNull::new(ptr).unwrap_or_else(|| handle_alloc_error(layout));
        Self {
            allocation: Allocation { ptr, layout },
            used: 0,
        }
    }

    fn bump(&mut self, layout: Layout) -> Option<NonNull<u8>> {
        if layout.align() > self.allocation.layout.align() {
            return None;
        }
        let mask = layout.align() - 1;
        let start = self.used.checked_add(mask)? & !mask;
        let end = start.checked_add(layout.size())?;
        if end > self.allocation.layout.size() {
            return None;
        }
        self.used = end;
        // SAFETY: el tramo es no vacío, queda dentro de la reserva y no toca tramos previos.
        // El cálculo redondea el desplazamiento desde una base con alineación suficiente.
        Some(unsafe { NonNull::new_unchecked(self.allocation.ptr.as_ptr().add(start)) })
    }
}

impl Arena {
    pub fn new() -> Self {
        Self::default()
    }

    fn bump(&self, layout: Layout) -> NonNull<u8> {
        let mut chunks = self.chunks.borrow_mut();
        if let Some(ptr) = chunks.last_mut().and_then(|chunk| chunk.bump(layout)) {
            return ptr;
        }
        let mut chunk = Chunk::new(layout);
        let ptr = chunk.bump(layout).expect("el valor cabe en el bloque nuevo");
        chunks.push(chunk);
        ptr
    }

    pub fn create<T>(&self, value: T) -> ArenaOwned<'_, T> {
        let layout = Layout::new::<T>();
        let ptr = if layout.size() == 0 {
            NonNull::dangling()
        } else {
            self.bump(layout).cast::<T>()
        };
        // SAFETY: el tramo no usado está alineado y puede guardar `T`. Si `T` tiene tamaño
        // cero basta el puntero alineado de `dangling`.
        unsafe { ptr.as_ptr().write(value) };
        ArenaOwned {
            ptr,
            _arena: PhantomData,
            _own: PhantomData,
        }
    }

    pub fn chunks(&self) -> usize {
        self.chunks.borrow().len()
    }
}

/// Dueño que presta su arena para conservar la reserva de su valor.
pub struct ArenaOwned<'a, T> {
    ptr: NonNull<T>,
    _arena: PhantomData<&'a Arena>,
    _own: PhantomData<T>,
}

impl<T> ArenaOwned<'_, T> {
    pub fn get(&self) -> &T {
        // SAFETY: el dueño prestado conserva el valor y mantiene viva la arena.
        unsafe { self.ptr.as_ref() }
    }

    pub fn get_mut(&mut self) -> &mut T {
        // SAFETY: el dueño prestado en exclusiva conserva el único tramo con este valor.
        unsafe { self.ptr.as_mut() }
    }

    pub fn addr(&self) -> usize {
        self.ptr.as_ptr() as usize
    }

    pub fn ptr(&self) -> Ptr<T> {
        Ptr { ptr: self.ptr }
    }

    pub fn dispose(self) {
        drop(self);
    }
}

impl<T> Drop for ArenaOwned<'_, T> {
    fn drop(&mut self) {
        struct Forget {
            start: usize,
            len: usize,
        }

        impl Drop for Forget {
            fn drop(&mut self) {
                freed(self.start, self.len);
            }
        }

        let _forget = Forget {
            start: self.addr(),
            len: std::mem::size_of::<T>(),
        };
        // SAFETY: el dueño tiene el valor inicializado en su tramo y la arena sigue prestada.
        unsafe { self.ptr.as_ptr().drop_in_place() };
    }
}
