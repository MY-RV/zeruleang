#![forbid(unsafe_code)]
// Generado por zer desde protocol_enum_dispose.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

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
            _ => (None, Some(ZrError::from(String::from("key inválida para E")))),
        }
    }
    fn __zr_from_value_3(value: i32) -> (Option<Self>, Option<ZrError>) {
        if value == Self::__zr_data_0_table()[0] { return (Some(Self::A), None); }
        if value == Self::__zr_data_0_table()[1] { return (Some(Self::B), None); }
        (None, Some(ZrError::from(String::from("valor inválido para E"))))
    }
    fn __zr_from_value_3_static(value: &i32) -> (Option<Self>, Option<ZrError>) {
        if (*value) == Self::__zr_data_0_table()[0] { return (Some(Self::A), None); }
        if (*value) == Self::__zr_data_0_table()[1] { return (Some(Self::B), None); }
        (None, Some(ZrError::from(String::from("valor inválido para E"))))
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
