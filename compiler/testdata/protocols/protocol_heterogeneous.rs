#![forbid(unsafe_code)]
// Generado por zer desde protocol_heterogeneous.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Copy)]
struct Amount {
    n: i32,
}

impl Amount {
    fn __zr_mul(&self, factor: i64) -> Amount {
        return Amount { n: self.n };
    }
}

impl ::std::ops::Mul<i64> for Amount {
    type Output = Amount;
    fn mul(self, mut other: i64) -> Self::Output { self.__zr_mul(other) }
}

fn main() {
    let a: Amount = Amount { n: 7 };
    let b: Amount = { let __zr_tmp_0 = &a; let __zr_tmp_1 = &2i64; __zr_tmp_0.__zr_mul(*__zr_tmp_1) };
    println!("{}", b.n);
}
