#![forbid(unsafe_code)]
// Generado por zer desde mem_uninit.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone)]
struct Recurso {
    id: i32,
}

impl Recurso {
    fn __zr_dispose(&self) {
        println!("suelta {}", self.id);
    }
}

impl ::std::ops::Drop for Recurso {
    fn drop(&mut self) { self.__zr_dispose(); }
}

fn iniciar(p: ::zrrt::pointer::Ptr<Recurso>) {
    {
        { let __zr_tmp_0 = Recurso { id: 7 }; (p).__zr_write(__zr_tmp_0); }
    };
}

fn main() {
    {
        let _sinUsar: ::zrrt::raw::Uninit<Recurso> = (::zrrt::System).__zr_uninit::<Recurso>();
        let mut lugar: ::zrrt::raw::Uninit<Recurso> = (::zrrt::System).__zr_uninit::<Recurso>();
        let p: ::zrrt::pointer::Ptr<Recurso> = (lugar).__zr_ptr();
        iniciar((p).clone_ptr());
        { let __zr_tmp_1 = Recurso { id: 8 }; (p).__zr_write(__zr_tmp_1); }
        let valor: Recurso = (lugar).__zr_assume_init();
        println!("{}", valor.id);
        let mut numero: ::zrrt::raw::Uninit<u32> = (::zrrt::System).__zr_uninit::<u32>();
        let q: ::zrrt::pointer::Ptr<u32> = (numero).__zr_ptr();
        (q).__zr_write_volatile(17u32);
        println!("{}", (numero).__zr_assume_init());
    };
}

mod zr_memory {
    pub(crate) use ::zrrt::owner::Memory;
    pub(crate) use ::zrrt::System as SystemMem;
    pub(crate) use ::zrrt::owner::Arena as ArenaMem;
}
