#![forbid(unsafe_code)]
// Generado por zer desde bits_methods.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn main() {
    let x: u8 = 24u8;
    let unos: u32 = ::std::primitive::u8::count_ones(x);
    let ceros: u32 = ::std::primitive::u8::count_zeros(x);
    let inicio: u32 = ::std::primitive::u8::leading_zeros(x);
    let fin: u32 = ::std::primitive::u8::trailing_zeros(x);
    println!("{} {} {} {}", unos, ceros, inicio, fin);
    let izquierda: u8 = ::std::primitive::u8::rotate_left(x, 12u32);
    let derecha: u8 = ::std::primitive::u8::rotate_right(x, 4u32);
    println!("{} {}", izquierda, derecha);
    let a: i8 = -128i8;
    println!("{} {} {}", ::std::primitive::i8::rotate_left(a, 1u32), ::std::primitive::i8::rotate_right(a, 1u32), ::std::primitive::i8::count_zeros(a));
    println!("{} {}", ::std::primitive::i128::leading_zeros(0i128), ::std::primitive::u128::trailing_zeros(0u128));
    println!("{} {}", ::std::primitive::isize::count_ones(-1isize), ::std::primitive::usize::leading_zeros(::std::primitive::usize::rotate_right(1usize, 1u32)));
}
