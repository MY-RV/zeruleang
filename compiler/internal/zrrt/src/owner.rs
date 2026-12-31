//! Dueños con dirección fija, arena y punteros.

use crate::lock::freed;
use std::alloc::{alloc, dealloc, handle_alloc_error, Layout};
use std::marker::PhantomData;
use std::ptr::NonNull;
use std::sync::{Arc, Mutex};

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

/// ABI interno de zr:memory. Una implementación entrega tramos exclusivos,
/// alineados y válidos hasta release, o None si no puede reservar. Solo zer
/// llama a release, tras comprobar el permiso unsafe de zerulean: la dirección
/// pertenece a esta memoria, sigue viva, tiene exactamente ese tamaño y
/// alineación, y no se volverá a usar. Como en pointer, el contrato lo asume
/// el autor del código de bajo nivel de zerulean.
pub trait Memory {
    fn reserve(&self, bytes: usize, align: usize) -> Option<Ptr<u8>>;
    fn release(&self, p: Ptr<u8>, bytes: usize, align: usize);
}

impl crate::System {
    pub fn reserve(&self, bytes: usize, align: usize) -> Option<Ptr<u8>> {
        let layout = Layout::from_size_align(bytes, align).ok()?;
        if bytes == 0 {
            return None;
        }
        #[cfg(test)]
        if crate::fail_reservation() {
            return None;
        }
        // SAFETY: layout válido y no vacío. Un puntero nulo indica fallo.
        NonNull::new(unsafe { alloc(layout) }).map(|ptr| Ptr { ptr })
    }

    pub fn release(&self, p: Ptr<u8>, bytes: usize, align: usize) {
        let layout = Layout::from_size_align(bytes, align).expect("invalid allocation");
        assert_ne!(bytes, 0);
        // También hay reservas manuales que no pasan por Allocation.
        freed(p.addr(), bytes);
        // SAFETY: por el contrato de release, es la reserva viva original
        // del asignador global y el mismo layout con el que se obtuvo.
        unsafe { dealloc(p.ptr.as_ptr(), layout) };
    }

    pub fn create<T>(&self, value: T) -> Owned<T> {
        Owned::new(value)
    }

    pub fn try_create<T>(&self, value: T) -> Option<Owned<T>> {
        Owned::try_new(value)
    }
}

impl Memory for crate::System {
    fn reserve(&self, bytes: usize, align: usize) -> Option<Ptr<u8>> {
        self.reserve(bytes, align)
    }

    fn release(&self, p: Ptr<u8>, bytes: usize, align: usize) {
        self.release(p, bytes, align)
    }
}

/// El préstamo se mueve junto con cada dueño. La ruta directa del sistema
/// usa System (tamaño cero) en su lugar y conserva el despacho estático.
#[derive(Clone, Copy)]
pub struct Loan<'a>(&'a dyn Memory);

pub fn borrow(memory: &dyn Memory) -> Loan<'_> {
    Loan(memory)
}

impl Memory for Loan<'_> {
    fn reserve(&self, bytes: usize, align: usize) -> Option<Ptr<u8>> {
        self.0.reserve(bytes, align)
    }

    fn release(&self, p: Ptr<u8>, bytes: usize, align: usize) {
        self.0.release(p, bytes, align)
    }
}

impl<'a> Loan<'a> {
    pub fn create<T>(self, value: T) -> Borrowed<'a, T> {
        self.try_create(value).unwrap_or_else(|| handle_alloc_error(Layout::new::<T>()))
    }

    pub fn try_create<T>(self, value: T) -> Option<Borrowed<'a, T>> {
        Owned::try_in(value, self)
    }
}

/// Dueño de un valor que conserva su dirección al mover el dueño.
pub struct Owned<T, M: Memory + Copy = crate::System> {
    ptr: NonNull<T>,
    memory: M,
    _own: PhantomData<T>,
}

pub type Borrowed<'a, T> = Owned<T, Loan<'a>>;
pub type ArenaOwned<'a, T> = Borrowed<'a, T>;

// SAFETY: se transfiere la reserva exclusiva con su valor y su memoria.
unsafe impl<T: Send, M: Memory + Copy + Send> Send for Owned<T, M> {}
// SAFETY: compartir el dueño solo presta &T y la memoria es compartible.
unsafe impl<T: Sync, M: Memory + Copy + Sync> Sync for Owned<T, M> {}

impl<T> Owned<T> {
    pub fn new(value: T) -> Self {
        Self::try_new(value).unwrap_or_else(|| handle_alloc_error(Layout::new::<T>()))
    }

    pub fn try_new(value: T) -> Option<Self> {
        Self::try_in(value, crate::MEM)
    }
}

impl<T, M: Memory + Copy> Owned<T, M> {
    fn try_in(value: T, memory: M) -> Option<Self> {
        let layout = Layout::new::<T>();
        let ptr = if layout.size() == 0 {
            NonNull::dangling()
        } else {
            memory.reserve(layout.size(), layout.align())?.ptr.cast::<T>()
        };
        // SAFETY: es una reserva exclusiva, alineada y del tamaño de T. Para
        // tamaño cero basta el puntero no nulo y alineado de dangling.
        unsafe { ptr.as_ptr().write(value) };
        Some(Self {
            ptr,
            memory,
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

impl<T, M: Memory + Copy> Drop for Owned<T, M> {
    fn drop(&mut self) {
        // El guardián devuelve la reserva incluso si T::drop falla.
        let _allocation = Allocation {
            ptr: self.ptr.cast(),
            layout: Layout::new::<T>(),
            memory: self.memory,
        };
        // SAFETY: la reserva es exclusiva y contiene el valor inicializado que debemos destruir.
        unsafe { self.ptr.as_ptr().drop_in_place() };
    }
}

pub(crate) struct Allocation<M: Memory> {
    pub(crate) ptr: NonNull<u8>,
    pub(crate) layout: Layout,
    pub(crate) memory: M,
}

impl<M: Memory> Drop for Allocation<M> {
    fn drop(&mut self) {
        if self.layout.size() != 0 {
            freed(self.ptr.as_ptr() as usize, self.layout.size());
            self.memory.release(
                Ptr { ptr: self.ptr },
                self.layout.size(),
                self.layout.align(),
            );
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
#[derive(Clone, Default)]
pub struct Arena {
    chunks: Arc<Mutex<Vec<Chunk>>>,
}

const CHUNK_SIZE: usize = 64 * 1024;

struct Chunk {
    allocation: Allocation<crate::System>,
    used: usize,
}

// SAFETY: el bloque solo posee bytes sin tipo. La arena sincroniza los
// desplazamientos con el mutex y no accede a los datos de sus clientes.
unsafe impl Send for Chunk {}

impl Chunk {
    fn new(required: Layout) -> Option<Self> {
        let layout = Layout::from_size_align(
            required.size().max(CHUNK_SIZE),
            required.align().max(16),
        )
        .unwrap_or(required);
        let ptr = crate::MEM.reserve(layout.size(), layout.align())?.ptr;
        Some(Self {
            allocation: Allocation { ptr, layout, memory: crate::MEM },
            used: 0,
        })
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

    pub fn reserve(&self, bytes: usize, align: usize) -> Option<Ptr<u8>> {
        let layout = Layout::from_size_align(bytes, align).ok()?;
        if bytes == 0 {
            return None;
        }
        let mut chunks = self.chunks.lock().unwrap();
        if let Some(ptr) = chunks.last_mut().and_then(|chunk| chunk.bump(layout)) {
            return Some(Ptr { ptr });
        }
        chunks.try_reserve(1).ok()?;
        let mut chunk = Chunk::new(layout)?;
        let ptr = chunk.bump(layout)?;
        chunks.push(chunk);
        Some(Ptr { ptr })
    }

    pub fn release(&self, p: Ptr<u8>, bytes: usize, _align: usize) {
        // El tramo deja de estar vivo aunque el bloque siga en la arena.
        freed(p.addr(), bytes);
    }

    pub fn create<T>(&self, value: T) -> ArenaOwned<'_, T> {
        borrow(self).create(value)
    }

    pub fn chunks(&self) -> usize {
        self.chunks.lock().unwrap().len()
    }
}

impl Memory for Arena {
    fn reserve(&self, bytes: usize, align: usize) -> Option<Ptr<u8>> {
        self.reserve(bytes, align)
    }

    fn release(&self, p: Ptr<u8>, bytes: usize, align: usize) {
        self.release(p, bytes, align)
    }
}
