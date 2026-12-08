// Generado por zer desde enums_names.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Debug)]
struct _ZrError { msg: ::std::string::String }
impl ::std::fmt::Display for _ZrError {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

#[derive(Clone, Copy)]
struct Box {
    e: E,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum std {
    A,
}
impl std {
    fn __zr_tuple_1() -> &'static [Self; 1] {
        &[Self::A]
    }
    fn __zr_tuple_2(value: &str) -> (::std::option::Option<Self>, ::std::option::Option<_ZrError>) {
        match value {
            "A" => (::std::option::Option::Some(Self::A), ::std::option::Option::None),
            _ => (::std::option::Option::None, ::std::option::Option::Some(_ZrError { msg: ::std::string::String::from("key inválida para std") })),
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
enum Option {
    Some,
    None,
}
impl Option {
    fn __zr_tuple_5() -> &'static [Self; 2] {
        &[Self::Some, Self::None]
    }
    fn __zr_tuple_6(value: &str) -> (::std::option::Option<Self>, ::std::option::Option<_ZrError>) {
        match value {
            "Some" => (::std::option::Option::Some(Self::Some), ::std::option::Option::None),
            "None" => (::std::option::Option::Some(Self::None), ::std::option::Option::None),
            _ => (::std::option::Option::None, ::std::option::Option::Some(_ZrError { msg: ::std::string::String::from("key inválida para Option") })),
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
enum Vec {
    A,
}
impl Vec {
    fn __zr_tuple_9() -> &'static [Self; 1] {
        &[Self::A]
    }
    fn __zr_tuple_10(value: &str) -> (::std::option::Option<Self>, ::std::option::Option<_ZrError>) {
        match value {
            "A" => (::std::option::Option::Some(Self::A), ::std::option::Option::None),
            _ => (::std::option::Option::None, ::std::option::Option::Some(_ZrError { msg: ::std::string::String::from("key inválida para Vec") })),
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
enum ZrError {
    A,
}
impl ZrError {
    fn __zr_tuple_13() -> &'static [Self; 1] {
        &[Self::A]
    }
    fn __zr_tuple_14(value: &str) -> (::std::option::Option<Self>, ::std::option::Option<_ZrError>) {
        match value {
            "A" => (::std::option::Option::Some(Self::A), ::std::option::Option::None),
            _ => (::std::option::Option::None, ::std::option::Option::Some(_ZrError { msg: ::std::string::String::from("key inválida para ZrError") })),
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
enum E {
    values,
    fromKey,
    A,
}
impl E {
    fn __zr_tuple_17() -> &'static [Self; 3] {
        &[Self::values, Self::fromKey, Self::A]
    }
    fn __zr_tuple_18(value: &str) -> (::std::option::Option<Self>, ::std::option::Option<_ZrError>) {
        match value {
            "values" => (::std::option::Option::Some(Self::values), ::std::option::Option::None),
            "fromKey" => (::std::option::Option::Some(Self::fromKey), ::std::option::Option::None),
            "A" => (::std::option::Option::Some(Self::A), ::std::option::Option::None),
            _ => (::std::option::Option::None, ::std::option::Option::Some(_ZrError { msg: ::std::string::String::from("key inválida para E") })),
        }
    }

    fn same(self) -> bool {
        return self == E::A;
    }

    fn copy(self) -> E {
        return self;
    }

    fn value(self) -> i32 {
        return ('__zr_switch_9: {
    match self {
        E::A => {
            break '__zr_switch_9 1;
        },
        _ => {
            break '__zr_switch_9 0;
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
enum String {
    as_str,
    Other,
}
impl String {
    fn __zr_tuple_20(self) -> ::std::string::String {
        match self {
            Self::as_str => ::std::string::String::from("a"),
            Self::Other => ::std::string::String::from("b"),
        }
    }
    fn __zr_tuple_21() -> &'static [Self; 2] {
        &[Self::as_str, Self::Other]
    }
    fn __zr_tuple_22(value: &str) -> (::std::option::Option<Self>, ::std::option::Option<_ZrError>) {
        match value {
            "as_str" => (::std::option::Option::Some(Self::as_str), ::std::option::Option::None),
            "Other" => (::std::option::Option::Some(Self::Other), ::std::option::Option::None),
            _ => (::std::option::Option::None, ::std::option::Option::Some(_ZrError { msg: ::std::string::String::from("key inválida para String") })),
        }
    }
    fn __zr_tuple_23(value: &str) -> (::std::option::Option<Self>, ::std::option::Option<_ZrError>) {
        if value == "a" { return (::std::option::Option::Some(Self::as_str), ::std::option::Option::None); }
        if value == "b" { return (::std::option::Option::Some(Self::Other), ::std::option::Option::None); }
        (::std::option::Option::None, ::std::option::Option::Some(_ZrError { msg: ::std::string::String::from("valor inválido para String") }))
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
    return ('__zr_switch_1: {
    match p {
        true => {
            '__zr_tuple_24: loop {
                if p {
                    break '__zr_switch_1 3;
                }
                break '__zr_tuple_24;
            }
            break '__zr_switch_1 4;
        },
        false => {
            break '__zr_switch_1 5;
        },
    }
});
}

fn main() {
    println!("{} {} {} {}", std::A, Option::Some, Vec::A, ZrError::A);
    let (a, err) = E::__zr_tuple_18("A");
    if (err).is_some() {
        return;
    }
    println!("{} {} {} {}", (a).unwrap().same(), (a).unwrap().copy(), (a).unwrap().value(), ((E::__zr_tuple_17()).len() as i32));
    let r#box: Box = Box { e: (a).unwrap() };
    let box2: Box = r#box;
    println!("{} {}", r#box.e, box2.e);
    println!("{} {}", f(true), f(false));
    let mut s: ::std::string::String = ::std::string::String::from("a");
    match s.as_str() {
        "a" => {
            s = ::std::string::String::from("b");
        },
        _ => {},
    }
    println!("{}", s);
    let (stringCase, stringErr) = String::__zr_tuple_23("a");
    if (stringErr).is_some() {
        return;
    }
    println!("{} {}", (stringCase).unwrap(), (stringCase).unwrap().__zr_tuple_20());
    let all: ::std::vec::Vec<E> = (if true { E::__zr_tuple_17().to_vec() } else { E::__zr_tuple_17().to_vec() });
    println!("{}", ((all).len() as i32));
    match true {
        true => {
            voidArrow();
        },
        false => {
            println!("wrong");
        },
    }
    let count: i32 = ((('__zr_switch_4: {
    match true {
        true => {
            break '__zr_switch_4 vec![E::A];
        },
        false => {
            break '__zr_switch_4 vec![E::values];
        },
    }
})).len() as i32);
    println!("{}", count);
    '__zr_loop_6: for i in 0..2 {
        let x: i32 = ('__zr_switch_5: {
    match i {
        0 => {
            continue '__zr_loop_6;
        },
        _ => {
            break '__zr_switch_5 7;
        },
    }
});
        println!("{}", x);
    }
    '__zr_loop_8: loop {
        let x2: i32 = ('__zr_switch_7: {
    match true {
        true => {
            break '__zr_loop_8;
        },
        false => {
            break '__zr_switch_7 9;
        },
    }
});
        println!("{}", x2);
    }
}
