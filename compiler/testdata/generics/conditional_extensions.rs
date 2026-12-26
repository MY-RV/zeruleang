#![forbid(unsafe_code)]
// Generado por zer desde conditional_extensions.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Copy)]
pub(crate) enum __zr_union_1 {
    Case0(Impar),
    Case1(Par),
}

#[derive(Clone, Copy)]
pub(crate) enum __zr_union_2 {
    Case0(i8),
    Case1(u8),
}

pub(crate) trait ZrTypeListInteger: Sized {
    fn __zr_list_min(&self, other: &Self) -> Self;
}
impl ZrTypeListInteger for i8 {
    fn __zr_list_min(&self, other: &Self) -> Self { <::std::primitive::i8 as ::std::cmp::Ord>::min(*self, *other) }
}
impl ZrTypeListInteger for i16 {
    fn __zr_list_min(&self, other: &Self) -> Self { <::std::primitive::i16 as ::std::cmp::Ord>::min(*self, *other) }
}
impl ZrTypeListInteger for i32 {
    fn __zr_list_min(&self, other: &Self) -> Self { <::std::primitive::i32 as ::std::cmp::Ord>::min(*self, *other) }
}
impl ZrTypeListInteger for i64 {
    fn __zr_list_min(&self, other: &Self) -> Self { <::std::primitive::i64 as ::std::cmp::Ord>::min(*self, *other) }
}
impl ZrTypeListInteger for isize {
    fn __zr_list_min(&self, other: &Self) -> Self { <::std::primitive::isize as ::std::cmp::Ord>::min(*self, *other) }
}
impl ZrTypeListInteger for u8 {
    fn __zr_list_min(&self, other: &Self) -> Self { <::std::primitive::u8 as ::std::cmp::Ord>::min(*self, *other) }
}
impl ZrTypeListInteger for u16 {
    fn __zr_list_min(&self, other: &Self) -> Self { <::std::primitive::u16 as ::std::cmp::Ord>::min(*self, *other) }
}
impl ZrTypeListInteger for u32 {
    fn __zr_list_min(&self, other: &Self) -> Self { <::std::primitive::u32 as ::std::cmp::Ord>::min(*self, *other) }
}
impl ZrTypeListInteger for u64 {
    fn __zr_list_min(&self, other: &Self) -> Self { <::std::primitive::u64 as ::std::cmp::Ord>::min(*self, *other) }
}
impl ZrTypeListInteger for usize {
    fn __zr_list_min(&self, other: &Self) -> Self { <::std::primitive::usize as ::std::cmp::Ord>::min(*self, *other) }
}

pub(crate) trait ZrTypeListParidad: Sized {
    fn __zr_list_codigo(&self) -> i32;
}
impl ZrTypeListParidad for Impar {
    fn __zr_list_codigo(&self) -> i32 { <Impar>::codigo(self) }
}
impl ZrTypeListParidad for Par {
    fn __zr_list_codigo(&self) -> i32 { <Par>::codigo(self) }
}

pub(crate) trait ZrTypeListCorto {}
impl ZrTypeListCorto for i8 {}
impl ZrTypeListCorto for u8 {}

#[derive(Clone, Copy)]
struct Caja<T: ::std::clone::Clone + 'static> {
    v: T,
}

#[derive(Clone, Copy)]
struct Par {
    n: i32,
}

#[derive(Clone, Copy)]
struct Impar {
    n: i32,
}

impl Par {
    fn codigo(&self) -> i32 {
        return self.n;
    }
}

impl Impar {
    fn codigo(&self) -> i32 {
        return self.n;
    }
}

impl<T: ::std::clone::Clone + 'static + crate::ZrTypeListInteger + ::std::cmp::Ord + ::std::cmp::PartialEq + ::std::fmt::Display> Caja<T> {
    fn doble(&self) -> (T, T) {
        return (f::<T>(&(self.v)), f::<T>(&(self.v)));
    }
}

impl<T: ::std::clone::Clone + 'static + ::std::cmp::PartialOrd> Caja<T> {
    fn mayor<'zr>(&'zr self, o: &'zr Caja<T>) -> &'zr T {
        return if { let __zr_tmp_0 = &self.v; let __zr_tmp_1 = &o.v; __zr_tmp_1 < __zr_tmp_0 } { &(self.v) } else { &(o.v) };
    }
}

impl Caja<bool> {
    fn estado(&self) -> bool {
        return self.v;
    }
}

fn f<T: ::std::clone::Clone + 'static + crate::ZrTypeListInteger + ::std::cmp::Ord + ::std::cmp::PartialEq + ::std::fmt::Display>(x: &T) -> T {
    return x.__zr_list_min(x);
}

fn codigo<T: ::std::clone::Clone + 'static + crate::ZrTypeListParidad>(x: &T) -> i32 {
    return x.__zr_list_codigo();
}

fn duplicar<T: ::std::clone::Clone + 'static + crate::ZrTypeListInteger + crate::ZrTypeListCorto + ::std::cmp::Ord + ::std::cmp::PartialEq + ::std::fmt::Display>(caja: &Caja<T>) -> (T, T) {
    return caja.doble();
}

fn main() {
    let caja: Caja<i32> = Caja::<i32> { v: 11 };
    let (a, b) = caja.doble();
    println!("{}/{}", a, b);
    let otra: Caja<i32> = Caja::<i32> { v: 7 };
    println!("{}", (*(caja.mayor(&otra))));
    println!("{}", f::<usize>(&(9usize)));
    let bandera: Caja<bool> = Caja::<bool> { v: true };
    println!("{}", bandera.estado());
    println!("{}", codigo::<Par>(&(Par { n: 4 })));
    println!("{}", codigo::<Impar>(&(Impar { n: 5 })));
    let corto: Caja<u8> = Caja::<u8> { v: 6u8 };
    let (c, d) = duplicar::<u8>(&corto);
    println!("{}/{}", c, d);
}
