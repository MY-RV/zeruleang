#![forbid(unsafe_code)]
// Generado por zer desde bits.zr. No editar.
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

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut a: i8 = -10i8;
    let b: i8 = 3i8;
    println!("{} {} {} {} {} {}", a & b, a | b, a ^ b, a & (a ^ b), a << 1u64, a >> 2);
    a &= 15i8;
    a |= 8i8;
    a ^= 3i8;
    a <<= 2u32;
    a >>= 1;
    println!("{}", a);
    let mut x: u8 = 202u8;
    let y: u8 = 15u8;
    println!("{} {} {} {} {} {}", x & y, x | y, x ^ y, x & (x ^ y), x << 1, x >> 2i128);
    x &= y;
    x |= 16u8;
    x ^= 3u8;
    x <<= 2i16;
    x >>= 1u128;
    println!("{}", x);
    let mut ancho: i16 = -256i16;
    println!("{} {}", i16::from(x) | ancho, ancho ^ i16::from(x));
    ancho |= i16::from(x);
    println!("{}", ancho);
    println!("{}", ::std::primitive::u8::count_zeros(1u8 << 1u64));
    println!("{}", ::std::primitive::i32::count_zeros(1 << 1u64));
    println!("{}", 1i128 << 127 >> 127);
    println!("{}", 1u128 << 127 >> 127);
    println!("{}", -b * 3i8 + 10i8 << 1 + 1);
    println!("{}", 6 & 3 << 1);
    println!("{}", 7 ^ 3 & 1);
    println!("{}", 1 | 3 ^ 1);
    println!("{}", (1 | 2) & 2);
    println!("{}", 8 >> 1 >> 1);
    println!("{}", a & 1i8 == 0i8 && x | 1u8 == 51u8 || false);
}
