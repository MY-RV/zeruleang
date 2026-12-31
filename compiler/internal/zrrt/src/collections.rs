//! Las entradas tienen un solo dueño y se recorren en orden de inserción.
//! Aparte va una tabla de posiciones con sondeo lineal: cada operación calcula
//! el hash una sola vez, y las claves nunca se clonan.

use std::borrow::Borrow;
use std::hash::{BuildHasher, Hash, RandomState};

struct Entry<K, V> {
    hash: u64,
    pair: Option<(K, V)>, // None es el hueco de una entrada quitada.
}

// Un puesto junta la posición más uno, en los 40 bits bajos, y los bits altos
// del hash, que descartan casi todas las claves distintas sin ir a mirarlas.
const POSITION: u64 = (1 << 40) - 1;
const EMPTY: u64 = 0;
const MIN_TABLE: usize = 8;

pub struct HashMap<K, V> {
    entries: Vec<Entry<K, V>>,
    table: Vec<u64>, // Vacía o de tamaño potencia de dos, con un cuarto libre.
    len: usize,
    hasher: RandomState,
}

impl<K, V> HashMap<K, V> {
    pub fn new() -> Self {
        Self { entries: Vec::new(), table: Vec::new(), len: 0, hasher: RandomState::new() }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn iter(&self) -> impl Iterator<Item = &(K, V)> + Clone {
        self.entries.iter().filter_map(|entry| entry.pair.as_ref())
    }

    pub fn keys(&self) -> impl Iterator<Item = &K> + Clone {
        self.iter().map(|(key, _)| key)
    }

    pub fn values(&self) -> impl Iterator<Item = &V> + Clone {
        self.iter().map(|(_, value)| value)
    }

    pub fn clear(&mut self) {
        self.table.clear();
        self.len = 0;
        for entry in self.entries.drain(..) {
            drop(entry);
        }
    }

    // Vuelve a colocar las entradas vivas, sin huecos, con sitio para una más.
    fn rebuild(&mut self) {
        self.entries.retain(|entry| entry.pair.is_some());
        let size = ((self.len + 1) * 2).next_power_of_two().max(MIN_TABLE);
        self.table.clear();
        self.table.resize(size, EMPTY);
        for i in 0..self.entries.len() {
            self.place(self.entries[i].hash, i);
        }
    }

    fn place(&mut self, hash: u64, position: usize) {
        let mask = self.table.len() - 1;
        let mut slot = hash as usize & mask;
        while self.table[slot] != EMPTY {
            slot = (slot + 1) & mask;
        }
        self.table[slot] = hash & !POSITION | (position as u64 + 1);
    }

    fn insert(&mut self, hash: u64, key: K, value: V) -> usize {
        if (self.len + 1) * 4 > self.table.len() * 3 {
            self.rebuild();
        }
        let i = self.entries.len();
        assert!((i as u64) < POSITION, "capacity overflow");
        self.entries.push(Entry { hash, pair: Some((key, value)) });
        self.place(hash, i);
        self.len += 1;
        i
    }

    // Cierra el hueco de la tabla corriendo hacia atrás los puestos que
    // siguen, para que ninguna búsqueda se corte antes de tiempo.
    fn vacate(&mut self, mut free: usize) {
        let mask = self.table.len() - 1;
        let mut next = (free + 1) & mask;
        while self.table[next] != EMPTY {
            let i = (self.table[next] & POSITION) as usize - 1;
            let home = self.entries[i].hash as usize & mask;
            if (next.wrapping_sub(home) & mask) >= (next.wrapping_sub(free) & mask) {
                self.table[free] = self.table[next];
                free = next;
            }
            next = (next + 1) & mask;
        }
        self.table[free] = EMPTY;
    }
}

impl<K, V> Drop for HashMap<K, V> {
    fn drop(&mut self) {
        self.clear();
    }
}

impl<K: Hash + Eq, V> HashMap<K, V> {
    // El hash de la clave y, si está, su puesto en la tabla y su posición.
    fn locate<Q: Hash + Eq + ?Sized>(&self, key: &Q) -> (u64, Option<(usize, usize)>)
    where
        K: Borrow<Q>,
    {
        let hash = self.hasher.hash_one(key);
        if self.table.is_empty() {
            return (hash, None);
        }
        let mask = self.table.len() - 1;
        let mut slot = hash as usize & mask;
        loop {
            let value = self.table[slot];
            if value == EMPTY {
                return (hash, None);
            }
            if value & !POSITION == hash & !POSITION {
                let i = (value & POSITION) as usize - 1;
                let entry = &self.entries[i];
                if entry.hash == hash && <K as Borrow<Q>>::borrow(&entry.pair.as_ref().unwrap().0) == key {
                    return (hash, Some((slot, i)));
                }
            }
            slot = (slot + 1) & mask;
        }
    }

    fn value_mut(&mut self, i: usize) -> &mut V {
        &mut self.entries[i].pair.as_mut().unwrap().1
    }

    pub fn set(&mut self, key: K, value: V) {
        match self.locate(&key) {
            (_, Some((_, i))) => *self.value_mut(i) = value,
            (hash, None) => {
                self.insert(hash, key, value);
            }
        }
    }

    pub fn try_set(&mut self, key: K, value: V) -> Result<(), &'static str> {
        let (hash, found) = self.locate(&key);
        if found.is_some() {
            return Err("key already present");
        }
        self.insert(hash, key, value);
        Ok(())
    }

    pub fn get_or_set(&mut self, key: K, value: V) -> &mut V {
        let i = match self.locate(&key) {
            (_, Some((_, i))) => i,
            (hash, None) => self.insert(hash, key, value),
        };
        self.value_mut(i)
    }

    pub fn get<Q: Hash + Eq + ?Sized>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
    {
        let (_, i) = self.locate(key).1?;
        self.entries[i].pair.as_ref().map(|(_, value)| value)
    }

    pub fn contains<Q: Hash + Eq + ?Sized>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
    {
        self.locate(key).1.is_some()
    }

    pub fn remove<Q: Hash + Eq + ?Sized>(&mut self, key: &Q) -> Result<V, &'static str>
    where
        K: Borrow<Q>,
    {
        let (slot, i) = self.locate(key).1.ok_or("key not found")?;
        self.vacate(slot);
        self.len -= 1;
        let (_, value) = self.entries[i].pair.take().unwrap();
        // La tabla se ajusta a lo que queda, así que limpiar cuesta lo mismo
        // que las veces que se quitó algo desde la limpieza anterior.
        if self.entries.len() - self.len > self.len.max(MIN_TABLE) {
            self.rebuild();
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
        self.0.try_set(value, ()).map_err(|_| "already present")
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
        self.0.remove(value).map_err(|_| "not found")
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
