//! Direcciones de zerulean. Solo zer puede emitir los accesos __zr_* a la memoria,
//! tras comprobar el permiso de un bloque unsafe de zerulean. El autor de ese bloque
//! garantiza la procedencia, alineación y vigencia de un T inicializado, sin
//! carreras de datos. Una dirección tomada de un préstamo de lectura no permite
//! escribir. Copiar o transportar la dirección no prolonga la vida del dato.

pub use crate::owner::Ptr;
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
        // SAFETY: el bloque de zerulean garantiza acceso exclusivo a un T válido
        // y escribible. replace instala el nuevo antes de soltar el anterior.
        unsafe { self.write_trusted(value) }
    }
}
