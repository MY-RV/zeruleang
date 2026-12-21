use std::cell::Cell;
use zrrt::pointer::Ptr;
use zrrt::MEM;

#[test]
fn dirección_expuesta_y_lectura_de_bytes_propios() {
    let mut value = 0x1234u16;
    let address = (&raw mut value) as usize;
    let p = MEM.__zr_at::<u16>(address);
    assert_eq!(p.__zr_read_volatile(), 0x1234);
    p.__zr_write_volatile(0xabcd);
    assert_eq!(MEM.__zr_bytes(&p), &0xabcdu16.to_ne_bytes());
    assert_eq!(value, 0xabcd);
}

#[test]
#[should_panic(expected = "dirección nula")]
fn cero_falla_al_construir_la_dirección() {
    let _ = MEM.__zr_at::<u32>(0);
}

#[test]
fn copia_desde_el_mismo_buffer() {
    let mut values = vec![1u32, 2, 3, 4];
    let p = Ptr::__zr_index_mut(0, &mut values);
    let q = Ptr::__zr_index_mut(1, &mut values);
    let end = q.__zr_add(3);
    p.__zr_copy_to(&q, 3);
    assert_eq!(end.__zr_sub(1).__zr_read_volatile(), 3);
    q.__zr_copy_to(&p, 3);
    p.__zr_copy_to_non_overlapping(&end, 0);
    assert_eq!(values, [1, 2, 3, 3]);
}

#[test]
fn solo_se_destruyen_valores_iniciados() {
    struct Recurso<'a>(&'a Cell<u32>);
    impl Drop for Recurso<'_> {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }

    let drops = Cell::new(0);
    drop(MEM.__zr_uninit::<Recurso>());
    let mut slot = MEM.__zr_uninit::<Recurso>();
    let p = slot.__zr_ptr();
    p.clone_ptr().__zr_write(Recurso(&drops));
    assert_eq!(drops.get(), 0);
    p.__zr_write(Recurso(&drops));
    assert_eq!(drops.get(), 1);
    let value = slot.__zr_assume_init();
    assert_eq!(drops.get(), 1);
    drop(value);
    assert_eq!(drops.get(), 2);
}

#[test]
fn reinterpretar_no_exige_la_alineación_del_destino_en_el_origen() {
    let bytes = 1.5f64.to_ne_bytes();
    assert_eq!(MEM.__zr_reinterpret::<f64, _>(bytes), 1.5);
}
