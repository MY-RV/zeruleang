#![forbid(unsafe_code)]
// Generado por zer desde c11_elegir_memoria.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]
use crate::zr_memory::Memory;
use crate::zr_memory::ArenaMem;

fn cargar(m: &dyn Memory) {
    let mut a: ::zrrt::owner::Borrowed<'_, i32> = ::zrrt::owner::borrow(m).create(5);
    let xs: ::zrrt::buffer::Buffer<'_, i32> = ::zrrt::owner::borrow(m).alloc::<i32>(100usize);
    let p: ::zrrt::pointer::Ptr<i32> = (a).ptr();
    {
        println!("{} {}", (*(p).__zr_borrow()), ((xs).len()));
    };
}

fn main() {
    cargar(&(::zrrt::System));
    let arena: ArenaMem = ArenaMem::new();
    cargar(&arena);
}

mod zr_memory {
    pub(crate) use ::zrrt::owner::Memory;
    pub(crate) use ::zrrt::System as SystemMem;
    pub(crate) use ::zrrt::owner::Arena as ArenaMem;
}
