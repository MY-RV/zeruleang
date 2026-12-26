//! Un atómico de zerulean contiene solo el atómico nativo correspondiente.
//! El registro de esperas vive aparte y solo se consulta al dormir o avisar.

use crate::{lock, pointer::Ptr, wait};
use std::fmt;
use std::sync::atomic::{self, Ordering};

#[doc(hidden)]
pub trait Value: Sized + Send + Sync {
    type Storage: fmt::Debug + Send + Sync;
    fn init(value: Self) -> Self::Storage;
    fn load(storage: &Self::Storage, order: Ordering) -> Self;
    fn store(storage: &Self::Storage, value: Self, order: Ordering);
    fn change(storage: &Self::Storage, pair: (Self, Self), order: Ordering) -> bool;
    fn equal(&self, other: &Self) -> bool;
}

pub trait Integer: Value {
    fn fetch_add(storage: &Self::Storage, value: Self, order: Ordering) -> Self;
}

fn failure_order(success: Ordering) -> Ordering {
    match success {
        Ordering::Release => Ordering::Relaxed,
        Ordering::AcqRel => Ordering::Acquire,
        other => other,
    }
}

/// Se mueve, sin copiar ni clonar el valor almacenado.
///
/// ```compile_fail
/// let a = zrrt::atomic::Atomic::new(false);
/// let _ = a.clone();
/// ```
#[repr(transparent)]
pub struct Atomic<T: Value>(T::Storage);

impl<T: Value> fmt::Debug for Atomic<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, f)
    }
}

impl<T: Value> Atomic<T> {
    pub fn new(value: T) -> Self {
        Self(T::init(value))
    }

    pub fn get(&self, order: Ordering) -> T {
        T::load(&self.0, order)
    }

    pub fn set(&self, value: T, order: Ordering) {
        T::store(&self.0, value, order);
    }

    pub fn change(&self, pair: (T, T), order: Ordering) -> bool {
        T::change(&self.0, pair, order)
    }

    pub fn wait_while_eq(&self, value: T, order: Ordering) {
        wait::while_eq(self, || self.get(order).equal(&value));
    }

    pub async fn wait_while_eq_async(&self, value: T, order: Ordering) {
        wait::while_eq_async(self, || self.get(order).equal(&value)).await;
    }

    pub fn wake(&self) {
        lock::wake_one(self);
    }

    pub fn wake_all(&self) {
        lock::wake_all(self);
    }
}

macro_rules! scalar {
    ($t:ty, $storage:ident) => {
        impl Value for $t {
            type Storage = atomic::$storage;

            fn init(value: Self) -> Self::Storage {
                Self::Storage::new(value)
            }

            fn load(storage: &Self::Storage, order: Ordering) -> Self {
                storage.load(order)
            }

            fn store(storage: &Self::Storage, value: Self, order: Ordering) {
                storage.store(value, order);
            }

            fn change(storage: &Self::Storage, (from, to): (Self, Self), order: Ordering) -> bool {
                storage
                    .compare_exchange(from, to, order, failure_order(order))
                    .is_ok()
            }

            fn equal(&self, other: &Self) -> bool {
                self == other
            }
        }
    };
}

macro_rules! integer {
    ($t:ty, $storage:ident) => {
        scalar!($t, $storage);
        impl Integer for $t {
            fn fetch_add(storage: &Self::Storage, value: Self, order: Ordering) -> Self {
                storage.fetch_add(value, order)
            }
        }
    };
}

impl<T: Integer> Atomic<T> {
    pub fn add(&self, value: T, order: Ordering) -> T {
        T::fetch_add(&self.0, value, order)
    }
}

integer!(i8, AtomicI8);
integer!(i16, AtomicI16);
integer!(i32, AtomicI32);
integer!(i64, AtomicI64);
integer!(u8, AtomicU8);
integer!(u16, AtomicU16);
integer!(u32, AtomicU32);
integer!(u64, AtomicU64);
integer!(isize, AtomicIsize);
integer!(usize, AtomicUsize);
scalar!(bool, AtomicBool);

impl Atomic<bool> {
    pub fn and(&self, value: bool, order: Ordering) -> bool {
        self.0.fetch_and(value, order)
    }

    pub fn or(&self, value: bool, order: Ordering) -> bool {
        self.0.fetch_or(value, order)
    }
}

// AtomicPtr conserva la procedencia. No se sigue la dirección ni se exige
// que T sea Send, Sync o comparable.
impl<T> Value for Ptr<T> {
    type Storage = atomic::AtomicPtr<T>;

    fn init(value: Self) -> Self::Storage {
        atomic::AtomicPtr::new(value.ptr.as_ptr())
    }

    fn load(storage: &Self::Storage, order: Ordering) -> Self {
        Ptr::__zr_addr(storage.load(order))
    }

    fn store(storage: &Self::Storage, value: Self, order: Ordering) {
        storage.store(value.ptr.as_ptr(), order);
    }

    fn change(storage: &Self::Storage, (from, to): (Self, Self), order: Ordering) -> bool {
        storage
            .compare_exchange(
                from.ptr.as_ptr(),
                to.ptr.as_ptr(),
                order,
                failure_order(order),
            )
            .is_ok()
    }

    fn equal(&self, other: &Self) -> bool {
        self.ptr == other.ptr
    }
}
