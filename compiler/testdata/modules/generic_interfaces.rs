#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]
use crate::api::Extraer as Fuente;
use crate::api::Caja;
use crate::api::leer;

#[derive(Clone, Copy)]
struct Valor {
    n: i32,
}

#[derive(Clone)]
struct Nombre {
    n: String,
}

impl Valor {
    fn sacar(&self) -> i32 {
        return self.n;
    }
}

impl Nombre {
    fn sacar(&self) -> String {
        return self.n.clone();
    }
}

impl Fuente<i32> for Valor {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Fuente<i32>> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> &dyn Fuente<i32> { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Fuente<i32> { self }
    fn sacar<'zr>(&'zr self) -> ::std::result::Result<&'zr i32, i32> { ::std::result::Result::Err(Valor::sacar(self)) }
}

impl Fuente<String> for Nombre {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Fuente<String>> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> &dyn Fuente<String> { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Fuente<String> { self }
    fn sacar<'zr>(&'zr self) -> ::std::result::Result<&'zr String, String> { ::std::result::Result::Err(Nombre::sacar(self)) }
}

fn mostrar<__zr_tmp_3: Fuente<i32> + ?Sized>(f: &__zr_tmp_3) {
    println!("{}", (match Fuente::<i32>::sacar(f) { Ok(__zr_view_4) => (__zr_view_4).to_owned(), Err(__zr_owned_5) => __zr_owned_5 }));
}

fn main() {
    let caja: Caja<i32> = Caja::<i32> { dato: 12 };
    mostrar(&caja);
    println!("{}", (match crate::api::leer::<i32, Caja<i32>>(&(caja)) { Ok(__zr_view_6) => (__zr_view_6).to_owned(), Err(__zr_owned_7) => __zr_owned_7 }));
    mostrar(&(Valor { n: 14 }));
    let f: ::std::boxed::Box<dyn Fuente<String>> = ::std::boxed::Box::new(Caja::<String> { dato: String::from("otro") });
    println!("{}", (match &((Fuente::<String>::sacar(::std::convert::AsRef::<dyn Fuente<String>>::as_ref(&f))).map(|__zr_view_8| __zr_view_8.as_str())) { Ok(__zr_view_9) => *__zr_view_9, Err(__zr_owned_10) => &**__zr_owned_10 }));
    let nombre: ::std::boxed::Box<dyn Fuente<String>> = ::std::boxed::Box::new(Nombre { n: String::from("nombre") });
    println!("{}", (match &((Fuente::<String>::sacar(::std::convert::AsRef::<dyn Fuente<String>>::as_ref(&nombre))).map(|__zr_view_11| __zr_view_11.as_str())) { Ok(__zr_view_12) => *__zr_view_12, Err(__zr_owned_13) => &**__zr_owned_13 }));
}

mod api {

    pub(crate) trait Extraer<T: ::std::clone::Clone + 'static>: 'static {
        fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Extraer<T>>;
        fn __zr_tmp_1(&self) -> &dyn Extraer<T>;
        fn __zr_tmp_2(&mut self) -> &mut dyn Extraer<T>;
        fn sacar<'zr>(&'zr self) -> ::std::result::Result<&'zr T, T>;
    }
    impl<T: ::std::clone::Clone + 'static> ::std::clone::Clone for ::std::boxed::Box<dyn Extraer<T>> {
        fn clone(&self) -> Self { self.__zr_tmp_0() }
    }
    impl<T: ::std::clone::Clone + 'static> Extraer<T> for ::std::boxed::Box<dyn Extraer<T>> {
        fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Extraer<T>> { Extraer::<T>::__zr_tmp_0(&**self) }
        fn __zr_tmp_1(&self) -> &dyn Extraer<T> { &**self }
        fn __zr_tmp_2(&mut self) -> &mut dyn Extraer<T> { &mut **self }
        fn sacar<'zr>(&'zr self) -> ::std::result::Result<&'zr T, T> { Extraer::<T>::sacar(&**self) }
    }

    #[derive(Clone, Copy)]
    pub struct Caja<T: ::std::clone::Clone + 'static> {
        pub dato: T,
    }

    impl<T: ::std::clone::Clone + 'static> Caja<T> {
        fn sacar<'zr>(&'zr self) -> &'zr T {
            return &(self.dato);
        }
    }

    impl<T: ::std::clone::Clone + 'static> Extraer<T> for Caja<T> {
        fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Extraer<T>> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
        fn __zr_tmp_1(&self) -> &dyn Extraer<T> { self }
        fn __zr_tmp_2(&mut self) -> &mut dyn Extraer<T> { self }
        fn sacar<'zr>(&'zr self) -> ::std::result::Result<&'zr T, T> { ::std::result::Result::Ok(<Caja<T>>::sacar(self)) }
    }

    pub fn leer<'zr, T: ::std::clone::Clone + 'static, F: ::std::clone::Clone + 'static + Extraer<T>>(f: &'zr F) -> ::std::result::Result<&'zr T, T> {
        return Extraer::<T>::sacar(f);
    }
}
