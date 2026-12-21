//! El trozo del asignador global usa el mismo Vec que los demás arrays.
//! El largo solo avanza al insertar valores ya construidos.

use std::alloc::{handle_alloc_error, Layout};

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
