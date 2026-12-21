#![forbid(unsafe_code)]
// Generado por zer desde c11_contrato_memoria.zr. No editar.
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
use crate::zr_memory::Memory;

#[derive(Clone, Copy)]
struct Propia {
}

impl Propia {
    fn reserve(&self, bytes: usize, align: usize) -> Option<::zrrt::pointer::Ptr<u8>> {
        return (::zrrt::System).reserve(bytes, align);
    }

    fn release(&self, p: ::zrrt::pointer::Ptr<u8>, bytes: usize, align: usize) {
        {
            (::zrrt::System).release(p, bytes, align);
        };
    }
}

impl Memory for Propia {
    fn reserve(&self, bytes: usize, align: usize) -> Option<::zrrt::pointer::Ptr<u8>> { Propia::reserve(self, bytes, align) }
    fn release(&self, p: ::zrrt::pointer::Ptr<u8>, bytes: usize, align: usize) { Propia::release(self, p, bytes, align) }
}

fn probar(m: &dyn Memory) {
    let p: Option<::zrrt::pointer::Ptr<u8>> = Memory::reserve(m, 8usize, 8usize);
    println!("{}", (p).is_some());
    if (p).is_some() {
        {
            Memory::release(m, (p).unwrap(), 8usize, 8usize);
        };
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    probar(&(Propia {  }));
}

mod zr_memory {
    pub(crate) use ::zrrt::owner::Memory;
    pub(crate) use ::zrrt::System as SystemMem;
    pub(crate) use ::zrrt::owner::Arena as ArenaMem;
}
