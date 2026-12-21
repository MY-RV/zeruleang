#![forbid(unsafe_code)]
// Generado por zer desde pointer_moves.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone)]
struct Recurso {
    nombre: String,
}

impl Recurso {
    fn __zr_dispose(&self) {
        println!("suelta {}", self.nombre);
    }
}

impl ::std::ops::Drop for Recurso {
    fn drop(&mut self) { self.__zr_dispose(); }
}

fn mostrar(r: &Recurso) {
    println!("{}", r.nombre);
}

fn pasar<T: ::std::clone::Clone + 'static>(p: ::zrrt::pointer::Ptr<T>) -> ::zrrt::pointer::Ptr<T> {
    return p;
}

fn main() {
    let mut r: Recurso = Recurso { nombre: String::from("uno") };
    let p: ::zrrt::pointer::Ptr<Recurso> = pasar::<Recurso>(::zrrt::pointer::Ptr::__zr_addr(&raw mut r));
    let q: ::zrrt::pointer::Ptr<Recurso> = (p).clone_ptr();
    {
        mostrar(&(*(p).__zr_borrow()));
        let antes: String = (*(q).__zr_borrow()).nombre.clone();
        { let __zr_tmp_0 = Recurso { nombre: String::from("dos") }; (p).__zr_write(__zr_tmp_0); }
        println!("{}", antes);
        mostrar(&(*(q).__zr_borrow()));
    };
    let mut s: String = String::from("tres");
    let ptr: ::zrrt::pointer::Ptr<String> = ::zrrt::pointer::Ptr::__zr_addr(&raw mut s);
    {
        let copia: String = ((*(ptr).__zr_borrow())).clone();
        { let __zr_tmp_1 = String::from("cuatro"); (ptr).__zr_write(__zr_tmp_1); }
        println!("{} {}", copia, (*(ptr).__zr_borrow()));
    };
    let libre: ::zrrt::pointer::Ptr<String> = ::zrrt::pointer::Ptr::__zr_addr(&raw mut s);
    let nuevo: String = s;
    let _sinSeguir: ::zrrt::pointer::Ptr<String> = (libre).clone_ptr();
    println!("{}", nuevo);
}
