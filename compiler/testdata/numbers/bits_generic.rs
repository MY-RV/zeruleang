#![forbid(unsafe_code)]
// Generado por zer desde bits_generic.zr. No editar.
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

pub(crate) trait ZrTypeListInteger: ::std::marker::Copy + ::std::convert::TryInto<i128> + ::std::ops::Not<Output = Self> + ::std::ops::BitAnd<Self, Output = Self> + ::std::ops::BitAndAssign<Self> + ::std::ops::BitOr<Self, Output = Self> + ::std::ops::BitOrAssign<Self> + ::std::ops::BitXor<Self, Output = Self> + ::std::ops::BitXorAssign<Self> + ::std::ops::Shl<i128, Output = Self> + ::std::ops::ShlAssign<i128> + ::std::ops::Shr<i128, Output = Self> + ::std::ops::ShrAssign<i128> {
    fn __zr_list_rotateLeft(&self, other: u32) -> Self;
    fn __zr_list_rotateRight(&self, other: u32) -> Self;
    fn __zr_list_countOnes(&self) -> u32;
}
impl ZrTypeListInteger for i8 {
    fn __zr_list_rotateLeft(&self, other: u32) -> Self { ::std::primitive::i8::rotate_left(*self, other) }
    fn __zr_list_rotateRight(&self, other: u32) -> Self { ::std::primitive::i8::rotate_right(*self, other) }
    fn __zr_list_countOnes(&self) -> u32 { ::std::primitive::i8::count_ones(*self) }
}
impl ZrTypeListInteger for i16 {
    fn __zr_list_rotateLeft(&self, other: u32) -> Self { ::std::primitive::i16::rotate_left(*self, other) }
    fn __zr_list_rotateRight(&self, other: u32) -> Self { ::std::primitive::i16::rotate_right(*self, other) }
    fn __zr_list_countOnes(&self) -> u32 { ::std::primitive::i16::count_ones(*self) }
}
impl ZrTypeListInteger for i32 {
    fn __zr_list_rotateLeft(&self, other: u32) -> Self { ::std::primitive::i32::rotate_left(*self, other) }
    fn __zr_list_rotateRight(&self, other: u32) -> Self { ::std::primitive::i32::rotate_right(*self, other) }
    fn __zr_list_countOnes(&self) -> u32 { ::std::primitive::i32::count_ones(*self) }
}
impl ZrTypeListInteger for i64 {
    fn __zr_list_rotateLeft(&self, other: u32) -> Self { ::std::primitive::i64::rotate_left(*self, other) }
    fn __zr_list_rotateRight(&self, other: u32) -> Self { ::std::primitive::i64::rotate_right(*self, other) }
    fn __zr_list_countOnes(&self) -> u32 { ::std::primitive::i64::count_ones(*self) }
}
impl ZrTypeListInteger for isize {
    fn __zr_list_rotateLeft(&self, other: u32) -> Self { ::std::primitive::isize::rotate_left(*self, other) }
    fn __zr_list_rotateRight(&self, other: u32) -> Self { ::std::primitive::isize::rotate_right(*self, other) }
    fn __zr_list_countOnes(&self) -> u32 { ::std::primitive::isize::count_ones(*self) }
}
impl ZrTypeListInteger for u8 {
    fn __zr_list_rotateLeft(&self, other: u32) -> Self { ::std::primitive::u8::rotate_left(*self, other) }
    fn __zr_list_rotateRight(&self, other: u32) -> Self { ::std::primitive::u8::rotate_right(*self, other) }
    fn __zr_list_countOnes(&self) -> u32 { ::std::primitive::u8::count_ones(*self) }
}
impl ZrTypeListInteger for u16 {
    fn __zr_list_rotateLeft(&self, other: u32) -> Self { ::std::primitive::u16::rotate_left(*self, other) }
    fn __zr_list_rotateRight(&self, other: u32) -> Self { ::std::primitive::u16::rotate_right(*self, other) }
    fn __zr_list_countOnes(&self) -> u32 { ::std::primitive::u16::count_ones(*self) }
}
impl ZrTypeListInteger for u32 {
    fn __zr_list_rotateLeft(&self, other: u32) -> Self { ::std::primitive::u32::rotate_left(*self, other) }
    fn __zr_list_rotateRight(&self, other: u32) -> Self { ::std::primitive::u32::rotate_right(*self, other) }
    fn __zr_list_countOnes(&self) -> u32 { ::std::primitive::u32::count_ones(*self) }
}
impl ZrTypeListInteger for u64 {
    fn __zr_list_rotateLeft(&self, other: u32) -> Self { ::std::primitive::u64::rotate_left(*self, other) }
    fn __zr_list_rotateRight(&self, other: u32) -> Self { ::std::primitive::u64::rotate_right(*self, other) }
    fn __zr_list_countOnes(&self) -> u32 { ::std::primitive::u64::count_ones(*self) }
}
impl ZrTypeListInteger for usize {
    fn __zr_list_rotateLeft(&self, other: u32) -> Self { ::std::primitive::usize::rotate_left(*self, other) }
    fn __zr_list_rotateRight(&self, other: u32) -> Self { ::std::primitive::usize::rotate_right(*self, other) }
    fn __zr_list_countOnes(&self) -> u32 { ::std::primitive::usize::count_ones(*self) }
}

fn mezcla<T: ::std::clone::Clone + 'static + crate::ZrTypeListInteger + ::std::cmp::Ord + ::std::cmp::PartialEq + ::std::fmt::Display>(a: &T, b: &T) -> T {
    return (*b).clone() & ((*b).clone() ^ (*a).clone()) | ((*a).clone() ^ (*b).clone()) << ((1) as i128);
}

fn cuenta<T: ::std::clone::Clone + 'static + crate::ZrTypeListInteger + ::std::cmp::Ord + ::std::cmp::PartialEq + ::std::fmt::Display>(x: &T) -> u32 {
    return x.__zr_list_rotateLeft(3u32).__zr_list_rotateRight(1u32).__zr_list_countOnes();
}

fn ajusta<T: ::std::clone::Clone + 'static + crate::ZrTypeListInteger + ::std::cmp::Ord + ::std::cmp::PartialEq + ::std::fmt::Display>(x: &T, y: &T, n: u32) -> T {
    let mut z: T = (*x).clone() | (*y).clone();
    z &= (*y).clone();
    z ^= (*x).clone();
    z <<= ((n) as i128);
    z >>= ((n) as i128);
    return z;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    println!("{}", mezcla::<u8>(&(5u8), &(3u8)));
    println!("{}", mezcla::<i16>(&(-2i16), &(3i16)));
    println!("{}", cuenta::<u32>(&(7u32)));
    println!("{}", ajusta::<i32>(&(5), &(3), 2u32));
}
