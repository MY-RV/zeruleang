use std::cell::{Cell, RefCell};
use std::panic::{catch_unwind, AssertUnwindSafe};
use zrrt::buffer::Array;
use zrrt::owner::{borrow, Arena, Borrowed, Memory, Ptr};
use zrrt::MEM;

#[derive(Default)]
struct Count {
    bytes: Cell<usize>,
    fail: Cell<bool>,
}

impl Memory for Count {
    fn reserve(&self, bytes: usize, align: usize) -> Option<Ptr<u8>> {
        assert_ne!(bytes, 0);
        if self.fail.get() {
            return None;
        }
        let p = MEM.reserve(bytes, align)?;
        assert_eq!(p.addr() % align, 0);
        self.bytes.set(self.bytes.get() + bytes);
        Some(p)
    }

    fn release(&self, p: Ptr<u8>, bytes: usize, align: usize) {
        self.bytes.set(self.bytes.get().checked_sub(bytes).unwrap());
        MEM.release(p, bytes, align);
    }
}

fn create(m: &dyn Memory) -> Borrowed<'_, u64> {
    borrow(m).create(7)
}

fn grow(xs: &mut dyn Array<u64>) {
    xs.extend([1, 4]);
    xs.splice(1..1, [2, 3]);
    xs.extend_from_slice(&[5, 6]);
    assert_eq!(xs.remove(1), 2);
    assert_eq!(xs.pop(), Some(6));
    assert_eq!(&xs[..], &[1, 3, 4, 5]);
}

#[test]
fn dueño_y_trozo_devuelven_a_su_memoria() {
    let m = Count::default();
    let value = create(&m);
    assert_eq!(m.bytes.get(), 8);
    assert_eq!(*value.get(), 7);
    let mut xs = borrow(&m).alloc::<u64>(1);
    assert_eq!(m.bytes.get(), 16);
    grow(&mut xs);
    grow(&mut vec![]);
    assert_eq!(m.bytes.get(), 8 + xs.capacity() * 8);
    xs.resize(8, 9);
    assert_eq!(&xs[4..], &[9; 4]);
    let p = Ptr::<u64>::__zr_index_mut(1, &mut xs);
    assert_eq!(p.addr(), xs.as_ptr().wrapping_add(1) as usize);
    drop(xs);
    value.dispose();
    assert_eq!(m.bytes.get(), 0);
    assert_eq!(std::mem::size_of_val(&MEM.create(1)), std::mem::size_of::<usize>());
}

struct Record<'a>(usize, &'a RefCell<Vec<usize>>);

impl Drop for Record<'_> {
    fn drop(&mut self) {
        self.1.borrow_mut().push(self.0);
    }
}

#[test]
fn fallo_de_reserva_y_de_inicialización() {
    let m = Count::default();
    let log = RefCell::new(vec![]);
    m.fail.set(true);
    assert!(borrow(&m).try_create(Record(1, &log)).is_none());
    assert!(borrow(&m).try_alloc::<u64>(1).is_none());
    assert!(borrow(&m).try_alloc::<u64>(0).is_some());
    assert!(borrow(&m).try_alloc::<()>(usize::MAX).is_some());
    assert!(borrow(&m).try_create(()).is_some());
    m.fail.set(false);
    assert!(borrow(&m).try_alloc::<u64>(usize::MAX).is_none());
    let result = catch_unwind(AssertUnwindSafe(|| {
        let mut values = borrow(&m).alloc(2);
        for i in 2..5 {
            values.push(Record(i, &log));
        }
        panic!("falló map");
    }));
    assert!(result.is_err());
    assert_eq!(&*log.borrow(), &[1, 2, 3, 4]);
    assert_eq!(m.bytes.get(), 0);
}

#[test]
fn la_arena_comparte_bloques_y_conserva_los_tramos() {
    fn shared<T: Send + Sync>() {}
    shared::<Arena>();
    let arena = Arena::new();
    let other = arena.clone();
    assert!(arena.reserve(1, 3).is_none());
    assert!(MEM.reserve(usize::MAX, 8).is_none());
    assert!(arena.reserve(0, 1).is_none());
    assert_eq!(arena.chunks(), 0);
    let first = create(&arena);
    for exponent in 0..=12 {
        let align = 1 << exponent;
        let bytes = 3 * align + 1;
        let p = other.reserve(bytes, align).unwrap();
        assert_eq!(p.addr() % align, 0);
        other.release(p, bytes, align);
    }
    let mut xs = borrow(&other).alloc::<u64>(1);
    xs.extend(0..30_000);
    assert_eq!(*first.get(), 7);
    assert_eq!(xs[29_999], 29_999);
    assert!(arena.chunks() > 1);
    let chunks = arena.chunks();
    drop(xs);
    drop(other);
    assert_eq!(arena.chunks(), chunks);
    assert_eq!(*first.get(), 7);
}

#[test]
fn cambiar_de_representación_conserva_la_reserva_y_los_valores() {
    use zrrt::buffer::Buffer;
    let log = RefCell::new(vec![]);
    let xs = vec![Record(1, &log), Record(2, &log)];
    let address = xs.as_ptr();
    let mut ys = Buffer::from(xs);
    assert_eq!(ys.as_ptr(), address);
    ys.push(Record(3, &log));
    assert!(log.borrow().is_empty());
    drop(ys);
    assert_eq!(&*log.borrow(), &[1, 2, 3]);
    assert!(Buffer::from(Vec::<u64>::new()).is_empty());
    assert_eq!(Buffer::from(vec![(); 2]).len(), 2);
}
