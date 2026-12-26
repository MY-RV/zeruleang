#![forbid(unsafe_code)]
// Generado por zer desde atomic.zr. No editar.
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

struct Contador {
    valor: ::zrrt::atomic::Atomic<i32>,
}

#[derive(Clone)]
struct Estado {
    contador: Contador,
}

impl Contador {
    fn __zr_clone(&self) -> Contador {
        return Contador { valor: ::zrrt::atomic::Atomic::<i32>::new((self.valor).get(::std::sync::atomic::Ordering::SeqCst) + 1) };
    }
}

impl ::std::clone::Clone for Contador {
    fn clone(&self) -> Self { self.__zr_clone() }
}

fn copiar<T: ::std::clone::Clone + 'static>(x: &T) -> T {
    return (x).clone();
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let x: Estado = Estado { contador: Contador { valor: ::zrrt::atomic::Atomic::<i32>::new(3) } };
    let y: Estado = __zr_concrete_3(&x);
    let z: Contador = x.contador.__zr_clone();
    println!("{} {} {}", (x.contador.valor).get(::std::sync::atomic::Ordering::SeqCst), (y.contador.valor).get(::std::sync::atomic::Ordering::SeqCst), (z.valor).get(::std::sync::atomic::Ordering::SeqCst));
}

pub(crate) fn __zr_concrete_3(x: &Estado) -> Estado {
    return (*x).clone();
}
