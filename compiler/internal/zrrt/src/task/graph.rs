//! Solo una tarea dormida puede pertenecer a un ciclo. Los permisos se
//! anotan en la tarea, y solo al dormir se publica la tarea en el grafo.

use super::{HeldEntry, LockWord, Mode, Task};
use crate::lock;
use std::collections::{BTreeMap, HashMap};
use std::future::{poll_fn, Future};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, Once};
use std::task::{Context, Poll, Wake, Waker};
use std::thread;
use std::time::{Duration, Instant};

const CHECK_AFTER: Duration = Duration::from_millis(50);

struct Request {
    addr: usize,
    mode: Mode,
}

struct Waiting {
    task: Arc<Task>,
    request: Request,
    failed: AtomicBool,
    notified: AtomicBool,
}

struct Entry {
    wait: Arc<Waiting>,
    waker: Waker,
    since: Instant,
}

// La dirección identifica a la tarea mientras su Arc siga vivo. Una foto
// conserva además la espera concreta, incluso si la tarea vuelve a dormir.
type Registry = BTreeMap<usize, Entry>;
static WAITING: Mutex<Registry> = Mutex::new(BTreeMap::new());
static ACTIVE: Condvar = Condvar::new();

impl Waiting {
    fn id(&self) -> usize {
        Arc::as_ptr(&self.task) as usize
    }

    fn remove(&self) -> Option<Entry> {
        let mut map = WAITING.lock().unwrap();
        let entry = map.get(&self.id())?;
        if !std::ptr::eq(self, entry.wait.as_ref()) {
            return None;
        }
        map.remove(&self.id())
    }
}

// El aviso retira la arista antes de despertar a la tarea.
impl Wake for Waiting {
    fn wake(self: Arc<Self>) {
        self.notified.store(true, Ordering::Release);
        if let Some(entry) = self.remove() {
            entry.waker.wake();
        }
    }
}

struct Pending(Arc<Waiting>);

impl Drop for Pending {
    fn drop(&mut self) {
        self.0.remove();
    }
}

pub(super) async fn wait(
    task: Arc<Task>,
    word: &LockWord,
    mode: Mode,
) -> Result<(), &'static str> {
    // Registrar antes de releer, como en wait::prepare. Un aviso adelantado
    // queda en la señal, y uno posterior ya encuentra PARKED.
    let registration = lock::register(word);
    // Con un candado en la mano no se cede el turno a los escritores en cola:
    // el escritor podría necesitar justo el hilo que esta espera bloquea.
    // Por eso la cola tampoco puede cerrar un ciclo, solo los permisos.
    if !word.busy(mode, true) {
        return Ok(());
    }

    let pending = Pending(Arc::new(Waiting {
        task,
        request: Request {
            addr: word as *const LockWord as usize,
            mode,
        },
        failed: AtomicBool::new(false),
        notified: AtomicBool::new(false),
    }));
    let mut notified = std::pin::pin!(registration.wait_async());
    let proxy = Waker::from(pending.0.clone());
    // Publicar solo después de confirmar Pending. El aviso puede llegar
    // antes de la inserción, entre sondeos o en otro trabajador.
    poll_fn(|cx| {
        let wait = &pending.0;
        let mut context = Context::from_waker(&proxy);
        if notified.as_mut().poll(&mut context).is_ready() {
            return Poll::Ready(());
        }
        let waker = cx.waker().clone();
        let mut map = WAITING.lock().unwrap();
        if wait.notified.load(Ordering::Acquire) || wait.failed.load(Ordering::Acquire) {
            return Poll::Ready(());
        }
        if let Some(entry) = map.get_mut(&wait.id()) {
            if !Arc::ptr_eq(wait, &entry.wait) {
                drop(map);
                panic!("one task cannot wait on two locks at once");
            }
            let old = std::mem::replace(&mut entry.waker, waker);
            drop(map);
            drop(old);
        } else {
            let first = map.is_empty();
            map.insert(wait.id(), Entry {
                wait: wait.clone(),
                waker,
                since: Instant::now(),
            });
            drop(map);
            if first {
                static START: Once = Once::new();
                START.call_once(|| {
                    thread::spawn(detect);
                });
                ACTIVE.notify_one();
            }
        }
        Poll::Pending
    })
    .await;
    pending.0.remove();
    if pending.0.failed.load(Ordering::Acquire) {
        Err("deadlock between tasks")
    } else {
        Ok(())
    }
}

struct Node {
    wait: Arc<Waiting>,
    held: Vec<HeldEntry>,
}

fn snapshot() -> Vec<Node> {
    let waits: Vec<_> = WAITING
        .lock()
        .unwrap()
        .values()
        .filter(|entry| entry.since.elapsed() >= CHECK_AFTER)
        .map(|entry| entry.wait.clone())
        .collect();
    waits
        .into_iter()
        .map(|wait| {
            let held = wait.task.held.lock().unwrap().clone();
            Node { wait, held }
        })
        .collect()
}

fn depends(want: &Request, held: &[HeldEntry]) -> bool {
    held.iter().any(|h| {
        h.addr == want.addr && (want.mode == Mode::Write || h.mode == Mode::Write)
    })
}

// DFS iterativa. Volver a un nodo de la rama actual cierra el ciclo,
// sin incluir a los que solo esperaban detrás de él.
fn search(nodes: &[Node]) -> Option<Vec<usize>> {
    let mut holders: HashMap<usize, Vec<usize>> = HashMap::new();
    for (i, node) in nodes.iter().enumerate() {
        for held in &node.held {
            holders.entry(held.addr).or_default().push(i);
        }
    }
    let mut visited = vec![false; nodes.len()];
    let mut path = Vec::new();
    let mut stack = Vec::new();
    for start in 0..nodes.len() {
        if visited[start] {
            continue;
        }
        stack.push((start, false));
        while let Some((i, leave)) = stack.pop() {
            if leave {
                path.pop();
                continue;
            }
            if visited[i] {
                if let Some(pos) = path.iter().position(|&index| index == i) {
                    return Some(path[pos..].to_vec());
                }
                continue;
            }
            visited[i] = true;
            path.push(i);
            stack.push((i, true));
            let want = &nodes[i].wait.request;
            for &j in holders.get(&want.addr).into_iter().flatten() {
                if i != j && depends(want, &nodes[j].held) {
                    stack.push((j, false));
                }
            }
        }
    }
    None
}

// h10: la foto se arma en instantes diferentes. Fijar las esperas y todos
// los permisos del ciclo a la vez, en orden de tarea. La tarea anota cada
// permiso después de tomar la palabra y lo retira antes de soltarla.
fn validate(map: &Registry, nodes: &[Node], path: &[usize]) -> bool {
    let mut ids = path.to_vec();
    ids.sort_unstable_by_key(|&i| nodes[i].wait.id());
    let mut held = HashMap::with_capacity(ids.len());
    for &i in &ids {
        let wait = &nodes[i].wait;
        let Some(live) = map.get(&wait.id()) else { return false };
        if !Arc::ptr_eq(wait, &live.wait) || wait.notified.load(Ordering::Acquire) {
            return false;
        }
        held.insert(i, wait.task.held.lock().unwrap());
    }
    path.iter().enumerate().all(|(k, &i)| {
        let j = path[(k + 1) % path.len()];
        depends(&nodes[i].wait.request, &held[&j])
    })
}

// Un único detector perezoso serializa las decisiones en ambos runtimes.
// Duerme sin plazo cuando no hay esperas. Nunca invoca un Waker bajo el mutex.
fn detect() {
    loop {
        let map = WAITING.lock().unwrap();
        drop(ACTIVE.wait_while(map, |map| map.is_empty()).unwrap());
        thread::sleep(CHECK_AFTER);
        loop {
            let nodes = snapshot();
            let Some(path) = search(&nodes) else { break };
            let mut map = WAITING.lock().unwrap();
            if !validate(&map, &nodes, &path) {
                break;
            }
            let victim = map.remove(&nodes[path[0]].wait.id()).unwrap();
            victim.wait.failed.store(true, Ordering::Release);
            drop(map);
            // Un despertador ajeno no puede detener el detector para siempre.
            if let Err(payload) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                victim.waker.wake();
            })) {
                std::mem::forget(payload);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(addr: usize, want: usize) -> Node {
        let task = Arc::<Task>::default();
        assert!(task.try_take(addr, Mode::Write, || true).unwrap());
        let held = task.held.lock().unwrap().clone();
        let wait = Arc::new(Waiting {
            task,
            request: Request { addr: want, mode: Mode::Write },
            failed: AtomicBool::new(false),
            notified: AtomicBool::new(false),
        });
        Node { wait, held }
    }

    // h10 y h10b. El tercero llega al ciclo, pero no es una víctima válida.
    // Una foto sigue mostrando el ciclo después de terminar una espera o
    // soltar un permiso. Ninguna de las dos fotos viejas se puede aceptar.
    #[test]
    fn valida_el_ciclo_real_y_descarta_la_foto_vieja() {
        let nodes = [node(3, 1), node(1, 2), node(2, 1)];
        let mut map = Registry::new();
        for n in &nodes {
            map.insert(n.wait.id(), Entry {
                wait: n.wait.clone(),
                waker: Waker::noop().clone(),
                since: Instant::now(),
            });
        }
        let path = search(&nodes).unwrap();
        assert_eq!(path.len(), 2);
        assert!(!path.contains(&0));
        assert!(validate(&map, &nodes, &path));
        let id = nodes[1].wait.id();
        let entry = map.remove(&id).unwrap();
        assert!(!validate(&map, &nodes, &path));
        map.insert(id, entry);
        nodes[1].wait.notified.store(true, Ordering::Release);
        assert!(!validate(&map, &nodes, &path));
        nodes[1].wait.notified.store(false, Ordering::Release);
        nodes[2].wait.task.remove(2);
        assert!(search(&nodes).is_some());
        assert!(!validate(&map, &nodes, &path));
    }
}
