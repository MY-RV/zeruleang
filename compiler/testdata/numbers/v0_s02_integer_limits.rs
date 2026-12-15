#![forbid(unsafe_code)]
// Generado por zer desde v0_s02_integer_limits.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn main() {
    let i8Low: i8 = -128i8;
    let i8High: i8 = 127i8;
    let i8Zero: i8 = 0i8;
    println!("{} {} {}", i8Low, i8Zero, i8High);
    let i16Low: i16 = -32768i16;
    let i16High: i16 = 32767i16;
    let i16Zero: i16 = 0i16;
    println!("{} {} {}", i16Low, i16Zero, i16High);
    let i32Low: i32 = -2147483648;
    let i32High: i32 = 2147483647;
    let i32Zero: i32 = 0;
    println!("{} {} {}", i32Low, i32Zero, i32High);
    let i64Low: i64 = -9223372036854775808i64;
    let i64High: i64 = 9223372036854775807i64;
    let i64Zero: i64 = 0i64;
    println!("{} {} {}", i64Low, i64Zero, i64High);
    let isizeLow: isize = -9223372036854775808isize;
    let isizeHigh: isize = 9223372036854775807isize;
    let isizeZero: isize = 0isize;
    println!("{} {} {}", isizeLow, isizeZero, isizeHigh);
    let u8Low: u8 = 0u8;
    let u8High: u8 = 255u8;
    println!("{} {}", u8Low, u8High);
    let u16Low: u16 = 0u16;
    let u16High: u16 = 65535u16;
    println!("{} {}", u16Low, u16High);
    let u32Low: u32 = 0u32;
    let u32High: u32 = 4294967295u32;
    println!("{} {}", u32Low, u32High);
    let u64Low: u64 = 0u64;
    let u64High: u64 = 18446744073709551615u64;
    println!("{} {}", u64Low, u64High);
    let usizeLow: usize = 0usize;
    let usizeHigh: usize = 18446744073709551615usize;
    println!("{} {}", usizeLow, usizeHigh);
    let hugeZero: i128 = 0i128;
    let unsignedZero: u128 = 0u128;
    println!("{} {}", hugeZero, unsignedZero);
}
