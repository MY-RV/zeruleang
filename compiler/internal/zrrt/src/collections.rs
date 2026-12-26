//! Las entradas tienen un solo dueño y se recorren en orden de inserción.
//! La tabla guarda únicamente posiciones, incluso para claves que no se clonan.

use std::borrow::Borrow;
use std::collections::HashMap as Table;
use std::hash::{BuildHasher, Hash, RandomState};

// Cada hash ocupa los puestos 0..n de su grupo. Normalmente solo hay uno.
type Slot = (u64, usize);

pub struct HashMap<K, V> {
    entries: Vec<Option<(K, V)>>,
    positions: Table<Slot, usize, RandomState>,
}

impl<K, V> HashMap<K, V> {
    pub fn new() -> Self {
        Self { entries: Vec::new(), positions: Table::new() }
    }

    pub fn len(&self) -> usize {
        self.positions.len()
    }

    pub fn iter(&self) -> impl Iterator<Item = &(K, V)> + Clone {
        self.entries.iter().flatten()
    }

    pub fn keys(&self) -> impl Iterator<Item = &K> + Clone {
        self.iter().map(|(key, _)| key)
    }

    pub fn values(&self) -> impl Iterator<Item = &V> + Clone {
        self.iter().map(|(_, value)| value)
    }

    pub fn clear(&mut self) {
        self.positions.clear();
        for entry in self.entries.drain(..) {
            drop(entry);
        }
    }
}

impl<K, V> Drop for HashMap<K, V> {
    fn drop(&mut self) {
        self.clear();
    }
}

impl<K: Hash + Eq, V> HashMap<K, V> {
    // Ante una colisión manda la igualdad de las claves. Si no hay coincidencia,
    // devolvemos el primer puesto libre para insertar sin calcular el hash otra vez.
    fn locate<Q: Hash + Eq + ?Sized>(&self, key: &Q) -> (Slot, Option<usize>)
    where
        K: Borrow<Q>,
    {
        let mut slot = (self.positions.hasher().hash_one(key), 0);
        while let Some(&i) = self.positions.get(&slot) {
            let (stored, _) = self.entries[i].as_ref().unwrap();
            if <K as Borrow<Q>>::borrow(stored) == key {
                return (slot, Some(i));
            }
            slot.1 += 1;
        }
        (slot, None)
    }

    fn insert(&mut self, slot: Slot, key: K, value: V) -> usize {
        let i = self.entries.len();
        self.entries.push(Some((key, value)));
        self.positions.insert(slot, i);
        i
    }

    pub fn set(&mut self, key: K, value: V) {
        match self.locate(&key) {
            (_, Some(i)) => self.entries[i].as_mut().unwrap().1 = value,
            (slot, None) => {
                self.insert(slot, key, value);
            }
        }
    }

    pub fn try_set(&mut self, key: K, value: V) -> Result<(), &'static str> {
        let (slot, found) = self.locate(&key);
        if found.is_some() {
            return Err("la clave ya está");
        }
        self.insert(slot, key, value);
        Ok(())
    }

    pub fn get_or_set(&mut self, key: K, value: V) -> &mut V {
        let (slot, found) = self.locate(&key);
        let i = found.unwrap_or_else(|| self.insert(slot, key, value));
        &mut self.entries[i].as_mut().unwrap().1
    }

    pub fn get<Q: Hash + Eq + ?Sized>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
    {
        let i = self.locate(key).1?;
        Some(&self.entries[i].as_ref().unwrap().1)
    }

    pub fn contains<Q: Hash + Eq + ?Sized>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
    {
        self.get(key).is_some()
    }

    pub fn remove<Q: Hash + Eq + ?Sized>(&mut self, key: &Q) -> Result<V, &'static str>
    where
        K: Borrow<Q>,
    {
        let (slot, found) = self.locate(key);
        let i = found.ok_or("la clave no está")?;
        // Cerramos el hueco del grupo en la tabla, sin mover ninguna entrada.
        let mut last = slot;
        while self.positions.contains_key(&(last.0, last.1 + 1)) {
            last.1 += 1;
        }
        let pos = self.positions.remove(&last).unwrap();
        if last != slot {
            self.positions.insert(slot, pos);
        }
        let (_, value) = self.entries[i].take().unwrap();
        if self.entries.len() - self.len() > self.len() {
            let mut compact = Self::new();
            for (k, v) in self.entries.drain(..).flatten() {
                compact.set(k, v);
            }
            *self = compact;
        }
        Ok(value)
    }
}

impl<K: Hash + Eq + Clone, V: Clone> Clone for HashMap<K, V> {
    fn clone(&self) -> Self {
        // Una clave con [clone] propio puede cambiar de hash al copiarla.
        let mut copy = Self::new();
        for (k, v) in self.iter() {
            copy.set(k.clone(), v.clone());
        }
        copy
    }
}

impl<K: Hash + Eq, V: PartialEq> PartialEq for HashMap<K, V> {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.iter().all(|(k, v)| other.get(k) == Some(v))
    }
}

pub struct HashSet<T>(HashMap<T, ()>);

impl<T> HashSet<T> {
    pub fn new() -> Self {
        Self(HashMap::new())
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> + Clone {
        self.0.keys()
    }
}

impl<T: Hash + Eq> HashSet<T> {
    pub fn add(&mut self, value: T) {
        self.0.set(value, ());
    }

    pub fn try_add(&mut self, value: T) -> Result<(), &'static str> {
        self.0.try_set(value, ()).map_err(|_| "ya está")
    }

    pub fn contains<Q: Hash + Eq + ?Sized>(&self, value: &Q) -> bool
    where
        T: Borrow<Q>,
    {
        self.0.contains(value)
    }

    pub fn remove<Q: Hash + Eq + ?Sized>(&mut self, value: &Q) -> Result<(), &'static str>
    where
        T: Borrow<Q>,
    {
        self.0.remove(value).map_err(|_| "no está")
    }
}

impl<T: Hash + Eq + Clone> Clone for HashSet<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T: Hash + Eq> PartialEq for HashSet<T> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

// Dentro de un valor compuesto la igualdad de manijas sigue mirando
// únicamente la identidad de la caja. Nunca toma el candado.
impl<T> PartialEq for crate::refs::RefLock<T> {
    fn eq(&self, other: &Self) -> bool {
        self.__zr_same_box(other)
    }
}

macro_rules! igualdad_de_manija {
    ($tipo:ident) => {
        impl<T> PartialEq for crate::refs::$tipo<T> {
            fn eq(&self, other: &Self) -> bool {
                self.__zr_read() == other.__zr_read()
            }
        }
    };
}

igualdad_de_manija!(Ref);
igualdad_de_manija!(IRef);
igualdad_de_manija!(VRef);
igualdad_de_manija!(WriteLock);
