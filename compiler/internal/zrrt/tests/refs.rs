//! Pruebas del permiso de bloque, con el mismo ejecutor manual para std y Tokio.

use std::future::Future;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{mpsc, Arc, Barrier};
use std::task::{Context, Poll, Wake, Waker};
use std::thread;
use std::time::Duration;
use zrrt::refs::{Mode::*, Ref};
use zrrt::task::__zr_task;

// Una barrera que nunca se completa debe fallar también en la VM.
fn bounded(test: impl FnOnce() + Send + 'static) {
    let (tx, rx) = mpsc::channel();
    let worker = thread::spawn(move || {
        test();
        let _ = tx.send(());
    });
    if let Err(mpsc::RecvTimeoutError::Timeout) = rx.recv_timeout(Duration::from_secs(5)) {
        panic!("la prueba no terminó en cinco segundos");
    }
    worker.join().unwrap();
}

#[derive(Default)]
struct Counter(AtomicUsize);

impl Wake for Counter {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Relaxed);
    }
}

#[test]
fn dos_lectores_dentro_y_el_escritor_espera_al_ultimo() {
    bounded(|| {
        let r = Ref::__zr_new(0);
        let inside = Barrier::new(3);
        let leave = [Barrier::new(2), Barrier::new(2)];
        thread::scope(|scope| {
            for gate in &leave {
                let r = r.clone();
                let inside = &inside;
                scope.spawn(move || {
                    for n in 0..100 {
                        let p = r.__zr_lock(Read).unwrap();
                        let v = p.__zr_get();
                        inside.wait();
                        gate.wait();
                        assert_eq!(*v, n);
                        drop(v);
                        drop(p);
                        gate.wait();
                        inside.wait(); // esperar la escritura antes de volver a leer
                    }
                });
            }
            for n in 0..100 {
                inside.wait();
                let count = Arc::<Counter>::default();
                let waker = Waker::from(count.clone());
                let mut cx = Context::from_waker(&waker);
                let mut writer = std::pin::pin!(r.__zr_lock_async(Write));
                assert!(writer.as_mut().poll(&mut cx).is_pending());
                leave[0].wait();
                leave[0].wait();
                assert!(writer.as_mut().poll(&mut cx).is_pending());
                leave[1].wait();
                leave[1].wait();
                assert_eq!(count.0.load(Relaxed), 1);
                let Poll::Ready(Ok(p)) = writer.as_mut().poll(&mut cx) else {
                    panic!("no entró el escritor");
                };
                *p.__zr_get_mut() = n + 1;
                drop(p);
                inside.wait();
            }
        });
    });
}

#[test]
fn escritor_unico_y_campos_hermanos_bajo_contencion() {
    bounded(|| {
        let r = Ref::__zr_new((0, 0));
        let start = Barrier::new(8);
        thread::scope(|scope| {
            for i in 0..8 {
                let r = r.clone();
                let start = &start;
                scope.spawn(move || {
                    start.wait();
                    for _ in 0..1000 {
                        if i < 4 {
                            let p = r.__zr_lock(Write).unwrap();
                            let mut v = p.__zr_get_mut();
                            let (a, b) = &mut *v;
                            *a += 1;
                            *b -= 1;
                        } else {
                            let p = r.__zr_lock(Read).unwrap();
                            let v = p.__zr_get();
                            assert_eq!(v.0 + v.1, 0);
                        }
                    }
                });
            }
        });
        assert_eq!(*r.__zr_lock(Read).unwrap().__zr_get(), (4000, -4000));
    });
}

#[test]
fn reentrada_por_alias_falla_y_no_suelta_al_padre() {
    bounded(|| {
        let r = Ref::__zr_new(0);
        let alias = r.clone();
        let mut cx = Context::from_waker(Waker::noop());
        for mode in [Read, Write] {
            let p = r.__zr_lock(mode).unwrap();
            for inner in [Read, Write] {
                assert!(alias.__zr_lock(inner).is_err());
                let mut attempt = std::pin::pin!(alias.__zr_lock_async(inner));
                assert!(matches!(attempt.as_mut().poll(&mut cx), Poll::Ready(Err(_))));
            }
            let mut other = std::pin::pin!(__zr_task(alias.__zr_lock_async(Write)));
            assert!(other.as_mut().poll(&mut cx).is_pending());
            drop(p);
            assert!(matches!(other.as_mut().poll(&mut cx), Poll::Ready(Ok(_))));
        }
    });
}

#[test]
fn prestamos_incompatibles_incluso_con_otro_candado_anidado() {
    bounded(|| {
        let r = Ref::__zr_new(0);
        let other = Ref::__zr_new(1);
        let p = r.__zr_lock(Read).unwrap();
        assert!(catch_unwind(AssertUnwindSafe(|| drop(p.__zr_get_mut()))).is_err());
        drop(p);
        let p = r.__zr_lock(Write).unwrap();
        let a = p.__zr_get();
        let b = p.__zr_get();
        drop(a);
        assert!(catch_unwind(AssertUnwindSafe(|| drop(p.__zr_get_mut()))).is_err());
        drop(b);
        let mut v = p.__zr_get_mut();
        *v += 1;
        drop(other.__zr_lock(Write).unwrap());
        assert!(catch_unwind(AssertUnwindSafe(|| drop(p.__zr_get()))).is_err());
        assert!(catch_unwind(AssertUnwindSafe(|| drop(p.__zr_get_mut()))).is_err());
        *v += 1;
        drop(v);
        assert_eq!(*p.__zr_get(), 2);
    });
}

#[test]
fn fibras_del_mismo_hilo_y_restauracion_tras_panico() {
    bounded(|| {
        let r = Ref::__zr_new(std::rc::Rc::new(42));
        let mut cx = Context::from_waker(Waker::noop());
        let mut reader = std::pin::pin!(__zr_task(async {
            let p = r.__zr_lock_async(Read).await.unwrap();
            assert_eq!(**p.__zr_get(), 42);
            assert!(r.__zr_lock(Read).is_err());
        }));
        let mut writer = Box::pin(__zr_task(async {
            let p = r.__zr_lock_async(Write).await.unwrap();
            assert!(r.__zr_lock(Read).is_err());
            std::future::pending::<()>().await;
            drop(p);
        }));
        assert!(writer.as_mut().poll(&mut cx).is_pending());
        assert!(reader.as_mut().poll(&mut cx).is_pending());
        drop(writer);
        assert!(reader.as_mut().poll(&mut cx).is_ready());

        let p = r.__zr_lock(Write).unwrap();
        let mut failing = std::pin::pin!(__zr_task(async {
            assert!(catch_unwind(AssertUnwindSafe(|| drop(p.__zr_get()))).is_err());
            panic!("fallo de la fibra");
        }));
        assert!(catch_unwind(AssertUnwindSafe(|| failing.as_mut().poll(&mut cx))).is_err());
        assert_eq!(**p.__zr_get(), 42);
    });
}

struct Broken;

impl Wake for Broken {
    fn wake(self: Arc<Self>) {
        panic!("despertador roto");
    }
}

// h14: un despertador que falla no deja la palabra ni la tarea ocupadas,
// no corta los otros avisos y no reemplaza un fallo que ya salía del cuerpo.
#[test]
fn suelta_protegida_y_despertador_que_falla() {
    bounded(|| {
        for fail_body in [false, true] {
            let r = Ref::__zr_new(0);
            let broken = Waker::from(Arc::new(Broken));
            let mut first = Box::pin(__zr_task(r.__zr_lock_async(Read)));
            let mut next = Box::pin(__zr_task(r.__zr_lock_async(Read)));
            let count = Arc::<Counter>::default();
            let waker = Waker::from(count.clone());
            let mut cx = Context::from_waker(&waker);
            let panic = catch_unwind(AssertUnwindSafe(|| {
                let p = r.__zr_lock(Write).unwrap();
                *p.__zr_get_mut() = 7;
                assert!(first.as_mut().poll(&mut Context::from_waker(&broken)).is_pending());
                assert!(next.as_mut().poll(&mut cx).is_pending());
                if fail_body {
                    panic!("fallo del cuerpo");
                }
            })).unwrap_err();
            let expected = if fail_body { "fallo del cuerpo" } else { "despertador roto" };
            assert_eq!(panic.downcast_ref::<&str>(), Some(&expected));
            assert_eq!(count.0.load(Relaxed), 1);
            drop(first);
            assert!(matches!(next.as_mut().poll(&mut cx), Poll::Ready(Ok(_))));
            assert_eq!(*r.__zr_lock(Write).unwrap().__zr_get(), 7);
        }
    });
}

// Un escritor que espera pasa antes que los lectores nuevos, y uno que se
// cancela no los deja dormidos.
#[test]
fn el_escritor_que_espera_va_antes_que_los_lectores_nuevos() {
    bounded(|| {
        let r = Ref::__zr_new(0);
        let count = Arc::<Counter>::default();
        let waker = Waker::from(count.clone());
        let mut cx = Context::from_waker(&waker);
        for cancel in [false, true] {
            let first = r.__zr_lock(Read).unwrap();
            let mut writer = Box::pin(__zr_task(async {
                *r.__zr_lock_async(Write).await.unwrap().__zr_get_mut() += 1;
            }));
            assert!(writer.as_mut().poll(&mut cx).is_pending());
            let mut late = Box::pin(__zr_task(async {
                *r.__zr_lock_async(Read).await.unwrap().__zr_get()
            }));
            assert!(late.as_mut().poll(&mut cx).is_pending());
            if cancel {
                let before = count.0.load(Relaxed);
                drop(writer);
                assert_eq!(count.0.load(Relaxed), before + 1);
                assert_eq!(late.as_mut().poll(&mut cx), Poll::Ready(1));
                drop(first);
            } else {
                drop(first);
                assert!(writer.as_mut().poll(&mut cx).is_ready());
                assert_eq!(late.as_mut().poll(&mut cx), Poll::Ready(1));
            }
        }
    });
}

// Con lectores que se relevan sin dejar hueco, el escritor entra igual. Con
// escritores que se relevan, el lector también.
#[test]
fn nadie_se_queda_sin_turno() {
    bounded(|| {
        for (crowd, alone) in [(Read, Write), (Write, Read)] {
            let r = Ref::__zr_new(0u64);
            let done = std::sync::atomic::AtomicBool::new(false);
            let start = Barrier::new(5);
            thread::scope(|scope| {
                for _ in 0..4 {
                    scope.spawn(|| {
                        start.wait();
                        while !done.load(Relaxed) {
                            let p = r.__zr_lock(crowd).unwrap();
                            for _ in 0..200 {
                                std::hint::spin_loop();
                            }
                            drop(p);
                        }
                    });
                }
                start.wait();
                for _ in 0..200 {
                    drop(r.__zr_lock(alone).unwrap());
                }
                done.store(true, Relaxed);
            });
        }
    });
}

#[test]
fn atomico_congelado_entre_tareas() {
    bounded(|| {
        let listo = zrrt::refs::IRef::__zr_new(zrrt::atomic::Atomic::new(false));
        let aviso = listo.clone();
        let t = thread::spawn(move || {
            aviso.__zr_get().set(true, Relaxed);
            aviso.__zr_get().wake_all();
        });
        listo.__zr_get().wait_while_eq(false, Relaxed);
        t.join().unwrap();
        assert!(listo.__zr_get().get(Relaxed));
    });
}

#[test]
fn ciclos_bloqueantes_de_dos_y_tres_con_una_sola_victima() {
    bounded(|| {
        for n in [2, 3] {
            let boxes: Vec<_> = (0..n).map(|_| Ref::__zr_new(0)).collect();
            let gate = Barrier::new(n);
            thread::scope(|scope| {
                let mut jobs = Vec::new();
                for i in 0..n {
                    let (a, b, gate) = (&boxes[i], &boxes[(i + 1) % n], &gate);
                    jobs.push(scope.spawn(move || {
                        // Con un candado en la mano también bloquea la ruta async:
                        // un solo sondeo basta para llegar al final.
                        let mut task = Box::pin(__zr_task(async {
                            let _reader = a.__zr_lock_async(Read).await.unwrap();
                            gate.wait();
                            if i % 2 == 0 { b.__zr_lock(Write).is_err() }
                            else { b.__zr_lock_async(Write).await.is_err() }
                        }));
                        let mut cx = Context::from_waker(Waker::noop());
                        match task.as_mut().poll(&mut cx) {
                            Poll::Ready(failed) => failed,
                            Poll::Pending => panic!("se aparcó con un candado tomado"),
                        }
                    }));
                }
                let errors = jobs.into_iter().map(|j| j.join().unwrap()).filter(|&e| e).count();
                assert_eq!(errors, 1);
            });
            for b in boxes {
                assert!(b.__zr_lock(Write).is_ok());
            }
        }
    });
}

// El escritor ya fue avisado, pero nadie lo sondea: su turno puede necesitar
// justo el hilo que ocupa el lector. Cederle el paso los colgaría a los dos.
#[test]
fn quien_tiene_un_candado_no_cede_el_turno() {
    bounded(|| {
        let x = Ref::__zr_new(0);
        let y = Ref::__zr_new(0);
        let reader = x.__zr_lock(Read).unwrap();
        let mut cx = Context::from_waker(Waker::noop());
        let mut writer = Box::pin(__zr_task(x.__zr_lock_async(Write)));
        assert!(writer.as_mut().poll(&mut cx).is_pending());
        let mut nested = || {
            let mut f = Box::pin(__zr_task(async {
                let _y = y.__zr_lock_async(Write).await.unwrap();
                x.__zr_lock_async(Read).await.is_ok()
            }));
            assert!(matches!(f.as_mut().poll(&mut cx), Poll::Ready(true)));
        };
        nested();
        drop(reader);
        nested();
        // Sin candados en la mano sí se respeta la fila.
        let mut late = Box::pin(__zr_task(x.__zr_lock_async(Read)));
        assert!(late.as_mut().poll(&mut cx).is_pending());
        assert!(matches!(writer.as_mut().poll(&mut cx), Poll::Ready(Ok(_))));
        assert!(matches!(late.as_mut().poll(&mut cx), Poll::Ready(Ok(_))));
    });
}

#[test]
fn una_espera_larga_con_varios_permisos_no_es_un_ciclo() {
    bounded(|| {
        let x = Ref::__zr_new(0);
        let y = Ref::__zr_new(0);
        let z = Ref::__zr_new(0);
        let owner = z.__zr_lock(Write).unwrap();
        thread::scope(|scope| {
            let job = scope.spawn(|| {
                let mut f = Box::pin(__zr_task(async {
                    let _x = x.__zr_lock(Read).unwrap();
                    let _y = y.__zr_lock(Write).unwrap();
                    z.__zr_lock_async(Write).await.is_ok()
                }));
                matches!(f.as_mut().poll(&mut Context::from_waker(Waker::noop())), Poll::Ready(true))
            });
            thread::sleep(Duration::from_millis(250));
            assert!(!job.is_finished());
            drop(owner);
            assert!(job.join().unwrap());
        });
    });
}
