use std::sync::atomic::{AtomicUsize, Ordering};
use zrrt::global::Global;

#[test]
fn una_sola_celda_y_una_sola_llave() {
    static INICIOS: AtomicUsize = AtomicUsize::new(0);
    static TEXTO: Global<String, usize> = Global::__zr_new(|| {
        INICIOS.fetch_add(1, Ordering::Relaxed);
        String::from("inicio")
    });

    let hilo = std::thread::spawn(|| {
        assert_eq!(TEXTO.__zr_read().len(), 6);
        TEXTO.__zr_key(|| 42)
    });
    let llave = TEXTO.__zr_key(|| 7);
    let _ = TEXTO.__zr_read().len();
    assert!(std::ptr::eq(llave, hilo.join().unwrap()));
    TEXTO.__zr_write().push('!');
    assert_eq!(*TEXTO.__zr_read(), "inicio!");
    assert_eq!(INICIOS.load(Ordering::Relaxed), 1);
}

#[test]
fn un_fallo_libera_el_prestamo_y_conserva_la_escritura() {
    static N: Global<i32> = Global::__zr_new(|| 1);
    let fallo = std::panic::catch_unwind(|| {
        let mut valor = N.__zr_write();
        *valor += 1;
        panic!("falló el cuerpo");
    });
    assert!(fallo.is_err());
    assert_eq!(N.__zr_copy(), 2);
    *N.__zr_write() = 3;
    assert_eq!(N.__zr_copy(), 3);
}
