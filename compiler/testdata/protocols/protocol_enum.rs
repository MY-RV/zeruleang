#![forbid(unsafe_code)]
// Generado por zer desde protocol_enum.zr. No editar.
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

#[derive(Clone, Copy, Debug)]
#[repr(u8)]
enum Level {
    Low,
    High,
}
impl Level {
    fn __zr_data_0_table() -> &'static [i32; 2] {
        static DATA: [i32; 2] = [
            0,
            1,
        ];
        &DATA
    }
    fn __zr_data_0(self) -> i32 {
        Self::__zr_data_0_table()[self as usize]
    }
    fn __zr_values_1() -> &'static [Self; 2] {
        &[Self::Low, Self::High]
    }
    fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "Low" => (Some(Self::Low), None),
            "High" => (Some(Self::High), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Level")))),
        }
    }
    fn __zr_from_value_3(value: i32) -> (Option<Self>, Option<ZrError>) {
        if value == Self::__zr_data_0_table()[0] { return (Some(Self::Low), None); }
        if value == Self::__zr_data_0_table()[1] { return (Some(Self::High), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Level"))))
    }
    fn __zr_from_value_3_static(value: &i32) -> (Option<Self>, Option<ZrError>) {
        if (*value) == Self::__zr_data_0_table()[0] { return (Some(Self::Low), None); }
        if (*value) == Self::__zr_data_0_table()[1] { return (Some(Self::High), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Level"))))
    }

    fn __zr_string(self) -> String {
        return if { let __zr_tmp_4 = &self; let __zr_tmp_5 = &Level::High; __zr_tmp_4.__zr_eq(*__zr_tmp_5) } { String::from("alto") } else { String::from("bajo") };
    }

    fn __zr_eq(self, other: Level) -> bool {
        return Level::__zr_data_0_table()[(self) as usize] == Level::__zr_data_0_table()[(other) as usize];
    }

    fn __zr_lt(self, other: Level) -> bool {
        return Level::__zr_data_0_table()[(self) as usize] < Level::__zr_data_0_table()[(other) as usize];
    }

    fn __zr_add(self, other: Level) -> Level {
        return other;
    }
}

impl ::std::fmt::Display for Level {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { write!(f, "{}", self.__zr_string()) }
}

impl ::std::cmp::PartialEq for Level {
    fn eq(&self, other: &Self) -> bool { self.__zr_eq(*other) }
}

impl ::std::cmp::PartialOrd for Level {
    fn partial_cmp(&self, other: &Self) -> ::std::option::Option<::std::cmp::Ordering> {
        if self.__zr_lt(*other) { ::std::option::Option::Some(::std::cmp::Ordering::Less) }
        else if other.__zr_lt(*self) { ::std::option::Option::Some(::std::cmp::Ordering::Greater) }
        else { ::std::option::Option::Some(::std::cmp::Ordering::Equal) }
    }
    fn lt(&self, other: &Self) -> bool { self.__zr_lt(*other) }
    fn gt(&self, other: &Self) -> bool { other.__zr_lt(*self) }
    fn le(&self, other: &Self) -> bool { !other.__zr_lt(*self) }
    fn ge(&self, other: &Self) -> bool { !self.__zr_lt(*other) }
}

impl ::std::ops::Add<Level> for Level {
    type Output = Level;
    fn add(self, mut other: Level) -> Self::Output { self.__zr_add(other) }
}

fn max<'zr, T: ::std::clone::Clone + 'static + ::std::cmp::PartialOrd>(a: &'zr T, b: &'zr T) -> &'zr T {
    return if { let __zr_tmp_6 = &a; let __zr_tmp_7 = &b; __zr_tmp_7 < __zr_tmp_6 } { a } else { b };
}

fn main() {
    let a: Level = Level::Low;
    let b: Level = Level::High;
    println!("{}/{}/{}", a, b, { let __zr_tmp_8 = &a; let __zr_tmp_9 = &b; __zr_tmp_8.__zr_eq(*__zr_tmp_9) });
    println!("{}", { let __zr_tmp_10 = &a; let __zr_tmp_11 = &b; __zr_tmp_10.__zr_add(*__zr_tmp_11) });
    println!("{}", (*(max::<Level>(&(a), &(b)))));
}
