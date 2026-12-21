#![forbid(unsafe_code)]
// Generado por zer desde enums_names.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

pub(crate) trait ZrErrorTrait: 'static {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait>;
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait;
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait;
    fn errmsg(&self) -> ::std::string::String;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn ZrErrorTrait> {
    fn clone(&self) -> Self { self.__zr_clone_error() }
}
impl ZrErrorTrait for ::std::boxed::Box<dyn ZrErrorTrait> {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait> { ZrErrorTrait::__zr_clone_error(&**self) }
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait { &**self }
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait { &mut **self }
    fn errmsg(&self) -> ::std::string::String { ZrErrorTrait::errmsg(&**self) }
}
pub(crate) type _ZrError = ::std::boxed::Box<dyn ZrErrorTrait>;
#[derive(Clone)]
struct ZrBasicError(::std::string::String);
impl ZrErrorTrait for ZrBasicError {
    fn __zr_clone_error(&self) -> _ZrError { ::std::boxed::Box::new(self.clone()) }
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait { self }
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait { self }
    fn errmsg(&self) -> ::std::string::String { self.0.clone() }
}
impl ::std::convert::From<::std::string::String> for _ZrError {
    fn from(message: ::std::string::String) -> Self { ::std::boxed::Box::new(ZrBasicError(message)) }
}
impl ::std::fmt::Display for dyn ZrErrorTrait {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { f.write_str(&self.errmsg()) }
}
impl ::std::fmt::Debug for dyn ZrErrorTrait {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { ::std::fmt::Display::fmt(self, f) }
}

mod zr_rt {
    pub(super) fn caught_error(payload: ::std::boxed::Box<dyn ::std::any::Any + Send>) -> super::_ZrError {
        super::_ZrError::from(message(payload.as_ref()))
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

#[derive(Clone, Copy)]
struct Caja {
    e: E,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum std {
    A,
}
impl std {
    fn __zr_values_1() -> &'static [Self; 1] {
        &[Self::A]
    }
    fn __zr_from_key_2(value: &str) -> (::std::option::Option<Self>, ::std::option::Option<_ZrError>) {
        match value {
            "A" => (::std::option::Option::Some(Self::A), ::std::option::Option::None),
            _ => (::std::option::Option::None, ::std::option::Option::Some(_ZrError::from(::std::string::String::from("key inválida para std")))),
        }
    }
}
impl ::std::fmt::Display for std {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::A => "A",
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Option {
    Some,
    None,
}
impl Option {
    fn __zr_values_5() -> &'static [Self; 2] {
        &[Self::Some, Self::None]
    }
    fn __zr_from_key_6(value: &str) -> (::std::option::Option<Self>, ::std::option::Option<_ZrError>) {
        match value {
            "Some" => (::std::option::Option::Some(Self::Some), ::std::option::Option::None),
            "None" => (::std::option::Option::Some(Self::None), ::std::option::Option::None),
            _ => (::std::option::Option::None, ::std::option::Option::Some(_ZrError::from(::std::string::String::from("key inválida para Option")))),
        }
    }
}
impl ::std::fmt::Display for Option {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::Some => "Some",
            Self::None => "None",
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Vec {
    A,
}
impl Vec {
    fn __zr_values_9() -> &'static [Self; 1] {
        &[Self::A]
    }
    fn __zr_from_key_10(value: &str) -> (::std::option::Option<Self>, ::std::option::Option<_ZrError>) {
        match value {
            "A" => (::std::option::Option::Some(Self::A), ::std::option::Option::None),
            _ => (::std::option::Option::None, ::std::option::Option::Some(_ZrError::from(::std::string::String::from("key inválida para Vec")))),
        }
    }
}
impl ::std::fmt::Display for Vec {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::A => "A",
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum ZrError {
    A,
}
impl ZrError {
    fn __zr_values_13() -> &'static [Self; 1] {
        &[Self::A]
    }
    fn __zr_from_key_14(value: &str) -> (::std::option::Option<Self>, ::std::option::Option<_ZrError>) {
        match value {
            "A" => (::std::option::Option::Some(Self::A), ::std::option::Option::None),
            _ => (::std::option::Option::None, ::std::option::Option::Some(_ZrError::from(::std::string::String::from("key inválida para ZrError")))),
        }
    }
}
impl ::std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::A => "A",
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum E {
    values,
    fromKey,
    A,
}
impl E {
    fn __zr_values_17() -> &'static [Self; 3] {
        &[Self::values, Self::fromKey, Self::A]
    }
    fn __zr_from_key_18(value: &str) -> (::std::option::Option<Self>, ::std::option::Option<_ZrError>) {
        match value {
            "values" => (::std::option::Option::Some(Self::values), ::std::option::Option::None),
            "fromKey" => (::std::option::Option::Some(Self::fromKey), ::std::option::Option::None),
            "A" => (::std::option::Option::Some(Self::A), ::std::option::Option::None),
            _ => (::std::option::Option::None, ::std::option::Option::Some(_ZrError::from(::std::string::String::from("key inválida para E")))),
        }
    }

    fn same(self) -> bool {
        return self == E::A;
    }

    fn copy(self) -> E {
        return self;
    }

    fn value(self) -> i32 {
        return ('__zr_blk_20: {
    match self {
        E::A => {
            break '__zr_blk_20 1;
        },
        _ => {
            break '__zr_blk_20 0;
        },
    }
});
    }
}
impl ::std::fmt::Display for E {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::values => "values",
            Self::fromKey => "fromKey",
            Self::A => "A",
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum String {
    as_str,
    Other,
}
impl String {
    fn __zr_data_21_table() -> &'static [&'static str; 2] {
        static DATA: [&'static str; 2] = [
            "a",
            "b",
        ];
        &DATA
    }
    fn __zr_data_21(self) -> ::std::string::String {
        (Self::__zr_data_21_table()[self as usize]).to_owned()
    }
    fn __zr_values_22() -> &'static [Self; 2] {
        &[Self::as_str, Self::Other]
    }
    fn __zr_from_key_23(value: &str) -> (::std::option::Option<Self>, ::std::option::Option<_ZrError>) {
        match value {
            "as_str" => (::std::option::Option::Some(Self::as_str), ::std::option::Option::None),
            "Other" => (::std::option::Option::Some(Self::Other), ::std::option::Option::None),
            _ => (::std::option::Option::None, ::std::option::Option::Some(_ZrError::from(::std::string::String::from("key inválida para String")))),
        }
    }
    fn __zr_from_value_24(value: &str) -> (::std::option::Option<Self>, ::std::option::Option<_ZrError>) {
        if value == Self::__zr_data_21_table()[0] { return (::std::option::Option::Some(Self::as_str), ::std::option::Option::None); }
        if value == Self::__zr_data_21_table()[1] { return (::std::option::Option::Some(Self::Other), ::std::option::Option::None); }
        (::std::option::Option::None, ::std::option::Option::Some(_ZrError::from(::std::string::String::from("valor inválido para String"))))
    }
    fn __zr_from_value_24_static(value: &&'static str) -> (::std::option::Option<Self>, ::std::option::Option<_ZrError>) {
        if (*value) == Self::__zr_data_21_table()[0] { return (::std::option::Option::Some(Self::as_str), ::std::option::Option::None); }
        if (*value) == Self::__zr_data_21_table()[1] { return (::std::option::Option::Some(Self::Other), ::std::option::Option::None); }
        (::std::option::Option::None, ::std::option::Option::Some(_ZrError::from(::std::string::String::from("valor inválido para String"))))
    }
}
impl ::std::fmt::Display for String {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::as_str => "as_str",
            Self::Other => "Other",
        })
    }
}

fn voidArrow() {
    println!("arrow");
}

fn f(p: bool) -> i32 {
    return ('__zr_blk_25: {
    match p {
        true => {
            '__zr_blk_26: loop {
                if p {
                    break '__zr_blk_25 3;
                }
                break '__zr_blk_26;
            }
            break '__zr_blk_25 4;
        },
        false => {
            break '__zr_blk_25 5;
        },
    }
});
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    println!("{} {} {} {}", std::A, Option::Some, Vec::A, ZrError::A);
    let (a, err) = E::__zr_from_key_18("A");
    if (err).is_some() {
        return;
    }
    println!("{} {} {} {}", (a).unwrap().same(), (a).unwrap().copy(), (a).unwrap().value(), ((E::__zr_values_17()).len()));
    let r#box: Caja = Caja { e: (a).unwrap() };
    let box2: Caja = r#box.clone();
    println!("{} {}", r#box.e, box2.e);
    println!("{} {}", f(true), f(false));
    let mut s: ::std::string::String = ::std::string::String::from("a");
    match s.as_str() {
        "a" => {
            s = ::std::string::String::from("b");
        },
        _ => {
        },
    }
    println!("{}", s);
    let (stringCase, stringErr) = String::__zr_from_value_24("a");
    if (stringErr).is_some() {
        return;
    }
    println!("{} {}", (stringCase).unwrap(), String::__zr_data_21_table()[((stringCase).unwrap()) as usize]);
    let all: ::std::vec::Vec<E> = (if true { E::__zr_values_17().to_vec() } else { E::__zr_values_17().to_vec() });
    println!("{}", ((all).len()));
    match true {
        true => {
            voidArrow();
        },
        false => {
            println!("wrong");
        },
    }
    let count: usize = ((('__zr_blk_27: {
    match true {
        true => {
            break '__zr_blk_27 vec![E::A];
        },
        false => {
            break '__zr_blk_27 vec![E::values];
        },
    }
})).len());
    println!("{}", count);
    '__zr_blk_28: for i in 0..2 {
        let x: i32 = ('__zr_blk_29: {
    match i {
        0 => {
            continue '__zr_blk_28;
        },
        _ => {
            break '__zr_blk_29 7;
        },
    }
});
        println!("{}", x);
    }
    'outer: loop {
        let x2: i32 = ('__zr_blk_30: {
    match true {
        true => {
            break 'outer;
        },
        false => {
            break '__zr_blk_30 9;
        },
    }
});
        println!("{}", x2);
    }
}
