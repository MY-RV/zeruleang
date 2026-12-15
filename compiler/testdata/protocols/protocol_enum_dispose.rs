#![forbid(unsafe_code)]
// Generado por zer desde protocol_enum_dispose.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Debug)]
struct ZrError { msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

#[derive(Clone)]
struct Owner {
    value: E,
}

#[derive(Clone, PartialEq, Eq, Debug)]
#[repr(u8)]
enum E {
    A,
    B,
}
impl E {
    fn __zr_data_0_table() -> &'static [i32; 2] {
        static DATA: [i32; 2] = [
            1,
            2,
        ];
        &DATA
    }
    fn __zr_data_0_ordinal(&self) -> usize {
        match self {
            Self::A => 0,
            Self::B => 1,
        }
    }
    fn __zr_data_0(&self) -> i32 {
        Self::__zr_data_0_table()[self.__zr_data_0_ordinal()]
    }
    fn __zr_values_1() -> &'static [Self; 2] {
        static VALUES: [E; 2] = [E::A, E::B];
        &VALUES
    }
    fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "A" => (Some(Self::A), None),
            "B" => (Some(Self::B), None),
            _ => (None, Some(ZrError { msg: String::from("key inválida para E") })),
        }
    }
    fn __zr_from_value_3(value: i32) -> (Option<Self>, Option<ZrError>) {
        if value == Self::__zr_data_0_table()[0] { return (Some(Self::A), None); }
        if value == Self::__zr_data_0_table()[1] { return (Some(Self::B), None); }
        (None, Some(ZrError { msg: String::from("valor inválido para E") }))
    }
    fn __zr_from_value_3_static(value: &i32) -> (Option<Self>, Option<ZrError>) {
        if (*value) == Self::__zr_data_0_table()[0] { return (Some(Self::A), None); }
        if (*value) == Self::__zr_data_0_table()[1] { return (Some(Self::B), None); }
        (None, Some(ZrError { msg: String::from("valor inválido para E") }))
    }

    fn __zr_dispose(&self) {
        println!("close {}", self);
    }
}
impl ::std::fmt::Display for E {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::A => "A",
            Self::B => "B",
        })
    }
}

impl ::std::ops::Drop for E {
    fn drop(&mut self) { self.__zr_dispose(); }
}

fn main() {
    let a: Owner = Owner { value: E::A };
    let b: E = E::B;
    println!("{} {}", E::__zr_data_0_table()[(a.value).__zr_data_0_ordinal()], E::__zr_data_0_table()[(b).__zr_data_0_ordinal()]);
}
