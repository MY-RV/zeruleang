//! Direcciones de zerulean. Solo zer puede emitir los accesos __zr_* a la memoria,
//! tras comprobar el permiso de un bloque unsafe de zerulean. El autor de ese bloque
//! garantiza la procedencia, alineación y vigencia del tramo, sin carreras de
//! datos, y la inicialización antes de leer o prestar el dato. Una dirección
//! tomada de un préstamo de lectura no permite escribir. Copiar o transportar
//! la dirección no prolonga la vida del dato.

pub use crate::owner::Ptr;
use std::mem::needs_drop;
use std::ptr::NonNull;

// SAFETY: transferir o compartir la dirección no accede al dato ni lo destruye.
// Seguirla en otra tarea exige cumplir el mismo contrato, incluso para T local.
unsafe impl<T> Send for Ptr<T> {}
// SAFETY: compartir el puntero solo comparte la dirección. El acceso exclusivo
// al dato, cuando corresponda, lo garantiza el bloque de zerulean que la sigue.
unsafe impl<T> Sync for Ptr<T> {}

impl<T> Ptr<T> {
    #[doc(hidden)]
    pub fn __zr_addr(ptr: *mut T) -> Self {
        // SAFETY: se conserva el puntero original, sin convertirlo a entero ni seguirlo.
        Self {
            ptr: NonNull::new(ptr).expect("dirección nula"),
        }
    }

    #[doc(hidden)]
    pub fn __zr_raw(&self) -> *mut T {
        self.ptr.as_ptr()
    }

    #[doc(hidden)]
    pub fn __zr_borrow(&self) -> &T {
        // SAFETY: el bloque de zerulean mantiene el dato válido y sin mutaciones
        // incompatibles mientras se use el préstamo de lectura.
        unsafe { self.follow_trusted() }
    }

    #[doc(hidden)]
    pub fn __zr_mut(&mut self) -> &mut T {
        // SAFETY: el bloque de zerulean garantiza acceso de escritura y exclusividad
        // sobre T durante todo el préstamo, incluidas otras copias de la dirección.
        unsafe { self.ptr.as_mut() }
    }

    #[doc(hidden)]
    pub fn __zr_write(&self, value: T) {
        if !needs_drop::<T>() || crate::raw::take_pending(self.addr()) {
            // SAFETY: hay acceso exclusivo a la posición alineada. No se lee
            // un valor anterior si es la primera escritura en mem.uninit.
            unsafe { self.ptr.as_ptr().write(value) }
            return;
        }
        // SAFETY: el bloque de zerulean garantiza acceso exclusivo a un T válido
        // y escribible. replace instala el nuevo antes de soltar el anterior.
        unsafe { self.write_trusted(value) }
    }

    #[doc(hidden)]
    pub fn __zr_index(values: &[T], index: usize) -> Self {
        assert!(index < values.len(), "índice fuera de rango");
        Self::__zr_addr(values.as_ptr().cast_mut().wrapping_add(index))
    }

    #[doc(hidden)]
    pub fn __zr_index_mut(index: usize, values: &mut [T]) -> Self {
        assert!(index < values.len(), "índice fuera de rango");
        Self::__zr_addr(values.as_mut_ptr().wrapping_add(index))
    }

    #[doc(hidden)]
    pub fn __zr_add(&self, count: usize) -> Self {
        // SAFETY: el desplazamiento en bytes cabe en isize y permanece en la
        // misma reserva (puede terminar justo al final), por contrato de zerulean.
        Self::__zr_addr(unsafe { self.ptr.as_ptr().add(count) })
    }

    #[doc(hidden)]
    pub fn __zr_sub(&self, count: usize) -> Self {
        // SAFETY: como en add, el bloque de zerulean garantiza que todo el recorrido
        // pertenece a la misma reserva y que no desborda isize.
        Self::__zr_addr(unsafe { self.ptr.as_ptr().sub(count) })
    }

    #[doc(hidden)]
    pub fn __zr_copy_to(&self, dest: &Self, count: usize) {
        const { assert!(!needs_drop::<T>()) };
        if count == 0 {
            return;
        }
        // SAFETY: zer descarta tipos con destructor. El bloque garantiza tramos
        // alineados y válidos para leer y escribir count elementos de T, incluso
        // si se solapan. No se forma ningún préstamo de los elementos.
        unsafe { std::ptr::copy(self.ptr.as_ptr(), dest.ptr.as_ptr(), count) }
    }

    #[doc(hidden)]
    pub fn __zr_copy_to_non_overlapping(&self, dest: &Self, count: usize) {
        const { assert!(!needs_drop::<T>()) };
        if count == 0 {
            return;
        }
        // SAFETY: además del contrato de copyTo, quien escribió el bloque de
        // zerulean garantiza que los dos tramos son disjuntos.
        unsafe { std::ptr::copy_nonoverlapping(self.ptr.as_ptr(), dest.ptr.as_ptr(), count) }
    }

    #[doc(hidden)]
    pub fn __zr_read_volatile(&self) -> T {
        const { assert!(!needs_drop::<T>()) };
        // SAFETY: el bloque garantiza una lectura alineada que produce un T
        // válido, sin carreras. zer solo permite tipos sin nada que soltar.
        unsafe { self.ptr.as_ptr().read_volatile() }
    }

    #[doc(hidden)]
    pub fn __zr_write_volatile(&self, value: T) {
        const { assert!(!needs_drop::<T>()) };
        // SAFETY: el bloque permite esta escritura alineada y sin carreras.
        // zer comprobó que no hay que destruir el contenido anterior.
        unsafe { self.ptr.as_ptr().write_volatile(value) }
    }
}
