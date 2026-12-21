use std::cell::Cell;
use std::rc::Rc;
use zrrt::owner::{Arena, Owned};

struct Cuenta(Rc<Cell<usize>>);

impl Drop for Cuenta {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}

#[test]
fn dirección_fija_y_destrucción_única() {
    let count = Rc::new(Cell::new(0));
    let owner = Owned::new((Cuenta(count.clone()), 5u64));
    let addr = owner.addr();
    let ptr = owner.ptr();
    let mut owners = vec![owner];
    let mut owner = owners.pop().unwrap();
    owner.get_mut().1 += 1;
    assert_eq!(owner.addr(), addr);
    assert_eq!(ptr.clone_ptr().addr(), addr);
    // SAFETY: el valor sigue vivo y el préstamo exclusivo anterior ya terminó.
    let value = unsafe { ptr.follow_trusted() };
    assert_eq!(value.1, 6);
    owner.dispose();
    assert_eq!(count.get(), 1);

    {
        let _owner = Owned::new(Cuenta(count.clone()));
    }
    assert_eq!(count.get(), 2);
}

#[test]
fn el_reemplazo_sobrevive_al_panico_del_destructor_anterior() {
    use std::cell::RefCell;
    use std::panic::{catch_unwind, panic_any, AssertUnwindSafe};

    struct Value {
        id: u8,
        drops: Rc<RefCell<Vec<(u8, usize)>>>,
    }

    impl Drop for Value {
        fn drop(&mut self) {
            let addr = self as *const Self as usize;
            self.drops.borrow_mut().push((self.id, addr));
            if self.id == 1 {
                panic_any("destructor del valor anterior");
            }
        }
    }

    let drops = Rc::new(RefCell::new(Vec::new()));
    let owner = Owned::new(Value {
        id: 1,
        drops: drops.clone(),
    });
    let addr = owner.addr();
    let ptr = owner.ptr();
    let replacement = Value {
        id: 2,
        drops: drops.clone(),
    };
    let panic = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: el dueño mantiene viva la reserva y no hay otros accesos durante el reemplazo.
        unsafe { ptr.write_trusted(replacement) };
    }))
    .unwrap_err();

    assert_eq!(
        panic.downcast_ref::<&str>(),
        Some(&"destructor del valor anterior")
    );
    assert_eq!(owner.addr(), addr);
    assert_eq!(owner.get().id, 2);
    assert_eq!(drops.borrow().len(), 1);
    let (id, previous_addr) = drops.borrow()[0];
    assert_eq!(id, 1);
    assert_ne!(
        previous_addr, addr,
        "el valor anterior se destruye fuera de la reserva"
    );

    owner.dispose();
    assert_eq!(drops.borrow().as_slice(), &[(1, previous_addr), (2, addr)]);
}

#[test]
fn arena_conserva_direcciones_y_destruye_cada_valor() {
    let count = Rc::new(Cell::new(0));
    let arena = Arena::new();
    let first = arena.create((Cuenta(count.clone()), 0u64));
    let first_addr = first.addr();
    let others: Vec<_> = (1..10_000)
        .map(|i| arena.create((Cuenta(count.clone()), i as u64)))
        .collect();
    assert!(arena.chunks() >= 2);
    assert_eq!(first.addr(), first_addr);
    for (i, owner) in others.iter().enumerate() {
        assert_eq!(owner.get().1, i as u64 + 1);
        assert_eq!(owner.addr() % std::mem::align_of::<(Cuenta, u64)>(), 0);
    }

    let ptr = first.ptr();
    // SAFETY: `first` mantiene vivo el valor y no hay otro acceso a él durante el reemplazo.
    unsafe { ptr.write_trusted((Cuenta(count.clone()), 99)) };
    assert_eq!(count.get(), 1);
    assert_eq!(first.get().1, 99);
    first.dispose();
    drop(others);
    assert_eq!(count.get(), 10_001);
    drop(arena);
    assert_eq!(count.get(), 10_001);
}

#[test]
fn arena_respeta_una_alineación_mayor_que_la_del_bloque_anterior() {
    #[repr(align(256))]
    struct Aligned(u8);

    let arena = Arena::new();
    let first = arena.create(1u8);
    let second = arena.create(Aligned(2));
    assert_eq!(second.addr() % std::mem::align_of::<Aligned>(), 0);
    assert_eq!(*first.get(), 1);
    assert_eq!(second.get().0, 2);
}

#[test]
fn tamaño_cero_ejecuta_drop_sin_reservar_un_bloque() {
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

    static DROPS: AtomicUsize = AtomicUsize::new(0);

    struct Empty;

    impl Drop for Empty {
        fn drop(&mut self) {
            DROPS.fetch_add(1, Relaxed);
        }
    }

    let arena = Arena::new();
    arena.create(Empty).dispose();
    Owned::new(Empty).dispose();
    assert_eq!(arena.chunks(), 0);
    assert_eq!(DROPS.load(Relaxed), 2);
}
