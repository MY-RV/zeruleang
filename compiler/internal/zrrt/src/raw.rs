//! Memoria sin estructura. Solo zer emite estas entradas, tras comprobar
//! los tipos y el permiso de nivel unstructured.

use crate::pointer::Ptr;
use std::collections::BTreeSet;
use std::mem::{needs_drop, size_of, MaybeUninit};
use std::sync::{Mutex, OnceLock};

impl crate::System {
    #[doc(hidden)]
    pub fn __zr_at<T>(&self, address: usize) -> Ptr<T> {
        // No se accede al dato. __zr_addr rechaza el cero y conserva la
        // procedencia expuesta que pueda corresponder a esta dirección.
        Ptr::__zr_addr(address as *mut T)
    }

    #[doc(hidden)]
    pub fn __zr_bytes<'a, T>(&self, source: &Ptr<T>) -> &'a [u8] {
        const { assert!(!needs_drop::<T>()) };
        // SAFETY: zer exige un T sin relleno ni destructor y presta la vista
        // para lectura. Quien usa la dirección garantiza que durante 'a todos
        // los bytes están iniciados, en una misma reserva viva y sin escrituras.
        unsafe { std::slice::from_raw_parts(source.ptr.as_ptr().cast::<u8>(), size_of::<T>()) }
    }

    #[doc(hidden)]
    pub fn __zr_reinterpret<T, U>(&self, value: U) -> T {
        const {
            assert!(size_of::<T>() == size_of::<U>());
            assert!(!needs_drop::<T>() && !needs_drop::<U>());
        };
        // SAFETY: zer exige que todos los bytes de U estén iniciados y que
        // T acepte cualquier patrón de bits. La lectura no exige alinear U a T.
        unsafe { std::ptr::read_unaligned((&raw const value).cast::<T>()) }
    }

    #[doc(hidden)]
    pub fn __zr_uninit<T>(&self) -> Uninit<T> {
        if !needs_drop::<T>() {
            return Uninit(Storage::Inline(MaybeUninit::uninit()));
        }
        let mut slot = Box::new(Slot {
            value: MaybeUninit::uninit(),
            _anchor: 0,
        });
        let address = slot.value.as_mut_ptr() as usize;
        PENDING
            .get_or_init(Mutex::default)
            .lock()
            .unwrap()
            .insert(address);
        Uninit(Storage::Stable(slot))
    }
}

// Un @T conserva el tamaño de un puntero, incluso al pasar por funciones y
// alias. Si T tiene destructor, la primera asignación debe distinguir write
// de replace. Solo esas reservas necesitan una dirección estable y un registro.
static PENDING: OnceLock<Mutex<BTreeSet<usize>>> = OnceLock::new();

pub(crate) fn take_pending(address: usize) -> bool {
    PENDING
        .get()
        .is_some_and(|pending| pending.lock().unwrap().remove(&address))
}

#[repr(C)]
struct Slot<T> {
    value: MaybeUninit<T>,
    // Incluso un T de tamaño cero con destructor necesita dirección propia.
    _anchor: u8,
}

enum Storage<T> {
    Inline(MaybeUninit<T>),
    Stable(Box<Slot<T>>),
}

pub struct Uninit<T>(Storage<T>);

impl<T> Uninit<T> {
    fn storage(&mut self) -> &mut MaybeUninit<T> {
        match &mut self.0 {
            Storage::Inline(value) => value,
            Storage::Stable(slot) => &mut slot.value,
        }
    }

    #[doc(hidden)]
    pub fn __zr_ptr(&mut self) -> Ptr<T> {
        Ptr::__zr_addr(self.storage().as_mut_ptr())
    }

    #[doc(hidden)]
    pub fn __zr_assume_init(mut self) -> T {
        // SAFETY: el bloque de zerulean garantiza que se escribió un T completo
        // y válido. Se consume la reserva, cuyo Drop no destruye el contenido.
        unsafe { self.storage().assume_init_read() }
    }
}

impl<T> Drop for Uninit<T> {
    fn drop(&mut self) {
        if let Storage::Stable(slot) = &mut self.0 {
            take_pending(slot.value.as_mut_ptr() as usize);
        }
    }
}
