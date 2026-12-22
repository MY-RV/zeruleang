#![forbid(unsafe_code)]
// Generado por zer desde ref_clone.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

mod zr_rt {
    pub(super) fn run(main: fn()) {
        ::std::panic::set_hook(::std::boxed::Box::new(|_| {}));
        if let Err(error) = ::std::panic::catch_unwind(main) {
            eprintln!("limitación: {}", message(error.as_ref()));
            ::std::process::exit(1);
        }
    }
    pub(super) fn message(payload: &(dyn ::std::any::Any + Send)) -> ::std::string::String {
        let message = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap_or("fallo de la máquina");
        if message.contains("overflow") { "overflow entero".to_string() }
        else if message.contains("divide by zero") || message.contains("divisor of zero") { "división entera por cero".to_string() }
        else if message.contains("index out of bounds") { "índice fuera de rango".to_string() }
        else if message.contains("Option::unwrap()") { "valor vacío: revisa si es nil".to_string() }
        else { message.to_string() }
    }
}

struct Recurso {
    id: ::zrrt::atomic::Atomic<i32>,
}

#[derive(Clone)]
struct Portillas {
    lectura: ::zrrt::refs::RefLock<Recurso>,
    escritura: ::zrrt::refs::WriteLock<Recurso>,
}

impl Recurso {
    fn __zr_dispose(&self) {
        println!("suelta {}", (self.id).get(::std::sync::atomic::Ordering::SeqCst));
    }
}

impl ::std::ops::Drop for Recurso {
    fn drop(&mut self) { self.__zr_dispose(); }
}

fn duplicar<T: 'static>(r: &::zrrt::refs::Ref<T>) -> ::zrrt::refs::Ref<T> {
    return <::zrrt::refs::Ref<T> as ::std::clone::Clone>::clone(&(r));
}

fn duplicarLectura<T: 'static>(p: &::zrrt::refs::RefLock<T>) -> ::zrrt::refs::RefLock<T> {
    return <::zrrt::refs::RefLock<T> as ::std::clone::Clone>::clone(&(p));
}

fn mismaCaja<T: 'static>(r: &::zrrt::refs::Ref<T>, v: &::zrrt::refs::VRef<T>) -> bool {
    return ((r).__zr_read()).__zr_same_box((v).__zr_read());
}

fn portillas() -> Portillas {
    let r: ::zrrt::refs::Ref<Recurso> = ::zrrt::refs::Ref::__zr_new(Recurso { id: ::zrrt::atomic::Atomic::<i32>::new(3) });
    let lectura: ::zrrt::refs::RefLock<Recurso> = <::zrrt::refs::RefLock<Recurso> as ::std::clone::Clone>::clone(&((*(r).__zr_read())));
    return Portillas { lectura: lectura, escritura: <::zrrt::refs::WriteLock<Recurso> as ::std::clone::Clone>::clone(&((*(r).__zr_write()))) };
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    {
        '__zr_blk_0: {
            let r: ::zrrt::refs::Ref<Recurso> = ::zrrt::refs::Ref::__zr_new(Recurso { id: ::zrrt::atomic::Atomic::<i32>::new(1) });
            let copia: ::zrrt::refs::Ref<Recurso> = __zr_concrete_8(&r);
            let v: ::zrrt::refs::VRef<Recurso> = r.__zr_view();
            let vista: ::zrrt::refs::VRef<Recurso> = <::zrrt::refs::VRef<Recurso> as ::std::clone::Clone>::clone(&(v));
            println!("{} {} {} {} {}", ((r).__zr_read()).__zr_same_box((copia).__zr_read()), ::std::ptr::eq(::std::ptr::from_ref(&(r)).cast::<()>(), ::std::ptr::from_ref(&(copia)).cast::<()>()), ((v).__zr_read()).__zr_same_box((vista).__zr_read()), ::std::ptr::eq(::std::ptr::from_ref(&(v)).cast::<()>(), ::std::ptr::from_ref(&(vista)).cast::<()>()), __zr_concrete_9(&copia, &vista));
            let opcional: Option<::zrrt::refs::RefLock<Recurso>> = Some(<::zrrt::refs::RefLock<Recurso> as ::std::clone::Clone>::clone(&((*(r).__zr_read()))));
            if (opcional).is_some() {
                println!("{}", (&((opcional).as_ref().unwrap())).__zr_same_box(&((*(vista).__zr_read()))));
            }
        }
    };
    {
        '__zr_blk_1: {
            let i: ::zrrt::refs::IRef<Recurso> = ::zrrt::refs::IRef::__zr_new(Recurso { id: ::zrrt::atomic::Atomic::<i32>::new(2) });
            let copia: ::zrrt::refs::IRef<Recurso> = <::zrrt::refs::IRef<Recurso> as ::std::clone::Clone>::clone(&(i));
            let lector: ::zrrt::refs::RefLock<Recurso> = __zr_concrete_13(&(*(i).__zr_read()));
            println!("{} {} {} {}", ((i).__zr_read()).__zr_same_box((copia).__zr_read()), ::std::ptr::eq(::std::ptr::from_ref(&(i)).cast::<()>(), ::std::ptr::from_ref(&(copia)).cast::<()>()), (&((*(i).__zr_read()))).__zr_same_box(&(lector)), ::std::ptr::eq(::std::ptr::from_ref(&((*(i).__zr_read()))).cast::<()>(), ::std::ptr::from_ref(&(lector)).cast::<()>()));
            println!("{}", ((*(copia).__zr_get()).id).get(::std::sync::atomic::Ordering::SeqCst));
        }
    };
    {
        '__zr_blk_2: {
            let guardadas: Portillas = portillas();
            let otraLectura: ::zrrt::refs::RefLock<Recurso> = <::zrrt::refs::RefLock<Recurso> as ::std::clone::Clone>::clone(&(guardadas.lectura));
            let otraEscritura: ::zrrt::refs::WriteLock<Recurso> = <::zrrt::refs::WriteLock<Recurso> as ::std::clone::Clone>::clone(&(guardadas.escritura));
            println!("{} {}", (&(guardadas.lectura)).__zr_same_box(&(otraLectura)), ::std::ptr::eq(::std::ptr::from_ref(&(guardadas.lectura)).cast::<()>(), ::std::ptr::from_ref(&(otraLectura)).cast::<()>()));
            println!("{} {}", ((guardadas.escritura).__zr_read()).__zr_same_box((otraEscritura).__zr_read()), ::std::ptr::eq(::std::ptr::from_ref(&(guardadas.escritura)).cast::<()>(), ::std::ptr::from_ref(&(otraEscritura)).cast::<()>()));
            println!("{}", (&(otraLectura)).__zr_same_box((otraEscritura).__zr_read()));
        }
    };
    println!("fin");
}

pub(crate) fn __zr_concrete_8(r: &::zrrt::refs::Ref<Recurso>) -> ::zrrt::refs::Ref<Recurso> {
    return <::zrrt::refs::Ref<Recurso> as ::std::clone::Clone>::clone(&(r));
}

pub(crate) fn __zr_concrete_9(r: &::zrrt::refs::Ref<Recurso>, v: &::zrrt::refs::VRef<Recurso>) -> bool {
    return ((r).__zr_read()).__zr_same_box((v).__zr_read());
}

pub(crate) fn __zr_concrete_13(p: &::zrrt::refs::RefLock<Recurso>) -> ::zrrt::refs::RefLock<Recurso> {
    return <::zrrt::refs::RefLock<Recurso> as ::std::clone::Clone>::clone(&(p));
}
