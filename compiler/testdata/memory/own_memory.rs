#![forbid(unsafe_code)]
// Generado por zer desde own_memory.zr. No editar.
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

struct Cuenta {
    vivos: ::zrrt::atomic::Atomic<usize>,
}

impl Cuenta {
    fn reserve(&self, bytes: usize, align: usize) -> Option<::zrrt::pointer::Ptr<u8>> {
        let p: Option<::zrrt::pointer::Ptr<u8>> = (::zrrt::System).reserve(bytes, align);
        if (p).is_some() {
            (self.vivos).add(bytes, ::std::sync::atomic::Ordering::SeqCst);
        }
        return p;
    }

    fn release(&self, p: ::zrrt::pointer::Ptr<u8>, bytes: usize, align: usize) {
        (self.vivos).set((self.vivos).get(::std::sync::atomic::Ordering::SeqCst) - bytes, ::std::sync::atomic::Ordering::SeqCst);
        {
            (::zrrt::System).release(p, bytes, align);
        };
    }
}

impl Memory for Cuenta {
    fn reserve(&self, bytes: usize, align: usize) -> Option<::zrrt::pointer::Ptr<u8>> { Cuenta::reserve(self, bytes, align) }
    fn release(&self, p: ::zrrt::pointer::Ptr<u8>, bytes: usize, align: usize) { Cuenta::release(self, p, bytes, align) }
}

fn general<M: ::std::clone::Clone + 'static + Memory>(m: &M) {
    let x: ::zrrt::owner::Borrowed<'_, i32> = ::zrrt::owner::borrow(m).create(1);
    ::std::mem::drop(x);
}

fn probar(m: &dyn Memory) {
    __zr_concrete_3(m);
    let uno: Option<::zrrt::owner::Borrowed<'_, i32>> = ::zrrt::owner::borrow(m).try_create(12);
    match uno { Some(__zr_optional_4) => ::std::mem::drop(__zr_optional_4), None => () };
    let dos: Option<::zrrt::buffer::Buffer<'_, u8>> = { let __zr_tmp_0 = 2usize; let __zr_tmp_1 = 1u8; let mut __zr_tmp_2 = ::zrrt::owner::borrow(m).try_alloc::<u8>(__zr_tmp_0); if let Some(__zr_tmp_3) = __zr_tmp_2.as_mut() { __zr_tmp_3.resize(__zr_tmp_0, __zr_tmp_1); } __zr_tmp_2 };
    match dos { Some(__zr_optional_5) => ::std::mem::drop(__zr_optional_5), None => () };
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let cuenta: Cuenta = Cuenta { vivos: ::zrrt::atomic::Atomic::<usize>::new(0usize) };
    let n: ::zrrt::owner::Borrowed<'_, u64> = ::zrrt::owner::borrow(&cuenta).create(3u64);
    let mut xs: ::zrrt::buffer::Buffer<'_, u32> = { let __zr_tmp_4 = 2usize; let __zr_tmp_5 = 10u32; let mut __zr_tmp_6 = ::zrrt::owner::borrow(&cuenta).alloc::<u32>(__zr_tmp_4); __zr_tmp_6.resize(__zr_tmp_4, __zr_tmp_5); __zr_tmp_6 };
    println!("{}", (cuenta.vivos).get(::std::sync::atomic::Ordering::SeqCst));
    { let __zr_tmp_7 = 12u32; let __zr_tmp_8 = &mut (xs); __zr_tmp_8.push(__zr_tmp_7);  };
    ::std::mem::drop(n);
    probar(&cuenta);
    __zr_concrete_7(&cuenta);
    println!("{}", (xs)[(2) as usize]);
    ::std::mem::drop(xs);
    println!("{}", (cuenta.vivos).get(::std::sync::atomic::Ordering::SeqCst));
}

pub(crate) fn __zr_concrete_3(m: &dyn Memory) {
    let x: ::zrrt::owner::Borrowed<'_, i32> = ::zrrt::owner::borrow(m).create(1);
    ::std::mem::drop(x);
}

pub(crate) fn __zr_concrete_7(m: &Cuenta) {
    let x: ::zrrt::owner::Borrowed<'_, i32> = ::zrrt::owner::borrow(m).create(1);
    ::std::mem::drop(x);
}

mod zr_memory {
    pub(crate) use ::zrrt::owner::Memory;
    pub(crate) use ::zrrt::System as SystemMem;
    pub(crate) use ::zrrt::owner::Arena as ArenaMem;
}
