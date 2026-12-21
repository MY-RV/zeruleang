#![forbid(unsafe_code)]
// Generado por zer desde audit13_suffix_enum.zr. No editar.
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Grande {
    A,
    B,
}
impl Grande {
    fn __zr_data_0_table() -> &'static [i64; 2] {
        static DATA: [i64; 2] = [
            1i64,
            3000000000i64,
        ];
        &DATA
    }
    fn __zr_data_0(self) -> i64 {
        Self::__zr_data_0_table()[self as usize]
    }
    fn __zr_values_1() -> &'static [Self; 2] {
        &[Self::A, Self::B]
    }
    fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "A" => (Some(Self::A), None),
            "B" => (Some(Self::B), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Grande")))),
        }
    }
    fn __zr_from_value_3(value: i64) -> (Option<Self>, Option<ZrError>) {
        if value == Self::__zr_data_0_table()[0] { return (Some(Self::A), None); }
        if value == Self::__zr_data_0_table()[1] { return (Some(Self::B), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Grande"))))
    }
    fn __zr_from_value_3_static(value: &i64) -> (Option<Self>, Option<ZrError>) {
        if (*value) == Self::__zr_data_0_table()[0] { return (Some(Self::A), None); }
        if (*value) == Self::__zr_data_0_table()[1] { return (Some(Self::B), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Grande"))))
    }
}
impl ::std::fmt::Display for Grande {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::A => "A",
            Self::B => "B",
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Orden {
    A,
    B,
}
impl Orden {
    fn __zr_data_4_table() -> &'static [i64; 2] {
        static DATA: [i64; 2] = [
            -2i64,
            3000000000i64,
        ];
        &DATA
    }
    fn __zr_data_4(self) -> i64 {
        Self::__zr_data_4_table()[self as usize]
    }
    fn __zr_values_5() -> &'static [Self; 2] {
        &[Self::A, Self::B]
    }
    fn __zr_from_key_6(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "A" => (Some(Self::A), None),
            "B" => (Some(Self::B), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Orden")))),
        }
    }
    fn __zr_from_value_7(value: i64) -> (Option<Self>, Option<ZrError>) {
        if value == Self::__zr_data_4_table()[0] { return (Some(Self::A), None); }
        if value == Self::__zr_data_4_table()[1] { return (Some(Self::B), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Orden"))))
    }
    fn __zr_from_value_7_static(value: &i64) -> (Option<Self>, Option<ZrError>) {
        if (*value) == Self::__zr_data_4_table()[0] { return (Some(Self::A), None); }
        if (*value) == Self::__zr_data_4_table()[1] { return (Some(Self::B), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Orden"))))
    }
}
impl ::std::fmt::Display for Orden {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::A => "A",
            Self::B => "B",
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Decimal {
    A,
    B,
}
impl Decimal {
    fn __zr_data_8_table() -> &'static [f64; 2] {
        static DATA: [f64; 2] = [
            1f64,
            1.5,
        ];
        &DATA
    }
    fn __zr_data_8(self) -> f64 {
        Self::__zr_data_8_table()[self as usize]
    }
    fn __zr_values_9() -> &'static [Self; 2] {
        &[Self::A, Self::B]
    }
    fn __zr_from_key_10(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "A" => (Some(Self::A), None),
            "B" => (Some(Self::B), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Decimal")))),
        }
    }
    fn __zr_from_value_11(value: f64) -> (Option<Self>, Option<ZrError>) {
        if value == Self::__zr_data_8_table()[0] { return (Some(Self::A), None); }
        if value == Self::__zr_data_8_table()[1] { return (Some(Self::B), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Decimal"))))
    }
    fn __zr_from_value_11_static(value: &f64) -> (Option<Self>, Option<ZrError>) {
        if (*value) == Self::__zr_data_8_table()[0] { return (Some(Self::A), None); }
        if (*value) == Self::__zr_data_8_table()[1] { return (Some(Self::B), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Decimal"))))
    }
}
impl ::std::fmt::Display for Decimal {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::A => "A",
            Self::B => "B",
        })
    }
}

fn main() {
    let b: u8 = 65u8;
    println!("{} {} {} {} {} {}", b, Grande::__zr_data_0_table()[(Grande::A) as usize], Grande::__zr_data_0_table()[(Grande::B) as usize], Orden::__zr_data_4_table()[(Orden::A) as usize], Orden::__zr_data_4_table()[(Orden::B) as usize], Decimal::__zr_data_8_table()[(Decimal::B) as usize]);
}
