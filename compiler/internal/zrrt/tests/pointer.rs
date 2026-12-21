use std::cell::Cell;
use std::rc::Rc;
use zrrt::pointer::Ptr;

#[test]
fn campo_alineado_y_accesos_sucesivos() {
    #[repr(align(128))]
    struct Aligned(u64);

    let mut pair = (0u8, Aligned(3));
    let raw = &raw mut pair.1;
    let p = Ptr::__zr_addr(raw);
    assert_eq!(p.addr(), raw as usize);
    assert_eq!(p.addr() % 128, 0);
    let mut q = p.clone_ptr();
    let before = p.__zr_borrow().0;
    q.__zr_mut().0 = before + 1;
    assert_eq!(p.__zr_borrow().0, 4);
    p.__zr_write(Aligned(5));
    assert_eq!(pair.1.0, 5);
}

#[test]
fn solo_se_suelta_el_valor_reemplazado() {
    struct Value(Rc<Cell<usize>>, usize);

    impl Drop for Value {
        fn drop(&mut self) {
            self.0.set(self.0.get() + self.1);
        }
    }

    let drops = Rc::new(Cell::new(0));
    {
        let mut values = vec![Value(drops.clone(), 1)];
        let p = Ptr::__zr_addr(&raw mut values[0]);
        let q = p.clone_ptr();
        assert_eq!(q.__zr_borrow().1, 1);
        p.__zr_write(Value(drops.clone(), 10));
        assert_eq!(drops.get(), 1);
        assert_eq!(q.__zr_borrow().1, 10);
        values.reserve(128);
        // Después del posible traslado solo se transportan las direcciones.
        assert_eq!(p.addr(), q.addr());
    }
    assert_eq!(drops.get(), 11);
}

#[test]
fn la_dirección_cruza_aunque_el_dato_sea_local() {
    let mut local = Rc::new(42);
    let p = Ptr::__zr_addr(&raw mut local);
    let returned = std::thread::spawn(move || p).join().unwrap();
    assert_eq!(**returned.__zr_borrow(), 42);
}

#[test]
fn el_reemplazo_queda_instalado_si_falla_drop() {
    use std::panic::{catch_unwind, AssertUnwindSafe};

    struct Value(bool);

    impl Drop for Value {
        fn drop(&mut self) {
            assert!(!self.0, "falló el destructor anterior");
        }
    }

    let mut value = Value(true);
    let p = Ptr::__zr_addr(&raw mut value);
    let result = catch_unwind(AssertUnwindSafe(|| p.__zr_write(Value(false))));
    assert!(result.is_err());
    assert!(!p.__zr_borrow().0);
}
