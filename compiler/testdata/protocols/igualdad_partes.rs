#![forbid(unsafe_code)]
// Generado por zer desde igualdad_partes.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

pub(crate) trait ZrErrorTrait: 'static {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait>;
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait;
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait;
    fn errmsg(&self) -> String;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn ZrErrorTrait> {
    fn clone(&self) -> Self { self.__zr_clone_error() }
}
impl ZrErrorTrait for ::std::boxed::Box<dyn ZrErrorTrait> {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait> { ZrErrorTrait::__zr_clone_error(&**self) }
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait { &**self }
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait { &mut **self }
    fn errmsg(&self) -> String { ZrErrorTrait::errmsg(&**self) }
}
pub(crate) type ZrError = ::std::boxed::Box<dyn ZrErrorTrait>;
#[derive(Clone)]
struct ZrBasicError(String);
impl ZrErrorTrait for ZrBasicError {
    fn __zr_clone_error(&self) -> ZrError { ::std::boxed::Box::new(self.clone()) }
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait { self }
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait { self }
    fn errmsg(&self) -> String { self.0.clone() }
}
impl ::std::convert::From<String> for ZrError {
    fn from(message: String) -> Self { ::std::boxed::Box::new(ZrBasicError(message)) }
}
impl ::std::fmt::Display for dyn ZrErrorTrait {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { f.write_str(&self.errmsg()) }
}
impl ::std::fmt::Debug for dyn ZrErrorTrait {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { ::std::fmt::Display::fmt(self, f) }
}

mod zr_rt {
    pub(super) fn caught_error(payload: ::std::boxed::Box<dyn ::std::any::Any + Send>) -> super::ZrError {
        super::ZrError::from(message(payload.as_ref()))
    }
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

#[derive(Clone, PartialEq)]
pub(crate) enum __zr_union_1 {
    Case0(i32),
    Case1(String),
}

#[derive(PartialEq)]
#[derive(Clone)]
struct P {
    x: i32,
    nombre: String,
}

#[derive(PartialEq)]
#[derive(Clone)]
struct Q {
    p: P,
    xs: Vec<f64>,
    o: Option<String>,
}

#[derive(PartialEq)]
#[derive(Clone, Copy)]
struct Caja<T: ::std::clone::Clone + 'static> {
    v: T,
}

#[derive(Clone, Copy)]
struct Monto {
    c: i64,
}

#[derive(PartialEq)]
#[derive(Clone)]
struct Version {
    mayor: i32,
    nota: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Color {
    Rojo,
    Azul,
}
impl Color {
    fn __zr_values_1() -> &'static [Self; 2] {
        &[Self::Rojo, Self::Azul]
    }
    fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "Rojo" => (Some(Self::Rojo), None),
            "Azul" => (Some(Self::Azul), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Color")))),
        }
    }
}
impl ::std::fmt::Display for Color {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::Rojo => "Rojo",
            Self::Azul => "Azul",
        })
    }
}

impl Monto {
    fn __zr_eq(&self, otro: &Monto) -> bool {
        return self.c % 10i64 == otro.c % 10i64;
    }
}

impl Version {
    fn __zr_lt(&self, otra: &Version) -> bool {
        return self.mayor < otra.mayor;
    }
}

impl ::std::cmp::PartialEq for Monto {
    fn eq(&self, other: &Self) -> bool { self.__zr_eq(other) }
}

impl ::std::cmp::PartialOrd for Version {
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

fn iguales<T: ::std::clone::Clone + 'static + ::std::cmp::PartialEq>(a: &T, b: &T) -> bool {
    return { let __zr_tmp_4 = a; let __zr_tmp_5 = b; __zr_tmp_4 == __zr_tmp_5 };
}

fn opc(a: &Option<i32>, b: &Option<i32>) -> bool {
    return (match (::std::option::Option::as_ref(a), ::std::option::Option::as_ref(b)) { (Some(__zr_tmp_6), Some(__zr_tmp_7)) => __zr_tmp_6 == __zr_tmp_7, (None, None) => true, _ => false });
}

fn tres(a: &Option<i64>) -> bool {
    return (match (::std::option::Option::as_ref(a), Some(&(3i64))) { (Some(__zr_tmp_8), Some(__zr_tmp_9)) => __zr_tmp_8 == __zr_tmp_9, (None, None) => true, _ => false });
}

fn uni(a: &__zr_union_1, b: &__zr_union_1) -> bool {
    return (a == b);
}

fn prest(a: &P, b: &[P]) -> bool {
    return (a == &(b)[(0) as usize]);
}

fn txt(a: &Option<String>, b: &str) -> bool {
    return (match (::std::option::Option::as_ref(a), Some(b)) { (Some(__zr_tmp_10), Some(__zr_tmp_11)) => __zr_tmp_10 == __zr_tmp_11, (None, None) => true, _ => false });
}

fn fijo(a: [i32; 2], b: [i32; 2]) -> bool {
    return (&(a) != &(b));
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let a: Vec<i32> = vec![1, 2];
    let b: Vec<i32> = vec![1, 2];
    println!("{} {} {} {}", (&(a) == &(b)), (&(a) != &(b)), (&(a) == &(vec![1, 3])), (&(&(a))[..(1) as usize] == &(vec![1])));
    let ts: Vec<String> = vec![String::from("x"), String::from("y")];
    println!("{} {}", (&(ts) == &(vec![String::from("x"), String::from("y")])), (&(ts) != &(vec![String::from("x")])));
    let p: P = P { x: 1, nombre: String::from("a") };
    let q: P = P { x: 1, nombre: String::from("a") };
    println!("{} {}", (&p == &q), (&p == &(P { x: 2, nombre: String::from("a") })));
    println!("{} {}", (&(1, String::from("x")) == &(1, String::from("x"))), (&(1, String::from("x")) != &(1, String::from("y"))));
    let t: (i32, String) = (1, String::from("x"));
    let u: (i32, String) = (1, String::from("x"));
    println!("{}", (&t == &u));
    println!("{} {} {} {} {}", opc(&Some(1), &None), opc(&None, &None), opc(&Some(2), &Some(2)), tres(&Some(3i64)), tres(&None));
    println!("{} {} {}", uni(&(__zr_union_1::Case0(1)), &(__zr_union_1::Case1(String::from("a")))), uni(&(__zr_union_1::Case1(String::from("a"))), &(__zr_union_1::Case1(String::from("a")))), uni(&(__zr_union_1::Case0(1)), &(__zr_union_1::Case0(1))));
    println!("{} {} {}", prest(&p, &(vec![q.clone()])), txt(&Some(String::from("a")), "a"), txt(&None, "a"));
    println!("{}", fijo([1, 2], [1, 2]));
    let x: Q = Q { p: p.clone(), xs: vec![1.5], o: Some(String::from("z")) };
    let mut y: Q = x.clone();
    println!("{}", (&x == &y));
    { let __zr_tmp_12 = 2.0; let __zr_tmp_13 = &mut (y.xs); __zr_tmp_13.push(__zr_tmp_12);  };
    println!("{}", (&x == &y));
    println!("{}", (&(Caja::<i32> { v: 3 }) == &(Caja::<i32> { v: 3 })));
    let ms: Vec<Monto> = vec![Monto { c: 13i64 }];
    println!("{} {}", (&(ms) == &(vec![Monto { c: 23i64 }])), { let __zr_tmp_16 = &(ms); let mut __zr_tmp_14 = __zr_tmp_16.iter(); let __zr_tmp_17 = &(Monto { c: 3i64 }); let mut __zr_tmp_18 = false; while let Some(__zr_tmp_15) = ::std::iter::Iterator::next(&mut __zr_tmp_14) { if { let __zr_tmp_20 = &__zr_tmp_15; let __zr_tmp_21 = &__zr_tmp_17; __zr_tmp_20.__zr_eq(__zr_tmp_21) } { __zr_tmp_18 = true; break; } } __zr_tmp_18 });
    let ps: Vec<P> = vec![p.clone()];
    println!("{} {} {} {}", { let __zr_tmp_24 = &(ps); let mut __zr_tmp_22 = __zr_tmp_24.iter(); let __zr_tmp_25 = &q; let mut __zr_tmp_26 = false; while let Some(__zr_tmp_23) = ::std::iter::Iterator::next(&mut __zr_tmp_22) { if (__zr_tmp_23 == __zr_tmp_25) { __zr_tmp_26 = true; break; } } __zr_tmp_26 }, iguales::<P>(&(p), &(q)), iguales::<Vec<i32>>(&(a), &(b)), iguales::<Vec<Vec<i32>>>(&(vec![vec![1]]), &(vec![vec![2]])));
    println!("{}", (&(vec![Color::Rojo]) == &(vec![Color::Rojo])));
    let mut m: ::zrrt::collections::HashMap<String, P> = ::zrrt::collections::HashMap::<String, P>::new();
    (m).set(String::from("a"), p.clone());
    let mut __zr_found_10: bool = false;
    let guardado = (m).get::<str>("a").inspect(|_| __zr_found_10 = true);
    let _: Option<ZrError> = (if __zr_found_10 { None } else { Some(ZrError::from(String::from("la clave no está"))) });
    println!("{} {}", (match (guardado, Some(&p)) { (Some(__zr_tmp_28), Some(__zr_tmp_29)) => __zr_tmp_28 == __zr_tmp_29, (None, None) => true, _ => false }), (&(&p.nombre)[..] == &(((ts)[(0) as usize]).as_str())[..]));
    if (&(a) == &(b)) && (&p == &q) {
        println!("sí");
    }
    let v1: Version = Version { mayor: 1, nota: String::from("a") };
    let v2: Version = Version { mayor: 1, nota: String::from("b") };
    println!("{} {} {} {}", (&v1 == &v2), { let __zr_tmp_30 = &v1; let __zr_tmp_31 = &v2; __zr_tmp_30.__zr_lt(__zr_tmp_31) }, { let __zr_tmp_32 = &v1; let __zr_tmp_33 = &v2; !__zr_tmp_33.__zr_lt(__zr_tmp_32) }, { let __zr_tmp_36 = &(vec![v1.clone()]); let mut __zr_tmp_34 = __zr_tmp_36.iter(); let __zr_tmp_37 = &v2; let mut __zr_tmp_38 = false; while let Some(__zr_tmp_35) = ::std::iter::Iterator::next(&mut __zr_tmp_34) { if (__zr_tmp_35 == __zr_tmp_37) { __zr_tmp_38 = true; break; } } __zr_tmp_38 });
}
