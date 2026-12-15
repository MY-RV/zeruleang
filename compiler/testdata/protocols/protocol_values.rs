#![forbid(unsafe_code)]
// Generado por zer desde protocol_values.zr. No editar.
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
struct Money {
    amount: i32,
    currency: String,
}

#[derive(Clone)]
struct Wallet {
    cash: Money,
}

#[derive(Clone, Copy)]
struct Backoff {
    base: i32,
}

#[derive(Clone)]
struct Lease {
    id: i32,
}

impl Money {
    fn __zr_string(&self) -> String {
        return format!("{}{}", self.amount, self.currency);
    }

    fn __zr_eq(&self, other: &Money) -> bool {
        return self.amount == other.amount && ((&self.currency).to_string() == (&other.currency).to_string());
    }

    fn __zr_lt(&self, other: &Money) -> bool {
        return self.amount < other.amount;
    }

    fn __zr_add(&self, other: &Money) -> Money {
        return Money { amount: self.amount + other.amount, currency: self.currency.clone() };
    }

    fn __zr_sub(&self, other: &Money) -> Money {
        return Money { amount: self.amount - other.amount, currency: self.currency.clone() };
    }

    fn __zr_mul(&self, factor: i32) -> Money {
        return Money { amount: self.amount * factor, currency: self.currency.clone() };
    }

    fn __zr_div(&self, factor: i32) -> Money {
        return Money { amount: self.amount / factor, currency: self.currency.clone() };
    }

    fn __zr_rem(&self, factor: i32) -> Money {
        return Money { amount: self.amount % factor, currency: self.currency.clone() };
    }
}

impl Backoff {
    fn __zr_call(&self, attempt: i32) -> i32 {
        return self.base * attempt;
    }
}

impl Lease {
    fn __zr_dispose(&self) {
        println!("close {}", self.id);
    }
}

impl ::std::fmt::Display for Money {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { write!(f, "{}", self.__zr_string()) }
}

impl ::std::cmp::PartialEq for Money {
    fn eq(&self, other: &Self) -> bool { self.__zr_eq(other) }
}

impl ::std::cmp::PartialOrd for Money {
    fn partial_cmp(&self, other: &Self) -> ::std::option::Option<::std::cmp::Ordering> {
        if self.__zr_lt(other) { ::std::option::Option::Some(::std::cmp::Ordering::Less) }
        else if other.__zr_lt(self) { ::std::option::Option::Some(::std::cmp::Ordering::Greater) }
        else { ::std::option::Option::Some(::std::cmp::Ordering::Equal) }
    }
    fn lt(&self, other: &Self) -> bool { self.__zr_lt(other) }
    fn gt(&self, other: &Self) -> bool { other.__zr_lt(self) }
    fn le(&self, other: &Self) -> bool { !other.__zr_lt(self) }
    fn ge(&self, other: &Self) -> bool { !self.__zr_lt(other) }
}

impl ::std::ops::Add<Money> for Money {
    type Output = Money;
    fn add(self, mut other: Money) -> Self::Output { self.__zr_add(&other) }
}

impl ::std::ops::Sub<Money> for Money {
    type Output = Money;
    fn sub(self, mut other: Money) -> Self::Output { self.__zr_sub(&other) }
}

impl ::std::ops::Mul<i32> for Money {
    type Output = Money;
    fn mul(self, mut other: i32) -> Self::Output { self.__zr_mul(other) }
}

impl ::std::ops::Div<i32> for Money {
    type Output = Money;
    fn div(self, mut other: i32) -> Self::Output { self.__zr_div(other) }
}

impl ::std::ops::Rem<i32> for Money {
    type Output = Money;
    fn rem(self, mut other: i32) -> Self::Output { self.__zr_rem(other) }
}

impl ::std::ops::Drop for Lease {
    fn drop(&mut self) { self.__zr_dispose(); }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut a: Money = Money { amount: 8, currency: String::from("¢") };
    let b: Money = Money { amount: 2, currency: String::from("¢") };
    println!("{}", { let __zr_tmp_0 = &a; let __zr_tmp_1 = &b; __zr_tmp_0.__zr_add(__zr_tmp_1) });
    println!("{}/{}/{}/{}/{}/{}/{}", a, b, { let __zr_tmp_2 = &a; let __zr_tmp_3 = &b; __zr_tmp_2.__zr_eq(__zr_tmp_3) }, { let __zr_tmp_4 = &a; let __zr_tmp_5 = &b; !__zr_tmp_4.__zr_eq(__zr_tmp_5) }, { let __zr_tmp_6 = &a; let __zr_tmp_7 = &b; !__zr_tmp_6.__zr_lt(__zr_tmp_7) }, { let __zr_tmp_8 = &a; let __zr_tmp_9 = &b; __zr_tmp_9.__zr_lt(__zr_tmp_8) }, { let __zr_tmp_10 = &a; let __zr_tmp_11 = &b; !__zr_tmp_11.__zr_lt(__zr_tmp_10) });
    println!("{}/{}/{}", { let __zr_tmp_12 = &a; let __zr_tmp_13 = &2; __zr_tmp_12.__zr_div(*__zr_tmp_13) }, { let __zr_tmp_14 = &a; let __zr_tmp_15 = &3; __zr_tmp_14.__zr_rem(*__zr_tmp_15) }, { let __zr_tmp_16 = &a; let __zr_tmp_17 = &b; __zr_tmp_16.__zr_sub(__zr_tmp_17) });
    { let __zr_tmp_18 = &b; let __zr_tmp_19 = (a).__zr_add(__zr_tmp_18); a = __zr_tmp_19; }
    { let __zr_tmp_20 = 2; let __zr_tmp_21 = (a).__zr_mul(__zr_tmp_20); a = __zr_tmp_21; }
    println!("{}", a);
    let mut wallet: Wallet = Wallet { cash: a.clone() };
    { let __zr_tmp_22 = &b; let __zr_tmp_23 = (wallet.cash).__zr_add(__zr_tmp_22); wallet.cash = __zr_tmp_23; }
    println!("{}", wallet.cash);
    let mut xs: Vec<Money> = vec![a.clone(), b.clone()];
    { let __zr_tmp_24 = (0) as usize; let _ = &((xs)[__zr_tmp_24]); let __zr_tmp_25 = &b; let __zr_tmp_26 = ((xs)[__zr_tmp_24]).__zr_add(__zr_tmp_25); (xs)[__zr_tmp_24] = __zr_tmp_26; }
    println!("{}", (xs)[(0) as usize]);
    println!("{}", a);
    let backoff: Backoff = Backoff { base: 4 };
    println!("{}", backoff.__zr_call(3));
    println!("{}", (Backoff { base: 5 }).__zr_call(3));
    {
        '__zr_blk_27: {
            let lease: Lease = Lease { id: 7 };
            println!("open {}", lease.id);
        }
    };
    println!("done");
}
