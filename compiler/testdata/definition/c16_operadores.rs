#![forbid(unsafe_code)]
// Generado por zer desde c16_operadores.zr. No editar.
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
struct Monto {
    centavos: i64,
}

impl Monto {
    fn __zr_eq(&self, otro: &Monto) -> bool {
        return self.centavos == otro.centavos;
    }

    fn __zr_lt(&self, otro: &Monto) -> bool {
        return self.centavos < otro.centavos;
    }

    fn __zr_add(&self, otro: &Monto) -> Monto {
        return Monto { centavos: self.centavos + otro.centavos };
    }

    fn __zr_string(&self) -> String {
        return format!("{} centavos", self.centavos);
    }
}

impl ::std::fmt::Display for Monto {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { write!(f, "{}", self.__zr_string()) }
}

impl ::std::cmp::PartialEq for Monto {
    fn eq(&self, other: &Self) -> bool { self.__zr_eq(other) }
}

impl ::std::cmp::PartialOrd for Monto {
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

impl ::std::ops::Add<Monto> for Monto {
    type Output = Monto;
    fn add(self, mut other: Monto) -> Self::Output { self.__zr_add(&other) }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut a: Monto = Monto { centavos: 100i64 };
    let b: Monto = Monto { centavos: 50i64 };
    { let __zr_tmp_0 = &b; let __zr_tmp_1 = (a).__zr_add(__zr_tmp_0); a = __zr_tmp_1; }
    if { let __zr_tmp_2 = &a; let __zr_tmp_3 = &b; !__zr_tmp_2.__zr_lt(__zr_tmp_3) } {
        println!("{}", a);
    }
}
