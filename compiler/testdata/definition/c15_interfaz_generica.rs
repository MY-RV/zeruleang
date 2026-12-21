#![forbid(unsafe_code)]
// Generado por zer desde c15_interfaz_generica.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

pub(crate) trait Fuente<T: ::std::clone::Clone + 'static>: 'static {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Fuente<T>>;
    fn __zr_tmp_1(&self) -> &dyn Fuente<T>;
    fn __zr_tmp_2(&mut self) -> &mut dyn Fuente<T>;
    fn siguiente<'zr>(&'zr mut self) -> ::std::result::Result<&'zr Option<T>, Option<T>>;
}
impl<T: ::std::clone::Clone + 'static> ::std::clone::Clone for ::std::boxed::Box<dyn Fuente<T>> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}
impl<T: ::std::clone::Clone + 'static> Fuente<T> for ::std::boxed::Box<dyn Fuente<T>> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Fuente<T>> { Fuente::<T>::__zr_tmp_0(&**self) }
    fn __zr_tmp_1(&self) -> &dyn Fuente<T> { &**self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Fuente<T> { &mut **self }
    fn siguiente<'zr>(&'zr mut self) -> ::std::result::Result<&'zr Option<T>, Option<T>> { Fuente::<T>::siguiente(&mut **self) }
}

#[derive(Clone, Copy)]
struct Caja<T: ::std::clone::Clone + 'static> {
    valor: T,
}

#[derive(Clone, Copy)]
struct Numeros {
    n: i32,
}

impl Numeros {
    fn siguiente(&mut self) -> Option<i32> {
        return Some(self.n);
    }
}

impl Fuente<i32> for Numeros {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Fuente<i32>> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> &dyn Fuente<i32> { self }
    fn __zr_tmp_2(&mut self) -> &mut dyn Fuente<i32> { self }
    fn siguiente<'zr>(&'zr mut self) -> ::std::result::Result<&'zr Option<i32>, Option<i32>> { ::std::result::Result::Err(Numeros::siguiente(self)) }
}

fn mayor<'zr, T: ::std::clone::Clone + 'static + ::std::cmp::PartialOrd>(a: &'zr T, b: &'zr T) -> &'zr T {
    return if { let __zr_tmp_3 = &a; let __zr_tmp_4 = &b; __zr_tmp_4 < __zr_tmp_3 } { a } else { b };
}

fn leer<__zr_tmp_5: Fuente<i32> + ?Sized>(f: &mut __zr_tmp_5) -> i32 {
    return (match (match Fuente::<i32>::siguiente(&mut *f) { Ok(__zr_view_7) => (__zr_view_7).to_owned(), Err(__zr_owned_8) => __zr_owned_8 }) { Some(__zr_tmp_6) => __zr_tmp_6, None => 0 });
}

fn main() {
    let mut f: Numeros = Numeros { n: 3 };
    let c: Caja<i32> = Caja::<i32> { valor: 2 };
    println!("{}", (*(mayor::<i32>(&(c.valor), &(leer(&mut f))))));
}
