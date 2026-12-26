#![forbid(unsafe_code)]
// Generado por zer desde math_integers.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

mod zr_rt {
    pub(super) struct MathLimitation(pub(super) &'static str);
    pub(super) fn run(main: fn()) {
        ::std::panic::set_hook(::std::boxed::Box::new(|_| {}));
        if let Err(error) = ::std::panic::catch_unwind(main) {
            eprintln!("limitación: {}", message(error.as_ref()));
            ::std::process::exit(1);
        }
    }
    pub(super) fn message(payload: &(dyn ::std::any::Any + Send)) -> ::std::string::String {
        if let Some(e) = payload.downcast_ref::<MathLimitation>() { return e.0.to_string(); }
        let message = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap_or("fallo de la máquina");
        if message.contains("overflow") { "overflow entero".to_string() }
        else if message.contains("divide by zero") || message.contains("divisor of zero") { "división entera por cero".to_string() }
        else if message.contains("index out of bounds") { "índice fuera de rango".to_string() }
        else if message.contains("Option::unwrap()") { "valor vacío: revisa si es nil".to_string() }
        else { message.to_string() }
    }
}

pub(crate) trait ZrTypeListInteger: Sized {
    fn __zr_list_pow(&self, n: u32) -> Self;
    fn __zr_list_sqrt(&self) -> Self;
    fn __zr_list_sign(&self) -> Self;
    fn __zr_list_clamp(&self, min: &Self, max: &Self) -> Self;
}
impl ZrTypeListInteger for i8 {
    fn __zr_list_pow(&self, n: u32) -> Self { i8::checked_pow(*self, n).expect("attempt to calculate with overflow") }
    fn __zr_list_sqrt(&self) -> Self { ::std::primitive::i8::checked_isqrt(*self).unwrap_or_else(|| ::std::panic::panic_any(crate::zr_rt::MathLimitation("raíz cuadrada de un entero negativo"))) }
    fn __zr_list_sign(&self) -> Self { ::std::primitive::i8::signum(*self) }
    fn __zr_list_clamp(&self, min: &Self, max: &Self) -> Self { ({ let __zr_clamp_0: ::std::primitive::i8 = *self; let __zr_min_1: ::std::primitive::i8 = *min; let __zr_max_2: ::std::primitive::i8 = *max; if __zr_min_1 > __zr_max_2 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_0 < __zr_min_1 { __zr_min_1 } else if __zr_clamp_0 > __zr_max_2 { __zr_max_2 } else { __zr_clamp_0 } }) }
}
impl ZrTypeListInteger for i16 {
    fn __zr_list_pow(&self, n: u32) -> Self { i16::checked_pow(*self, n).expect("attempt to calculate with overflow") }
    fn __zr_list_sqrt(&self) -> Self { ::std::primitive::i16::checked_isqrt(*self).unwrap_or_else(|| ::std::panic::panic_any(crate::zr_rt::MathLimitation("raíz cuadrada de un entero negativo"))) }
    fn __zr_list_sign(&self) -> Self { ::std::primitive::i16::signum(*self) }
    fn __zr_list_clamp(&self, min: &Self, max: &Self) -> Self { ({ let __zr_clamp_3: ::std::primitive::i16 = *self; let __zr_min_4: ::std::primitive::i16 = *min; let __zr_max_5: ::std::primitive::i16 = *max; if __zr_min_4 > __zr_max_5 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_3 < __zr_min_4 { __zr_min_4 } else if __zr_clamp_3 > __zr_max_5 { __zr_max_5 } else { __zr_clamp_3 } }) }
}
impl ZrTypeListInteger for i32 {
    fn __zr_list_pow(&self, n: u32) -> Self { i32::checked_pow(*self, n).expect("attempt to calculate with overflow") }
    fn __zr_list_sqrt(&self) -> Self { ::std::primitive::i32::checked_isqrt(*self).unwrap_or_else(|| ::std::panic::panic_any(crate::zr_rt::MathLimitation("raíz cuadrada de un entero negativo"))) }
    fn __zr_list_sign(&self) -> Self { ::std::primitive::i32::signum(*self) }
    fn __zr_list_clamp(&self, min: &Self, max: &Self) -> Self { ({ let __zr_clamp_6: ::std::primitive::i32 = *self; let __zr_min_7: ::std::primitive::i32 = *min; let __zr_max_8: ::std::primitive::i32 = *max; if __zr_min_7 > __zr_max_8 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_6 < __zr_min_7 { __zr_min_7 } else if __zr_clamp_6 > __zr_max_8 { __zr_max_8 } else { __zr_clamp_6 } }) }
}
impl ZrTypeListInteger for i64 {
    fn __zr_list_pow(&self, n: u32) -> Self { i64::checked_pow(*self, n).expect("attempt to calculate with overflow") }
    fn __zr_list_sqrt(&self) -> Self { ::std::primitive::i64::checked_isqrt(*self).unwrap_or_else(|| ::std::panic::panic_any(crate::zr_rt::MathLimitation("raíz cuadrada de un entero negativo"))) }
    fn __zr_list_sign(&self) -> Self { ::std::primitive::i64::signum(*self) }
    fn __zr_list_clamp(&self, min: &Self, max: &Self) -> Self { ({ let __zr_clamp_9: ::std::primitive::i64 = *self; let __zr_min_10: ::std::primitive::i64 = *min; let __zr_max_11: ::std::primitive::i64 = *max; if __zr_min_10 > __zr_max_11 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_9 < __zr_min_10 { __zr_min_10 } else if __zr_clamp_9 > __zr_max_11 { __zr_max_11 } else { __zr_clamp_9 } }) }
}
impl ZrTypeListInteger for isize {
    fn __zr_list_pow(&self, n: u32) -> Self { isize::checked_pow(*self, n).expect("attempt to calculate with overflow") }
    fn __zr_list_sqrt(&self) -> Self { ::std::primitive::isize::checked_isqrt(*self).unwrap_or_else(|| ::std::panic::panic_any(crate::zr_rt::MathLimitation("raíz cuadrada de un entero negativo"))) }
    fn __zr_list_sign(&self) -> Self { ::std::primitive::isize::signum(*self) }
    fn __zr_list_clamp(&self, min: &Self, max: &Self) -> Self { ({ let __zr_clamp_12: ::std::primitive::isize = *self; let __zr_min_13: ::std::primitive::isize = *min; let __zr_max_14: ::std::primitive::isize = *max; if __zr_min_13 > __zr_max_14 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_12 < __zr_min_13 { __zr_min_13 } else if __zr_clamp_12 > __zr_max_14 { __zr_max_14 } else { __zr_clamp_12 } }) }
}
impl ZrTypeListInteger for u8 {
    fn __zr_list_pow(&self, n: u32) -> Self { u8::checked_pow(*self, n).expect("attempt to calculate with overflow") }
    fn __zr_list_sqrt(&self) -> Self { ::std::primitive::u8::isqrt(*self) }
    fn __zr_list_sign(&self) -> Self { (((*self) != 0) as ::std::primitive::u8) }
    fn __zr_list_clamp(&self, min: &Self, max: &Self) -> Self { ({ let __zr_clamp_15: ::std::primitive::u8 = *self; let __zr_min_16: ::std::primitive::u8 = *min; let __zr_max_17: ::std::primitive::u8 = *max; if __zr_min_16 > __zr_max_17 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_15 < __zr_min_16 { __zr_min_16 } else if __zr_clamp_15 > __zr_max_17 { __zr_max_17 } else { __zr_clamp_15 } }) }
}
impl ZrTypeListInteger for u16 {
    fn __zr_list_pow(&self, n: u32) -> Self { u16::checked_pow(*self, n).expect("attempt to calculate with overflow") }
    fn __zr_list_sqrt(&self) -> Self { ::std::primitive::u16::isqrt(*self) }
    fn __zr_list_sign(&self) -> Self { (((*self) != 0) as ::std::primitive::u16) }
    fn __zr_list_clamp(&self, min: &Self, max: &Self) -> Self { ({ let __zr_clamp_18: ::std::primitive::u16 = *self; let __zr_min_19: ::std::primitive::u16 = *min; let __zr_max_20: ::std::primitive::u16 = *max; if __zr_min_19 > __zr_max_20 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_18 < __zr_min_19 { __zr_min_19 } else if __zr_clamp_18 > __zr_max_20 { __zr_max_20 } else { __zr_clamp_18 } }) }
}
impl ZrTypeListInteger for u32 {
    fn __zr_list_pow(&self, n: u32) -> Self { u32::checked_pow(*self, n).expect("attempt to calculate with overflow") }
    fn __zr_list_sqrt(&self) -> Self { ::std::primitive::u32::isqrt(*self) }
    fn __zr_list_sign(&self) -> Self { (((*self) != 0) as ::std::primitive::u32) }
    fn __zr_list_clamp(&self, min: &Self, max: &Self) -> Self { ({ let __zr_clamp_21: ::std::primitive::u32 = *self; let __zr_min_22: ::std::primitive::u32 = *min; let __zr_max_23: ::std::primitive::u32 = *max; if __zr_min_22 > __zr_max_23 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_21 < __zr_min_22 { __zr_min_22 } else if __zr_clamp_21 > __zr_max_23 { __zr_max_23 } else { __zr_clamp_21 } }) }
}
impl ZrTypeListInteger for u64 {
    fn __zr_list_pow(&self, n: u32) -> Self { u64::checked_pow(*self, n).expect("attempt to calculate with overflow") }
    fn __zr_list_sqrt(&self) -> Self { ::std::primitive::u64::isqrt(*self) }
    fn __zr_list_sign(&self) -> Self { (((*self) != 0) as ::std::primitive::u64) }
    fn __zr_list_clamp(&self, min: &Self, max: &Self) -> Self { ({ let __zr_clamp_24: ::std::primitive::u64 = *self; let __zr_min_25: ::std::primitive::u64 = *min; let __zr_max_26: ::std::primitive::u64 = *max; if __zr_min_25 > __zr_max_26 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_24 < __zr_min_25 { __zr_min_25 } else if __zr_clamp_24 > __zr_max_26 { __zr_max_26 } else { __zr_clamp_24 } }) }
}
impl ZrTypeListInteger for usize {
    fn __zr_list_pow(&self, n: u32) -> Self { usize::checked_pow(*self, n).expect("attempt to calculate with overflow") }
    fn __zr_list_sqrt(&self) -> Self { ::std::primitive::usize::isqrt(*self) }
    fn __zr_list_sign(&self) -> Self { (((*self) != 0) as ::std::primitive::usize) }
    fn __zr_list_clamp(&self, min: &Self, max: &Self) -> Self { ({ let __zr_clamp_27: ::std::primitive::usize = *self; let __zr_min_28: ::std::primitive::usize = *min; let __zr_max_29: ::std::primitive::usize = *max; if __zr_min_28 > __zr_max_29 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_27 < __zr_min_28 { __zr_min_28 } else if __zr_clamp_27 > __zr_max_29 { __zr_max_29 } else { __zr_clamp_27 } }) }
}

fn measure<T: ::std::clone::Clone + 'static + crate::ZrTypeListInteger + ::std::cmp::Ord + ::std::cmp::PartialEq + ::std::fmt::Display>(n: &T, low: &T, high: &T) -> (T, T, T, T) {
    return (n.__zr_list_pow(2u32), n.__zr_list_sqrt(), n.__zr_list_sign(), n.__zr_list_clamp(low, high));
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    println!("{} {} {}", i8::checked_pow(-2i8, 3u32).expect("attempt to calculate with overflow"), u8::checked_pow(2u8, 3u32).expect("attempt to calculate with overflow"), u8::checked_pow(0u8, 0u32).expect("attempt to calculate with overflow"));
    println!("{} {} {}", ::std::primitive::i64::checked_isqrt(80i64).unwrap_or_else(|| ::std::panic::panic_any(crate::zr_rt::MathLimitation("raíz cuadrada de un entero negativo"))), ::std::primitive::u8::isqrt(0u8), ::std::primitive::u128::isqrt(340282366920938463463374607431768211455u128));
    println!("{} {} {} {} {}", ::std::primitive::i32::signum(-7), ::std::primitive::i32::signum(0), ::std::primitive::i32::signum(7), (((0u32) != 0) as ::std::primitive::u32), (((7u32) != 0) as ::std::primitive::u32));
    println!("{} {} {}", ({ let __zr_clamp_30: ::std::primitive::i32 = -7; let __zr_min_31: ::std::primitive::i32 = -3; let __zr_max_32: ::std::primitive::i32 = 5; if __zr_min_31 > __zr_max_32 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_30 < __zr_min_31 { __zr_min_31 } else if __zr_clamp_30 > __zr_max_32 { __zr_max_32 } else { __zr_clamp_30 } }), ({ let __zr_clamp_33: ::std::primitive::u32 = 7u32; let __zr_min_34: ::std::primitive::u32 = 1u32; let __zr_max_35: ::std::primitive::u32 = 5u32; if __zr_min_34 > __zr_max_35 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_33 < __zr_min_34 { __zr_min_34 } else if __zr_clamp_33 > __zr_max_35 { __zr_max_35 } else { __zr_clamp_33 } }), ({ let __zr_clamp_36: ::std::primitive::u32 = 4u32; let __zr_min_37: ::std::primitive::u32 = 4u32; let __zr_max_38: ::std::primitive::u32 = 4u32; if __zr_min_37 > __zr_max_38 { ::std::panic::panic_any(crate::zr_rt::MathLimitation("clamp(): el mínimo es mayor que el máximo")) } else if __zr_clamp_36 < __zr_min_37 { __zr_min_37 } else if __zr_clamp_36 > __zr_max_38 { __zr_max_38 } else { __zr_clamp_36 } }));
    let (sPow, sRoot, sSign, sClamp) = measure::<i8>(&(5i8), &(8i8), &(10i8));
    let (uPow, uRoot, uSign, uClamp) = measure::<u16>(&(12u16), &(8u16), &(10u16));
    println!("{} {} {} {}", sPow, sRoot, sSign, sClamp);
    println!("{} {} {} {}", uPow, uRoot, uSign, uClamp);
}

mod zr_math {
}
