//! El trozo del asignador global usa el mismo Vec que los demás arrays.
//! El largo solo avanza al insertar valores ya construidos.

use crate::lock::Retire;
use crate::owner::{Allocation, Loan, Memory};
use std::alloc::{handle_alloc_error, Layout};
use std::marker::PhantomData;
use std::mem::size_of;
use std::ops::{Deref, DerefMut, Range};
use std::ptr::{self, NonNull};

impl crate::System {
    pub fn alloc<T>(&self, n: usize) -> Vec<T> {
        self.try_alloc(n).unwrap_or_else(|| {
            let layout = Layout::array::<T>(n).unwrap_or_else(|_| Layout::new::<T>());
            handle_alloc_error(layout)
        })
    }

    pub fn try_alloc<T>(&self, n: usize) -> Option<Vec<T>> {
        let mut values = Vec::new();
        if n != 0 && std::mem::size_of::<T>() != 0 {
            #[cfg(test)]
            if crate::fail_reservation() {
                return None;
            }
            values.try_reserve_exact(n).ok()?;
        }
        Some(values)
    }
}

impl<'a> Loan<'a> {
    pub fn alloc<T>(self, n: usize) -> Buffer<'a, T> {
        self.try_alloc(n).unwrap_or_else(|| {
            handle_alloc_error(Layout::array::<T>(n).unwrap_or_else(|_| Layout::new::<T>()))
        })
    }

    pub fn try_alloc<T>(self, n: usize) -> Option<Buffer<'a, T>> {
        let layout = Layout::array::<T>(n).ok()?;
        let ptr = if layout.size() == 0 {
            NonNull::<T>::dangling().cast()
        } else {
            self.reserve(layout.size(), layout.align())?.ptr
        };
        Some(Buffer {
            allocation: Allocation { ptr, layout, memory: self },
            len: 0,
            _own: PhantomData,
        })
    }
}

/// Un Vec no puede liberar almacenamiento de otra memoria. Este trozo
/// conserva el préstamo y solo inicia y destruye los primeros len valores.
pub struct Buffer<'a, T> {
    allocation: Allocation<Loan<'a>>,
    len: usize,
    _own: PhantomData<T>,
}

// Un array que alterna entre el sistema y otra memoria conserva una sola
// representación. Se transfiere la reserva global sin mover sus elementos.
impl<'a, T> From<Vec<T>> for Buffer<'a, T> {
    fn from(values: Vec<T>) -> Self {
        let layout = Layout::array::<T>(values.capacity()).unwrap();
        let mut values = std::mem::ManuallyDrop::new(values);
        let ptr = NonNull::new(values.as_mut_ptr()).unwrap().cast();
        Self {
            allocation: Allocation { ptr, layout, memory: crate::owner::borrow(&crate::MEM) },
            len: values.len(),
            _own: PhantomData,
        }
    }
}

impl<T> Buffer<'_, T> {
    fn data(&self) -> *mut T {
        self.allocation.ptr.cast::<T>().as_ptr()
    }

    // Un desplazamiento también acaba la vida de las posiciones antiguas,
    // aunque el tramo entero todavía no se devuelva a su memoria.
    fn retire_tail(&self, at: usize) -> Retire {
        Retire(self.data().wrapping_add(at) as usize, (self.len - at) * size_of::<T>())
    }

    pub fn capacity(&self) -> usize {
        self.allocation.layout.size().checked_div(size_of::<T>()).unwrap_or(usize::MAX)
    }

    pub fn reserve(&mut self, additional: usize) {
        let required = self.len.checked_add(additional).expect("capacidad desbordada");
        if required <= self.capacity() {
            return;
        }
        let doubled = self.capacity().saturating_mul(2);
        let n = if Layout::array::<T>(doubled).is_ok() {
            required.max(doubled)
        } else {
            required
        };
        let mut next = self.allocation.memory.alloc::<T>(n);
        // SAFETY: las reservas son disjuntas y ambas admiten el prefijo.
        // Se transfiere sin clonar ni destruir los elementos movidos.
        unsafe { ptr::copy_nonoverlapping(self.data(), next.data(), self.len) };
        next.len = self.len;
        self.len = 0;
        std::mem::swap(self, &mut next);
    }

    pub fn push(&mut self, value: T) {
        self.reserve(1);
        // SAFETY: hay una posición libre y no iniciada en len.
        unsafe { self.data().add(self.len).write(value) };
        self.len += 1;
    }

    pub fn pop(&mut self) -> Option<T> {
        let last = self.len.checked_sub(1)?;
        let _retire = self.retire_tail(last);
        self.len = last;
        // SAFETY: se extrae la última posición iniciada una sola vez.
        Some(unsafe { self.data().add(self.len).read() })
    }

    pub fn insert(&mut self, at: usize, value: T) {
        assert!(at <= self.len, "índice fuera de rango");
        self.reserve(1);
        let _retire = self.retire_tail(at);
        // SAFETY: cabe una posición más. copy permite que se solapen
        // los tramos y write sustituye la copia que quedó al comienzo.
        unsafe {
            let p = self.data().add(at);
            ptr::copy(p, p.add(1), self.len - at);
            p.write(value);
        }
        self.len += 1;
    }

    pub fn remove(&mut self, at: usize) -> T {
        assert!(at < self.len, "índice fuera de rango");
        let _retire = self.retire_tail(at);
        self.len -= 1;
        // SAFETY: la posición existe. Al mover la cola queda una copia
        // fuera del prefijo vivo que no se volverá a leer ni destruir.
        unsafe {
            let p = self.data().add(at);
            let value = p.read();
            ptr::copy(p.add(1), p, self.len - at);
            value
        }
    }

    pub fn splice(&mut self, range: Range<usize>, items: impl IntoIterator<Item = T>) {
        insert_many(self, range, items);
    }

    pub fn extend_from_slice(&mut self, items: &[T])
    where
        T: Clone,
    {
        self.extend(items.iter().cloned());
    }

    pub fn resize(&mut self, n: usize, value: T)
    where
        T: Clone,
    {
        if n <= self.len {
            self.truncate(n);
            return;
        }
        self.reserve(n - self.len);
        for _ in self.len + 1..n {
            self.push(value.clone());
        }
        self.push(value);
    }

    fn truncate(&mut self, n: usize) {
        let _retire = self.retire_tail(n);
        let old = self.len;
        self.len = n;
        // SAFETY: la cola estaba iniciada. Se acorta antes de destruirla
        // para no repetir ningún destructor aunque alguno falle.
        unsafe {
            ptr::drop_in_place(ptr::slice_from_raw_parts_mut(self.data().add(n), old - n));
        }
    }

    pub fn clear(&mut self) {
        self.truncate(0);
    }
}

impl<T> Deref for Buffer<'_, T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        // SAFETY: el préstamo mantiene vivo el prefijo iniciado.
        unsafe { std::slice::from_raw_parts(self.data(), self.len) }
    }
}

impl<T> DerefMut for Buffer<'_, T> {
    fn deref_mut(&mut self) -> &mut [T] {
        // SAFETY: el dueño presta el prefijo iniciado en exclusiva.
        unsafe { std::slice::from_raw_parts_mut(self.data(), self.len) }
    }
}

impl<T> Drop for Buffer<'_, T> {
    fn drop(&mut self) {
        // Allocation se destruye después, incluso si falla un destructor.
        self.clear();
    }
}

impl<T> Extend<T> for Buffer<'_, T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        let iter = iter.into_iter();
        self.reserve(iter.size_hint().0);
        for item in iter {
            self.push(item);
        }
    }
}

/// Parámetro &T[]: puede cambiar el largo tanto de un Vec como de un
/// trozo prestado, sin perder la memoria de origen al crecer.
pub trait Array<T>: DerefMut<Target = [T]> {
    fn capacity(&self) -> usize;
    fn reserve(&mut self, additional: usize);
    fn push(&mut self, value: T);
    fn pop(&mut self) -> Option<T>;
    fn insert(&mut self, at: usize, value: T);
    fn remove(&mut self, at: usize) -> T;
    fn clear(&mut self);
}

macro_rules! array {
    ($container:ty) => {
        impl<T> Array<T> for $container {
            fn capacity(&self) -> usize { self.capacity() }
            fn reserve(&mut self, additional: usize) { self.reserve(additional) }
            fn push(&mut self, value: T) { self.push(value) }
            fn pop(&mut self) -> Option<T> { self.pop() }
            fn insert(&mut self, at: usize, value: T) { self.insert(at, value) }
            fn remove(&mut self, at: usize) -> T { self.remove(at) }
            fn clear(&mut self) { self.clear() }
        }
    };
}

array!(Vec<T>);
array!(Buffer<'_, T>);

impl<T> dyn Array<T> + '_ {
    pub fn extend(&mut self, items: impl IntoIterator<Item = T>) {
        for item in items {
            self.push(item);
        }
    }

    pub fn extend_from_slice(&mut self, items: &[T])
    where
        T: Clone,
    {
        self.extend(items.iter().cloned());
    }

    pub fn splice(&mut self, range: Range<usize>, items: impl IntoIterator<Item = T>) {
        insert_many(self, range, items);
    }
}

// El emisor usa splice solo para insertar en un intervalo vacío.
fn insert_many<T>(values: &mut dyn Array<T>, range: Range<usize>, items: impl IntoIterator<Item = T>) {
    assert_eq!(range.start, range.end);
    for (offset, item) in items.into_iter().enumerate() {
        values.insert(range.start + offset, item);
    }
}

#[cfg(test)]
mod tests {
    use crate::{FAIL_NEXT, MEM};
    use std::cell::Cell;

    struct Count<'a>(&'a Cell<usize>);

    impl Drop for Count<'_> {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }

    #[test]
    fn failed_create_drops_input_once() {
        let drops = Cell::new(0);
        FAIL_NEXT.with(|flag| flag.set(true));
        let zero = MEM.try_create(()).unwrap();
        assert!(MEM.try_create(Count(&drops)).is_none());
        assert_eq!(drops.get(), 1);
        MEM.try_create(Count(&drops)).unwrap().dispose();
        assert_eq!(drops.get(), 2);
        zero.dispose();
    }

    #[test]
    fn only_nonempty_allocations_can_fail() {
        FAIL_NEXT.with(|flag| flag.set(true));
        assert!(MEM.try_alloc::<u64>(0).unwrap().is_empty());
        assert!(MEM.try_alloc::<()>(usize::MAX).unwrap().is_empty());
        assert!(MEM.try_alloc::<u64>(1).is_none());
        assert!(MEM.try_alloc::<u64>(usize::MAX).is_none());
        let mut values = MEM.try_alloc::<u64>(2).unwrap();
        assert_eq!((values.len(), values.capacity()), (0, 2));
        values.extend([1, 2, 3]);
        assert_eq!(values, [1, 2, 3]);
    }
}
