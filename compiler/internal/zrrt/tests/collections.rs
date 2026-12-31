use std::cell::RefCell;
use std::hash::{Hash, Hasher};
use zrrt::collections::{HashMap, HashSet};

#[test]
fn vista_y_prestamo_exclusivo() {
    let mut m = HashMap::new();
    m.get_or_set(String::from("rojo"), vec![]).push(1);
    m.get_or_set(String::from("rojo"), vec![100]).push(2);
    let text = String::from("rojo y azul");
    let key = &text[..4];
    assert_eq!(m.get(key), Some(&vec![1, 2]));
    assert!(m.contains(key));
    assert_eq!(m.try_set(key.to_owned(), vec![]), Err("key already present"));
    assert_eq!(m.remove(key), Ok(vec![1, 2]));
    assert_eq!(m.remove(key), Err("key not found"));
    assert_eq!(m.get(key), None);
}

#[derive(PartialEq, Eq)]
struct Clave(i32);

impl Hash for Clave {
    fn hash<H: Hasher>(&self, h: &mut H) {
        h.write_u8(0);
    }
}

#[test]
fn colisiones_huecos_y_compactacion_sin_clonar() {
    let mut m = HashMap::new();
    for n in 0..8 {
        m.set(Clave(n), n);
    }
    m.set(Clave(3), 30);
    for n in [2, 0, 6, 4, 5] {
        assert_eq!(m.remove(&Clave(n)), Ok(n));
        assert!(!m.contains(&Clave(n)));
        assert_eq!(m.get(&Clave(7)), Some(&7));
    }
    m.try_set(Clave(0), 10).unwrap();
    assert_eq!(m.len(), 4);
    assert_eq!(m.keys().map(|k| k.0).collect::<Vec<_>>(), [1, 3, 7, 0]);
    assert_eq!(m.values().copied().collect::<Vec<_>>(), [1, 30, 7, 10]);
}

#[test]
fn conjunto_sin_duplicados() {
    let mut s = HashSet::new();
    s.add(String::from("b"));
    s.try_add(String::from("a")).unwrap();
    s.add(String::from("b"));
    assert_eq!(s.try_add(String::from("a")), Err("already present"));
    assert_eq!(s.len(), 2);
    assert_eq!(s.iter().map(String::as_str).collect::<Vec<_>>(), ["b", "a"]);
    let copy = s.clone();
    s.remove("b").unwrap();
    assert_eq!(s.remove("b"), Err("not found"));
    assert!(s.contains("a"));
    s.add(String::from("b"));
    assert!(copy == s);
    s.clear();
    assert!(copy != s);
    assert_eq!(s.len(), 0);
}

#[test]
fn igualdad_sin_orden_y_copia_independiente() {
    let mut m = HashMap::new();
    m.set(1, None);
    m.set(2, Some(20));
    let mut copy = m.clone();
    assert_eq!(copy.remove(&1), Ok(None));
    assert!(m != copy);
    copy.set(1, None);
    assert!(m == copy);
    copy.set(1, Some(5));
    assert!(m != copy);
    assert!(m.contains(&1));
    assert_eq!(m.get(&1), Some(&None));
}

struct Dato<'a>(i32, &'a RefCell<Vec<i32>>);

impl Drop for Dato<'_> {
    fn drop(&mut self) {
        self.1.borrow_mut().push(self.0);
    }
}

#[test]
fn suelta_en_orden_una_sola_vez() {
    let log = RefCell::new(Vec::new());
    {
        let mut m = HashMap::new();
        for i in 0..4 {
            m.set(i, Dato(i, &log));
        }
        m.set(1, Dato(4, &log));
        assert!(m.try_set(2, Dato(5, &log)).is_err());
        let removed = m.remove(&0).unwrap();
        assert_eq!(*log.borrow(), [1, 5]);
        m.clear();
        assert_eq!(*log.borrow(), [1, 5, 4, 2, 3]);
        drop(removed);
        m.set(2, Dato(6, &log));
        m.set(1, Dato(7, &log));
    }
    assert_eq!(*log.borrow(), [1, 5, 4, 2, 3, 0, 6, 7]);
}

#[derive(PartialEq, Eq, Hash)]
struct Ficha(i32);

impl Clone for Ficha {
    fn clone(&self) -> Self {
        Self(self.0 + 10)
    }
}

#[test]
fn reconstruye_las_posiciones_con_las_claves_clonadas() {
    let mut m = HashMap::new();
    m.set(Ficha(2), Ficha(4));
    m.set(Ficha(1), Ficha(3));
    let copia = m.clone();
    assert_eq!(copia.keys().map(|k| k.0).collect::<Vec<_>>(), [12, 11]);
    assert_eq!(copia.get(&Ficha(12)).unwrap().0, 14);
    assert_eq!(m.get(&Ficha(2)).unwrap().0, 4);
    assert!(!copia.contains(&Ficha(2)));
}

#[test]
fn las_manijas_comparan_la_caja_sin_comparar_su_contenido() {
    use zrrt::refs::Ref;

    struct SinIgualdad;
    let mut m = HashMap::new();
    m.set(1, Ref::__zr_new(SinIgualdad));
    let mut otra = m.clone();
    assert!(m == otra);
    otra.set(1, Ref::__zr_new(SinIgualdad));
    assert!(m != otra);
}

// Compara la tabla con un modelo sin hash. Una clave que choca a propósito
// llena grupos largos y obliga a cerrar huecos que dan la vuelta a la tabla.
#[derive(Clone, PartialEq, Eq, Debug)]
struct Choca(u32, u64);

impl std::hash::Hash for Choca {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (self.0 as u64 % self.1).hash(state);
    }
}

#[test]
fn operaciones_al_azar_contra_un_modelo() {
    for (semilla, clases, claves) in [(1u64, 1u64, 40u32), (2, 3, 60), (3, 1 << 32, 50), (4, 1 << 32, 3000), (5, 17, 400)] {
        let mut azar = semilla.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let mut dado = |n: u32| {
            azar ^= azar << 13;
            azar ^= azar >> 7;
            azar ^= azar << 17;
            (azar >> 20) as u32 % n
        };
        let mut mapa = HashMap::new();
        let mut modelo: Vec<(Choca, u32)> = Vec::new();
        for paso in 0..20_000u32 {
            let k = Choca(dado(claves), clases);
            let puesto = modelo.iter().position(|(m, _)| *m == k);
            match dado(100) {
                0..=39 => {
                    mapa.set(k.clone(), paso);
                    match puesto {
                        Some(i) => modelo[i].1 = paso,
                        None => modelo.push((k, paso)),
                    }
                }
                40..=49 => {
                    assert_eq!(mapa.try_set(k.clone(), paso).is_ok(), puesto.is_none());
                    if puesto.is_none() {
                        modelo.push((k, paso));
                    }
                }
                50..=57 => {
                    *mapa.get_or_set(k.clone(), paso) += 1;
                    match puesto {
                        Some(i) => modelo[i].1 += 1,
                        None => modelo.push((k, paso + 1)),
                    }
                }
                58..=98 => assert_eq!(mapa.remove(&k).ok(), puesto.map(|i| modelo.remove(i).1)),
                _ if dado(20) == 0 => {
                    mapa.clear();
                    modelo.clear();
                }
                _ => {}
            }
            let k = Choca(dado(claves), clases);
            assert_eq!(mapa.get(&k), modelo.iter().find(|(m, _)| *m == k).map(|(_, v)| v));
            assert_eq!(mapa.len(), modelo.len());
            if paso % 64 == 0 {
                assert!(mapa.iter().eq(modelo.iter()), "orden distinto en el paso {paso}");
            }
        }
    }
}
