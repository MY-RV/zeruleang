//! Registro de esperas por dirección, compartido entre hilos y tareas.

use crate::lock_word::LockWord;
use std::collections::{BTreeMap, VecDeque};
use std::marker::PhantomData;
use std::mem::size_of;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};

// Las llaves y los intentos en espera comparten la misma palabra. La tabla
// conserva las marcas hasta que se limpie o se retire la dirección.
static BARE: OnceLock<Mutex<BTreeMap<usize, Arc<LockWord>>>> = OnceLock::new();

pub(crate) struct Bare {
    address: usize,
    word: Option<Arc<LockWord>>,
}

impl Bare {
    pub(crate) fn word(&self) -> &LockWord {
        self.word.as_deref().unwrap()
    }
}

pub(crate) fn bare(address: usize) -> Bare {
    let mut table = BARE.get_or_init(Mutex::default).lock().unwrap();
    let word = table.entry(address).or_default().clone();
    Bare { address, word: Some(word) }
}

impl Drop for Bare {
    fn drop(&mut self) {
        // También se descuenta bajo el mutex: dos últimas llaves que se
        // sueltan a la vez no pueden dejar la palabra en la tabla.
        let mut table = BARE.get().unwrap().lock().unwrap();
        let word = self.word.take().unwrap();
        let Some(current) = table.get(&self.address) else { return };
        if Arc::ptr_eq(current, &word) {
            drop(word);
            if Arc::strong_count(current) == 1 && !current.poisoned() {
                table.remove(&self.address);
            }
        }
    }
}

#[derive(Default)]
struct Signal {
    // Una condición espera una escritura, no solo que quede sitio.
    change: bool,
    notified: Mutex<bool>,
    ready: Condvar,
    /// El aviso era para un solo durmiente. Lo escribe wake_one bajo el mutex del registro.
    single: AtomicBool,
    #[cfg(feature = "tokio")]
    async_ready: tokio::sync::Notify,
    #[cfg(not(feature = "tokio"))]
    waker: Mutex<Option<std::task::Waker>>,
}

impl Signal {
    fn notify(&self) {
        *self.notified.lock().unwrap() = true;
        self.ready.notify_one();
        #[cfg(feature = "tokio")]
        self.async_ready.notify_one();
        #[cfg(not(feature = "tokio"))]
        {
            let waker = self.waker.lock().unwrap().take();
            if let Some(waker) = waker {
                waker.wake();
            }
        }
    }
}

type Parking = BTreeMap<usize, VecDeque<Arc<Signal>>>;

static PARKING: OnceLock<Mutex<Parking>> = OnceLock::new();

fn parking() -> &'static Mutex<Parking> {
    PARKING.get_or_init(Mutex::default)
}

fn addr<T>(target: &T) -> usize {
    assert!(
        size_of::<T>() != 0,
        "la espera necesita una dirección de memoria"
    );
    target as *const T as usize
}

fn register_at(addr: usize) -> Arc<Signal> {
    enqueue(addr, Arc::default())
}

fn enqueue(addr: usize, signal: Arc<Signal>) -> Arc<Signal> {
    parking()
        .lock()
        .unwrap()
        .entry(addr)
        .or_default()
        .push_back(signal.clone());
    signal
}

/// Una espera que se retira del registro al descartarla, incluso al cancelar su futuro.
/// El préstamo mantiene vivo el destino.
pub struct Registration<'a> {
    addr: usize,
    signal: Arc<Signal>,
    waited: bool,
    _target: PhantomData<&'a ()>,
}

/// Registra una espera. Para una condición, volver a comprobarla después de este registro
/// y esperar solo si sigue siendo necesario. El destino debe tener tamaño positivo.
pub fn register<T>(target: &T) -> Registration<'_> {
    let addr = addr(target);
    Registration {
        addr,
        signal: register_at(addr),
        waited: false,
        _target: PhantomData,
    }
}

// Todas las direcciones de una condición comparten una sola señal. La
// retirada de cada dirección sigue a cargo de su Registration.
pub(crate) struct Watching<'a>(Vec<Registration<'a>>);

impl<'a> Watching<'a> {
    pub(crate) fn new(words: impl Iterator<Item = &'a LockWord>) -> Self {
        let signal = Arc::new(Signal { change: true, ..Signal::default() });
        Self(words.map(|word| {
            let addr = addr(word);
            Registration {
                addr,
                signal: enqueue(addr, signal.clone()),
                waited: false,
                _target: PhantomData,
            }
        }).collect())
    }

    pub(crate) async fn wait(mut self) {
        self.0.pop().unwrap().wait_async().await;
    }
}

impl Registration<'_> {
    /// Espera en el hilo. Un aviso anterior al comienzo de esta espera también cuenta.
    pub fn wait(mut self) {
        let notified = self.signal.notified.lock().unwrap();
        drop(
            self.signal
                .ready
                .wait_while(notified, |ready| !*ready)
                .unwrap(),
        );
        self.waited = true;
    }

    /// Suspende la tarea hasta el aviso.
    #[cfg(feature = "tokio")]
    pub async fn wait_async(mut self) {
        self.signal.async_ready.notified().await;
        self.waited = true;
    }

    #[cfg(not(feature = "tokio"))]
    pub async fn wait_async(mut self) {
        use std::task::Poll;

        std::future::poll_fn(|cx| {
            // Publicar el despertador antes de consultar la señal. El aviso
            // hace lo inverso. No invocar el código del ejecutor bajo el mutex.
            let waker = cx.waker().clone();
            let previous = self.signal.waker.lock().unwrap().replace(waker);
            drop(previous);
            if *self.signal.notified.lock().unwrap() {
                Poll::Ready(())
            } else {
                Poll::Pending
            }
        })
        .await;
        self.waited = true;
    }
}

impl Drop for Registration<'_> {
    fn drop(&mut self) {
        let mut pending = false;
        {
            let mut table = parking().lock().unwrap();
            if let Some(signals) = table.get_mut(&self.addr) {
                let before = signals.len();
                signals.retain(|signal| !Arc::ptr_eq(signal, &self.signal));
                pending = signals.len() != before;
                if signals.is_empty() {
                    table.remove(&self.addr);
                }
            }
        }
        // Un aviso para uno solo ya retiró este registro, pero nadie llegó a dormir con él (la segunda
        // lectura vio el cambio, o se canceló la tarea). Pasarlo a otro: si no, se pierde.
        if !pending && !self.waited && self.signal.single.load(Ordering::Relaxed) {
            wake_one_at(self.addr);
        }
    }
}

/// Retirar bajo el mutex evita que dos avisos elijan al mismo durmiente.
pub(crate) fn wake_one<T>(target: &T) {
    wake_one_at(addr(target));
}

fn wake_one_at(addr: usize) {
    let signal = {
        let mut table = parking().lock().unwrap();
        let Some(signals) = table.get_mut(&addr) else {
            return;
        };
        let signal = signals.pop_front().unwrap();
        signal.single.store(true, Ordering::Relaxed);
        if signals.is_empty() {
            table.remove(&addr);
        }
        signal
    };
    signal.notify();
}

#[cfg(test)]
pub(crate) fn waiting<T>(target: &T) -> usize {
    parking()
        .lock()
        .unwrap()
        .get(&addr(target))
        .map_or(0, VecDeque::len)
}

// La salida de un lector, de la fila o de un intento incompleto
// deja en su sitio las condiciones que siguen esperando una escritura.
pub(crate) fn wake_available(word: &LockWord) {
    let signals = {
        let mut table = parking().lock().unwrap();
        let addr = addr(word);
        let Some(queue) = table.get_mut(&addr) else { return };
        let mut ready = VecDeque::new();
        queue.retain(|signal| {
            if !signal.change {
                ready.push_back(signal.clone());
            }
            signal.change
        });
        if queue.is_empty() {
            table.remove(&addr);
        }
        ready
    };
    notify_all(signals);
}

/// Avisa a las esperas ya registradas para este destino de tamaño positivo.
pub fn wake_all<T>(target: &T) {
    let addr = addr(target);
    let signals = parking().lock().unwrap().remove(&addr).unwrap_or_default();
    notify_all(signals);
}

// Retira primero todas las colas de una familia. Un despertador que falla
// no impide avisar a los demás ni se ejecuta con el registro tomado.
pub(crate) fn wake_many<'a, T: 'a>(targets: impl Iterator<Item = &'a T>) {
    let mut signals = VecDeque::new();
    {
        let mut table = parking().lock().unwrap();
        for target in targets {
            if let Some(mut queue) = table.remove(&addr(target)) {
                signals.append(&mut queue);
            }
        }
    }
    notify_all(signals);
}

fn notify_all(signals: VecDeque<Arc<Signal>>) {
    use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};

    // Un despertador puede ejecutar código del llamador. Despierta fuera del registro y
    // propaga el primer pánico después de haber avisado a todas las esperas.
    let mut first_panic = None;
    for signal in signals {
        if let Err(panic) = catch_unwind(AssertUnwindSafe(|| signal.notify())) {
            if first_panic.is_none() {
                first_panic = Some(panic);
            } else {
                // El destructor de otro payload no debe interrumpir los avisos restantes.
                std::mem::forget(panic);
            }
        }
    }
    if let Some(panic) = first_panic {
        resume_unwind(panic);
    }
}

// No retiene un préstamo de la variable: se puede escribir en ella.
#[doc(hidden)]
pub fn __zr_local<T>(value: &T) -> Local {
    Local {
        _slot: Retire(value as *const T as usize, size_of::<T>()),
        elements: Mutex::default(),
    }
}

// Los elementos de un Vec quedan fuera del tramo de la variable local.
// Conservar solo la identidad de las palabras que llegaron a usarse.
// Si otra reserva reutilizó la dirección, su palabra ya es otra.
#[doc(hidden)]
pub struct Local {
    _slot: Retire,
    elements: Mutex<BTreeMap<usize, std::sync::Weak<LockWord>>>,
}

impl Local {
    pub(crate) fn track(&self, bare: &Bare) {
        let word = Arc::downgrade(bare.word.as_ref().unwrap());
        self.elements.lock().unwrap().insert(bare.address, word);
    }

    fn retire(&self, start: usize, len: usize) {
        let Some(table) = BARE.get() else { return };
        let mut elements = self.elements.lock().unwrap();
        if elements.is_empty() { return; }
        let mut table = table.lock().unwrap();
        elements.retain(|&addr, word| {
            if addr.wrapping_sub(start) >= len {
                return word.strong_count() != 0;
            }
            if table.get(&addr).is_some_and(|w| Arc::as_ptr(w) == word.as_ptr()) {
                table.remove(&addr);
            }
            false
        });
    }

    pub fn __zr_resize<T, R>(&self, xs: &mut Vec<T>, at: usize, change: impl FnOnce(&mut Vec<T>) -> R) -> R {
        let base = xs.as_ptr() as usize;
        let len = xs.len();
        let result = change(xs);
        let keep = if xs.as_ptr() as usize != base { 0 }
            else if xs.len() == len { len }
            else { at.min(len).min(xs.len()) };
        if keep < len {
            self.retire(base + keep * size_of::<T>(), (len - keep) * size_of::<T>());
        }
        result
    }

    pub fn __zr_drop<T>(&self, xs: Vec<T>) {
        self.retire(xs.as_ptr() as usize, std::mem::size_of_val(&xs[..]));
    }
}

impl Drop for Local {
    fn drop(&mut self) {
        self.retire(0, usize::MAX);
    }
}

// Después de destruir el valor, también si falla su destructor.
pub(crate) struct Retire(pub(crate) usize, pub(crate) usize);

impl Drop for Retire {
    fn drop(&mut self) {
        freed(self.0, self.1);
    }
}

/// Retira registros obsoletos antes de liberar la memoria o dar por destruido un valor de arena.
/// Una espera viva presta el destino, así que aquí solo pueden quedar registros abandonados.
pub(crate) fn freed(start: usize, len: usize) {
    if len == 0 {
        return;
    }
    if let Some(table) = BARE.get() {
        remove_range(&mut table.lock().unwrap(), start, len);
    }
    if let Some(table) = PARKING.get() {
        remove_range(&mut table.lock().unwrap(), start, len);
    }
}

fn remove_range<T>(table: &mut BTreeMap<usize, T>, start: usize, len: usize) {
    while let Some((&addr, _)) = table.range(start..).next() {
        if addr - start >= len {
            break;
        }
        table.remove(&addr);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::owner::{Arena, Owned};
    use std::panic::catch_unwind;

    fn same_word(a: &Bare, b: &Bare) -> bool {
        std::ptr::eq(a.word(), b.word())
    }

    #[test]
    fn ultima_llave_local_y_reutilizacion_del_tramo() {
        let local = [0u8; 4];
        let address = addr(&local[1]);
        {
            let _scope = __zr_local(&local);
            bare(address).word().poison();
            assert!(bare(address).word().poisoned());
        }
        let first = bare(address);
        assert!(!first.word().poisoned());
        assert!(same_word(&first, &bare(address)));
        freed(addr(&local), local.len());
        let next = bare(address);
        assert!(!same_word(&first, &next));
        drop(first);
        assert!(same_word(&next, &bare(address)));
        drop(next);
        assert!(!BARE.get().unwrap().lock().unwrap().contains_key(&address));
    }

    #[test]
    fn la_marca_no_sobrevive_al_elemento_de_un_vec() {
        let mut xs = vec![1, 2];
        let scope = __zr_local(&xs);
        let head = bare(addr(&xs[0]));
        let tail = bare(addr(&xs[1]));
        scope.track(&head);
        scope.track(&tail);
        head.word().poison();
        tail.word().poison();
        assert_eq!(scope.__zr_resize(&mut xs, usize::MAX, Vec::pop), Some(2));
        xs.push(3);
        assert!(bare(addr(&xs[0])).word().poisoned());
        assert!(!bare(addr(&xs[1])).word().poisoned());
        let next = bare(tail.address);
        scope.track(&next);
        freed(tail.address, size_of::<i32>());
        let reused = bare(tail.address);
        drop(scope);
        assert!(!bare(head.address).word().poisoned());
        assert!(same_word(&reused, &bare(tail.address)));
    }

    #[test]
    fn retirar_antes_de_release_y_al_mudar_o_acortar_el_trozo() {
        use crate::owner::{borrow, Memory, Ptr};

        struct Reuse {
            slot: Ptr<u8>,
            previous: std::cell::RefCell<Option<Bare>>,
        }

        impl Memory for Reuse {
            fn reserve(&self, bytes: usize, align: usize) -> Option<Ptr<u8>> {
                assert_eq!((bytes, align), (4, 1));
                Some(self.slot.clone_ptr())
            }

            fn release(&self, p: Ptr<u8>, _: usize, _: usize) {
                assert_eq!(p.addr(), self.slot.addr());
                let previous = self.previous.borrow_mut().take().unwrap();
                assert!(!same_word(&previous, &bare(p.addr() + 1)));
            }
        }

        let m = Reuse {
            slot: crate::MEM.reserve(4, 1).unwrap(),
            previous: std::cell::RefCell::new(None),
        };
        for _ in 0..2 {
            let owner = borrow(&m).create([0u8; 4]);
            let inside = bare(owner.addr() + 1);
            assert!(!inside.word().poisoned());
            inside.word().poison();
            m.previous.replace(Some(inside));
            owner.dispose();
        }
        crate::MEM.release(m.slot, 4, 1);

        let arena = Arena::new();
        let mut xs = borrow(&arena).alloc::<u32>(1);
        xs.push(1);
        let old = bare(addr(&xs[0]));
        old.word().poison();
        xs.push(2);
        assert!(!bare(old.address).word().poisoned());
        assert!(!same_word(&old, &bare(old.address)));
        let last = bare(addr(&xs[1]));
        last.word().poison();
        assert_eq!(xs.pop(), Some(2));
        xs.push(3);
        assert!(!bare(addr(&xs[1])).word().poisoned());
        assert!(!same_word(&last, &bare(addr(&xs[1]))));
        let head = bare(addr(&xs[0]));
        xs.clear();
        assert!(!same_word(&head, &bare(head.address)));
    }

    fn has(addr: usize) -> bool {
        parking().lock().unwrap().contains_key(&addr)
    }

    fn has_registration(addr: usize, registration: &Arc<Signal>) -> bool {
        parking()
            .lock()
            .unwrap()
            .get(&addr)
            .is_some_and(|signals| {
                signals.iter().any(|signal| Arc::ptr_eq(signal, registration))
            })
    }

    #[test]
    fn retira_la_espera_al_descartarla() {
        let target = 0u8;
        let registration = register(&target);
        assert!(has(addr(&target)));
        drop(registration);
        assert!(!has(addr(&target)));
    }

    #[test]
    fn una_espera_notificada_no_retira_la_siguiente() {
        let target = 0u8;
        let previous = register(&target);
        wake_all(&target);
        let next = register(&target);
        drop(previous);
        assert!(has_registration(addr(&target), &next.signal));
        assert!(!*next.signal.notified.lock().unwrap());
    }

    struct PanicsOnDrop([u8; 4]);

    impl Drop for PanicsOnDrop {
        fn drop(&mut self) {
            assert!(has(addr(&self.0[1])));
            panic!("panic al destruir el valor");
        }
    }

    #[test]
    fn retirar_registros_de_un_dueño_aun_con_panico() {
        let owner = Owned::new(PanicsOnDrop([0; 4]));
        let start = owner.addr();
        // Reserva distinta para probar que la limpieza no alcanza fuera del tramo.
        let other = Owned::new(42u8);
        let _other_wait = register(other.get());
        let registration = register_at(start + 1);
        let panic = catch_unwind(move || owner.dispose()).unwrap_err();
        assert_eq!(
            panic.downcast_ref::<&str>(),
            Some(&"panic al destruir el valor")
        );
        assert!(!has_registration(start + 1, &registration));
        assert!(has(other.addr()));
    }

    #[test]
    fn retirar_registros_de_la_caja_aun_con_panico() {
        use crate::refs::{Mode, Ref};
        use std::panic::AssertUnwindSafe;

        let r = Ref::__zr_new(PanicsOnDrop([0; 4]));
        let interior = {
            let p = r.__zr_lock(Mode::Read).unwrap();
            let v = p.__zr_get();
            addr(&v.0[1])
        };
        let registration = register_at(interior);
        let panic = catch_unwind(AssertUnwindSafe(move || drop(r))).unwrap_err();
        assert_eq!(panic.downcast_ref::<&str>(), Some(&"panic al destruir el valor"));
        assert!(!has_registration(interior, &registration));
    }

    #[test]
    fn retirar_registros_del_valor_y_de_la_arena() {
        use std::panic::AssertUnwindSafe;

        let arena = Arena::new();
        let value = arena.create(PanicsOnDrop([0; 4]));
        let interior = value.addr() + 1;
        let registration = register_at(interior);
        let panic = catch_unwind(AssertUnwindSafe(move || value.dispose())).unwrap_err();
        assert_eq!(
            panic.downcast_ref::<&str>(),
            Some(&"panic al destruir el valor")
        );
        assert!(!has_registration(interior, &registration));

        let value = arena.create(5u32);
        let start = value.addr();
        let registration = register_at(start);
        std::mem::forget(value);
        drop(arena);
        assert!(!has_registration(start, &registration));
    }
}
