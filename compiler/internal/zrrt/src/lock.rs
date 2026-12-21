//! Registro de esperas por dirección, compartido entre hilos y tareas.

use std::collections::{BTreeMap, VecDeque};
use std::marker::PhantomData;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};

#[derive(Default)]
struct Signal {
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
        std::mem::size_of::<T>() != 0,
        "la espera necesita una dirección de memoria"
    );
    target as *const T as usize
}

fn register_at(addr: usize) -> Arc<Signal> {
    let signal = Arc::<Signal>::default();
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

/// Avisa a las esperas ya registradas para este destino de tamaño positivo.
pub fn wake_all<T>(target: &T) {
    use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};

    let addr = addr(target);
    let signals = parking().lock().unwrap().remove(&addr).unwrap_or_default();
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

/// Retira registros obsoletos antes de liberar la memoria o dar por destruido un valor de arena.
/// Una espera viva presta el destino, así que aquí solo pueden quedar registros abandonados.
pub(crate) fn freed(start: usize, len: usize) {
    if len == 0 {
        return;
    }
    if let Some(parking) = PARKING.get() {
        let mut table = parking.lock().unwrap();
        let addresses: Vec<_> = table
            .range(start..)
            .map(|(&addr, _)| addr)
            .take_while(|&addr| addr - start < len)
            .collect();
        for addr in addresses {
            table.remove(&addr);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::owner::{Arena, Owned};
    use std::panic::catch_unwind;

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
