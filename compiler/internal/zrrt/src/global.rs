//! Una celda por declaración de módulo. El inicializador constante se materializa
//! una sola vez, incluso para String y Vec. Rust no destruye los static al salir.

use crate::refs::{Ref, WriteLock};
use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock, RwLock, RwLockReadGuard, RwLockWriteGuard, TryLockError};

#[doc(hidden)]
pub struct Global<T, K = ()> {
    init: fn() -> T,
    value: OnceLock<RwLock<T>>,
    key: OnceLock<K>,
}

impl<T, K> Global<T, K> {
    #[doc(hidden)]
    pub const fn __zr_new(init: fn() -> T) -> Self {
        Self {
            init,
            value: OnceLock::new(),
            key: OnceLock::new(),
        }
    }

    // El candado de zerulean participa en el orden y el grafo de esperas de los ref.
    // Su llave protege el lugar sin sacar el valor de su dirección estable.
    #[doc(hidden)]
    pub fn __zr_key(&self, init: fn() -> K) -> &K {
        self.key.get_or_init(init)
    }

    fn cell(&self) -> &RwLock<T> {
        self.value.get_or_init(|| RwLock::new((self.init)()))
    }

    #[doc(hidden)]
    pub fn __zr_read(&self) -> RwLockReadGuard<'_, T> {
        checked(self.cell().try_read())
    }

    // Un argumento por valor no mantiene el préstamo durante la llamada.
    #[doc(hidden)]
    pub fn __zr_copy(&self) -> T
    where
        T: Copy,
    {
        *self.__zr_read()
    }

    #[doc(hidden)]
    pub fn __zr_write(&self) -> RwLockWriteGuard<'_, T> {
        checked(self.cell().try_write())
    }
}

// SAFETY: el permiso de zerulean no basta para construir referencias Rust. Incluso
// con reentrada desde una llamada o acceso sin candado, los guardas impiden
// préstamos incompatibles. No se espera aquí con otros candados tomados.
fn checked<G>(result: Result<G, TryLockError<G>>) -> G {
    match result {
        Ok(guard) => guard,
        Err(TryLockError::Poisoned(err)) => err.into_inner(),
        Err(TryLockError::WouldBlock) => panic!("préstamos incompatibles de una variable del módulo"),
    }
}

// Solo las globales que exponen una dirección cruda necesitan esta búsqueda.
// La celda estática cubre también sus campos, sin leer ni prestar el valor.
type GlobalKeys = BTreeMap<usize, (usize, &'static WriteLock<()>)>;
static GLOBAL_KEYS: OnceLock<Mutex<GlobalKeys>> = OnceLock::new();

impl<T> Global<T, Ref<()>> {
    #[doc(hidden)]
    pub fn __zr_expose(&'static self) {
        let start = self as *const Self as usize;
        let key = self.__zr_key(|| Ref::__zr_new(())).__zr_write();
        GLOBAL_KEYS.get_or_init(Mutex::default).lock().unwrap()
            .insert(start, (std::mem::size_of::<Self>(), key));
    }
}

pub(crate) fn key_at(address: usize) -> Option<&'static WriteLock<()>> {
    let keys = GLOBAL_KEYS.get()?.lock().unwrap();
    let (&start, &(size, key)) = keys.range(..=address).next_back()?;
    (address - start < size).then_some(key)
}
