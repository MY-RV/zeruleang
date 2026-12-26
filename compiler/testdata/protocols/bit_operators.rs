#![forbid(unsafe_code)]
// Generado por zer desde bit_operators.zr. No editar.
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

#[derive(Clone)]
pub(crate) enum __zr_union_1 {
    Case0(Bits),
    Case1(String),
}

#[derive(Clone, Copy)]
struct Bits {
    n: u8,
}

#[derive(Clone, Copy)]
struct Caja<T: ::std::clone::Clone + 'static> {
    valor: T,
}

impl Bits {
    fn __zr_bitand(&self, b: &Bits) -> Bits {
        return Bits { n: self.n & b.n };
    }

    fn __zr_bitor(&self, b: &Bits) -> Bits {
        return Bits { n: self.n | b.n };
    }

    fn __zr_bitxor(&self, b: &Bits) -> Bits {
        return Bits { n: self.n ^ b.n };
    }

    fn __zr_not(&self) -> bool {
        return self.n == 0u8;
    }

    fn __zr_shl(&self, k: u32) -> Bits {
        return Bits { n: self.n << k };
    }

    fn __zr_shr(&self, k: u32) -> Bits {
        return Bits { n: self.n >> k };
    }

    fn activa(&mut self) {
        self.n |= 1u8;
    }
}

impl ::std::ops::BitAnd<Bits> for Bits {
    type Output = Bits;
    fn bitand(self, mut other: Bits) -> Self::Output { self.__zr_bitand(&other) }
}

impl ::std::ops::BitOr<Bits> for Bits {
    type Output = Bits;
    fn bitor(self, mut other: Bits) -> Self::Output { self.__zr_bitor(&other) }
}

impl ::std::ops::BitXor<Bits> for Bits {
    type Output = Bits;
    fn bitxor(self, mut other: Bits) -> Self::Output { self.__zr_bitxor(&other) }
}

impl ::std::ops::Shl<u32> for Bits {
    type Output = Bits;
    fn shl(self, mut other: u32) -> Self::Output { self.__zr_shl(other) }
}

impl ::std::ops::Shr<u32> for Bits {
    type Output = Bits;
    fn shr(self, mut other: u32) -> Self::Output { self.__zr_shr(other) }
}

impl ::std::ops::Not for Bits {
    type Output = bool;
    fn not(self) -> Self::Output { self.__zr_not() }
}

fn activa(b: &mut Bits) {
    b.activa();
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut a: Bits = Bits { n: 10u8 };
    let b: Bits = Bits { n: 3u8 };
    println!("{} {} {} {} {}", ({ let __zr_tmp_0 = &a; let __zr_tmp_1 = &b; __zr_tmp_0.__zr_bitand(__zr_tmp_1) }).n, ({ let __zr_tmp_2 = &a; let __zr_tmp_3 = &b; __zr_tmp_2.__zr_bitor(__zr_tmp_3) }).n, ({ let __zr_tmp_4 = &a; let __zr_tmp_5 = &b; __zr_tmp_4.__zr_bitxor(__zr_tmp_5) }).n, ({ let __zr_tmp_6 = &a; let __zr_tmp_7 = &({ let __zr_tmp_8 = &a; let __zr_tmp_9 = &b; __zr_tmp_8.__zr_bitxor(__zr_tmp_9) }); __zr_tmp_6.__zr_bitand(__zr_tmp_7) }).n, a.__zr_not());
    println!("{} {}", ({ let __zr_tmp_10 = &a; let __zr_tmp_11 = &2u32; __zr_tmp_10.__zr_shl(*__zr_tmp_11) }).n, ({ let __zr_tmp_12 = &a; let __zr_tmp_13 = &1u32; __zr_tmp_12.__zr_shr(*__zr_tmp_13) }).n);
    { let __zr_tmp_14 = &b; let __zr_tmp_15 = (a).__zr_bitand(__zr_tmp_14); a = __zr_tmp_15; }
    { let __zr_tmp_16 = &b; let __zr_tmp_17 = (a).__zr_bitor(__zr_tmp_16); a = __zr_tmp_17; }
    { let __zr_tmp_18 = &(Bits { n: 1u8 }); let __zr_tmp_19 = (a).__zr_bitxor(__zr_tmp_18); a = __zr_tmp_19; }
    { let __zr_tmp_20 = 2u32; let __zr_tmp_21 = (a).__zr_shl(__zr_tmp_20); a = __zr_tmp_21; }
    { let __zr_tmp_22 = 1u32; let __zr_tmp_23 = (a).__zr_shr(__zr_tmp_22); a = __zr_tmp_23; }
    activa(&mut a);
    let caja: Caja<Caja<i32>> = Caja::<Caja<i32>> { valor: Caja::<i32> { valor: 12 } };
    println!("{} {}", a.n, caja.valor.valor >> 1);
}
