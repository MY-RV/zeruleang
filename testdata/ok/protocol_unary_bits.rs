#![forbid(unsafe_code)]
// Generado por zer desde protocol_unary_bits.zr. No editar.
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

#[derive(Clone, Copy)]
struct Bits {
    n: i32,
}

impl Bits {
    fn __zr_neg(&self) -> Bits {
        return Bits { n: -self.n };
    }

    fn __zr_sub(&self, other: &Bits) -> Bits {
        return Bits { n: self.n - other.n };
    }

    fn __zr_not(&self) -> bool {
        return self.n == 0;
    }

    fn __zr_bitand(&self, other: &Bits) -> Bits {
        return Bits { n: self.n & other.n };
    }

    fn __zr_bitor(&self, other: &Bits) -> Bits {
        return Bits { n: self.n | other.n };
    }

    fn __zr_bitxor(&self, other: &Bits) -> Bits {
        return Bits { n: self.n ^ other.n };
    }

    fn __zr_shl(&self, other: &Bits) -> Bits {
        return Bits { n: self.n << other.n };
    }

    fn __zr_shr(&self, other: &Bits) -> Bits {
        return Bits { n: self.n >> other.n };
    }
}

impl ::std::ops::Sub<Bits> for Bits {
    type Output = Bits;
    fn sub(self, mut other: Bits) -> Self::Output { self.__zr_sub(&other) }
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

impl ::std::ops::Shl<Bits> for Bits {
    type Output = Bits;
    fn shl(self, mut other: Bits) -> Self::Output { self.__zr_shl(&other) }
}

impl ::std::ops::Shr<Bits> for Bits {
    type Output = Bits;
    fn shr(self, mut other: Bits) -> Self::Output { self.__zr_shr(&other) }
}

impl ::std::ops::Neg for Bits {
    type Output = Bits;
    fn neg(self) -> Self::Output { self.__zr_neg() }
}

impl ::std::ops::Not for Bits {
    type Output = bool;
    fn not(self) -> Self::Output { self.__zr_not() }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut a: Bits = Bits { n: 6 };
    let b: Bits = Bits { n: 3 };
    let c: Bits = Bits { n: 1 };
    println!("{}", a.__zr_neg().n);
    println!("{}", ({ let __zr_tmp_0 = &a; let __zr_tmp_1 = &b; __zr_tmp_0.__zr_sub(__zr_tmp_1) }).n);
    println!("{}", a.__zr_not());
    println!("{}", ({ let __zr_tmp_2 = &a; let __zr_tmp_3 = &b; __zr_tmp_2.__zr_bitand(__zr_tmp_3) }).n);
    println!("{}", ({ let __zr_tmp_4 = &a; let __zr_tmp_5 = &b; __zr_tmp_4.__zr_bitor(__zr_tmp_5) }).n);
    println!("{}", ({ let __zr_tmp_6 = &a; let __zr_tmp_7 = &b; __zr_tmp_6.__zr_bitxor(__zr_tmp_7) }).n);
    println!("{}", ({ let __zr_tmp_8 = &a; let __zr_tmp_9 = &c; __zr_tmp_8.__zr_shl(__zr_tmp_9) }).n);
    println!("{}", ({ let __zr_tmp_10 = &a; let __zr_tmp_11 = &c; __zr_tmp_10.__zr_shr(__zr_tmp_11) }).n);
    { let __zr_tmp_12 = &b; let __zr_tmp_13 = (a).__zr_bitand(__zr_tmp_12); a = __zr_tmp_13; }
    println!("{}", a.n);
}
