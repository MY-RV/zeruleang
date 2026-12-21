//! ./run-vm.sh test --release --test bench -- --ignored --nocapture --test-threads=1
//! Repetir con --features slow-locks antes de --test para comparar el mismo trabajo.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::hint::black_box;
use std::mem::size_of;
use std::sync::Barrier;
use std::thread;
use std::time::Instant;
use zrrt::refs::{Group, Ref};

const N: u64 = 1_000_000;
const ROUTE: &str = if cfg!(feature = "slow-locks") { "registro" } else { "rápido habilitado" };

fn measure(label: &str, run: impl Fn()) {
    run();
    let start = Instant::now();
    for _ in 0..N {
        run();
    }
    report(label, start);
}

fn report(label: &str, start: Instant) {
    println!("{ROUTE}, {label}: {:.1} ns/toma", start.elapsed().as_nanos() as f64 / N as f64);
}

fn increment(r: &Ref<u64>) {
    let p = r.__zr_write().__zr_lock().unwrap();
    let _body = p.__zr_body();
    *p.__zr_get_mut() += 1;
}

fn increment_group(r: &Ref<u64>) {
    let w = r.__zr_write();
    let group = Group::new(vec![w.__zr_target()]);
    let p = group.__zr_lock().unwrap();
    let _body = p.__zr_body();
    *w.__zr_get_mut(&p) += 1;
}

fn read(r: &Ref<u64>) -> u64 {
    let p = r.__zr_read().__zr_lock().unwrap();
    let n = *p.__zr_get();
    n
}

#[test]
#[ignore]
fn sin_contencion() {
    let r = Ref::__zr_new(0);
    measure("escritura", || increment(&r));
    measure("lectura", || { black_box(read(&r)); });
    measure("grupo de un destino, incluida su construcción", || increment_group(&r));
    assert_eq!(read(&r), 2 * (N + 1));
}

#[test]
#[ignore]
fn con_contencion() {
    let r = Ref::__zr_new(0);
    let start = Barrier::new(5);
    let t = thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                start.wait();
                for _ in 0..N / 4 {
                    increment(&r);
                }
            });
        }
        let t = Instant::now();
        start.wait();
        t
    });
    report("cuatro escritores", t);
    assert_eq!(read(&r), N);
}

// Solo en este binario. Contar lo pedido al asignador, incluida la cabecera
// del Arc, sin atribuir a la caja las reservas del arnés de otros hilos.
struct Counting;
thread_local! {
    static ALLOC: Cell<Option<(usize, usize)>> = const { Cell::new(None) };
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

// SAFETY: se delegan la reserva y la liberación al mismo System sin cambiar
// dirección ni disposición. El contador local no reserva memoria.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc(layout) };
        ALLOC.with(|count| {
            if let Some((n, bytes)) = count.get() {
                count.set(Some((n.saturating_add(1), bytes.saturating_add(layout.size()))));
            }
        });
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) };
    }
}

fn allocations<T>(label: &str, run: impl FnOnce() -> T) -> T {
    ALLOC.with(|count| count.set(Some((0, 0))));
    let value = black_box(run());
    let (n, bytes) = ALLOC.with(Cell::take).unwrap();
    println!("{ROUTE}, {label}: {n} reservas, {bytes} B solicitados");
    value
}

#[test]
#[ignore]
fn memoria() {
    let r = allocations("caja con u64", || Ref::__zr_new(0u64));
    let alias = allocations("clon", || r.clone());
    println!("{ROUTE}, por manija Ref<u64>: {} B en línea", size_of::<Ref<u64>>());
    increment(&alias);
    allocations("toma de escritura en caliente", || increment(&alias));
    allocations("grupo de un destino en caliente", || increment_group(&alias));
    assert_eq!(read(&r), 3);
}
