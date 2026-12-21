#![forbid(unsafe_code)]
// Generado por zer desde v0_s13_table.zr. No editar.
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

#[derive(Clone)]
struct __zr_Grade_data {
    points: i32,
    title: String,
}

#[derive(Clone, Copy)]
struct __zr_Wide_data {
    n0: i32,
    n1: i32,
    n2: i32,
    n3: i32,
    n4: i32,
    n5: i32,
    n6: i32,
    n7: i32,
    n8: i32,
    n9: i32,
    n10: i32,
    n11: i32,
    n12: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Code {
    Ok,
    NotFound,
}
impl Code {
    fn __zr_data_0_table() -> &'static [i32; 2] {
        static DATA: [i32; 2] = [
            200,
            404,
        ];
        &DATA
    }
    fn __zr_data_0(self) -> i32 {
        Self::__zr_data_0_table()[self as usize]
    }
    fn __zr_values_1() -> &'static [Self; 2] {
        &[Self::Ok, Self::NotFound]
    }
    fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "Ok" => (Some(Self::Ok), None),
            "NotFound" => (Some(Self::NotFound), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Code")))),
        }
    }
    fn __zr_from_value_3(value: i32) -> (Option<Self>, Option<ZrError>) {
        if value == Self::__zr_data_0_table()[0] { return (Some(Self::Ok), None); }
        if value == Self::__zr_data_0_table()[1] { return (Some(Self::NotFound), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Code"))))
    }
    fn __zr_from_value_3_static(value: &i32) -> (Option<Self>, Option<ZrError>) {
        if (*value) == Self::__zr_data_0_table()[0] { return (Some(Self::Ok), None); }
        if (*value) == Self::__zr_data_0_table()[1] { return (Some(Self::NotFound), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Code"))))
    }
}
impl ::std::fmt::Display for Code {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::Ok => "Ok",
            Self::NotFound => "NotFound",
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Grade {
    A,
    F,
}
impl Grade {
    fn __zr_data_4_table() -> &'static [(i32, &'static str); 2] {
        static DATA: [(i32, &'static str); 2] = [
            (4, "alto"),
            (0, "bajo"),
        ];
        &DATA
    }
    fn __zr_data_4(self) -> __zr_Grade_data {
        __zr_Grade_data { points: (Self::__zr_data_4_table()[self as usize]).0, title: ((Self::__zr_data_4_table()[self as usize]).1).to_owned() }
    }
    fn __zr_values_5() -> &'static [Self; 2] {
        &[Self::A, Self::F]
    }
    fn __zr_from_key_6(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "A" => (Some(Self::A), None),
            "F" => (Some(Self::F), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Grade")))),
        }
    }
    fn __zr_from_value_7(value: &__zr_Grade_data) -> (Option<Self>, Option<ZrError>) {
        if value.points == (Self::__zr_data_4_table()[0]).0 && value.title == (Self::__zr_data_4_table()[0]).1 { return (Some(Self::A), None); }
        if value.points == (Self::__zr_data_4_table()[1]).0 && value.title == (Self::__zr_data_4_table()[1]).1 { return (Some(Self::F), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Grade"))))
    }
    fn __zr_from_value_7_static(value: &(i32, &'static str)) -> (Option<Self>, Option<ZrError>) {
        if ((*value)).0 == (Self::__zr_data_4_table()[0]).0 && ((*value)).1 == (Self::__zr_data_4_table()[0]).1 { return (Some(Self::A), None); }
        if ((*value)).0 == (Self::__zr_data_4_table()[1]).0 && ((*value)).1 == (Self::__zr_data_4_table()[1]).1 { return (Some(Self::F), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Grade"))))
    }

    fn passing(self) -> bool {
        return (Grade::__zr_data_4_table()[(self) as usize]).0 > 0;
    }
}
impl ::std::fmt::Display for Grade {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::A => "A",
            Self::F => "F",
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Word {
    Hello,
    Bye,
}
impl Word {
    fn __zr_data_8_table() -> &'static [&'static str; 2] {
        static DATA: [&'static str; 2] = [
            "hola",
            "adiós",
        ];
        &DATA
    }
    fn __zr_data_8(self) -> String {
        (Self::__zr_data_8_table()[self as usize]).to_owned()
    }
    fn __zr_values_9() -> &'static [Self; 2] {
        &[Self::Hello, Self::Bye]
    }
    fn __zr_from_key_10(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "Hello" => (Some(Self::Hello), None),
            "Bye" => (Some(Self::Bye), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Word")))),
        }
    }
    fn __zr_from_value_11(value: &str) -> (Option<Self>, Option<ZrError>) {
        if value == Self::__zr_data_8_table()[0] { return (Some(Self::Hello), None); }
        if value == Self::__zr_data_8_table()[1] { return (Some(Self::Bye), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Word"))))
    }
    fn __zr_from_value_11_static(value: &&'static str) -> (Option<Self>, Option<ZrError>) {
        if (*value) == Self::__zr_data_8_table()[0] { return (Some(Self::Hello), None); }
        if (*value) == Self::__zr_data_8_table()[1] { return (Some(Self::Bye), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Word"))))
    }
}
impl ::std::fmt::Display for Word {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::Hello => "Hello",
            Self::Bye => "Bye",
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Wide {
    A,
}
impl Wide {
    fn __zr_data_12_table() -> &'static [(i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32); 1] {
        static DATA: [(i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32); 1] = [
            (0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12),
        ];
        &DATA
    }
    fn __zr_data_12(self) -> __zr_Wide_data {
        __zr_Wide_data { n0: (Self::__zr_data_12_table()[self as usize]).0, n1: (Self::__zr_data_12_table()[self as usize]).1, n2: (Self::__zr_data_12_table()[self as usize]).2, n3: (Self::__zr_data_12_table()[self as usize]).3, n4: (Self::__zr_data_12_table()[self as usize]).4, n5: (Self::__zr_data_12_table()[self as usize]).5, n6: (Self::__zr_data_12_table()[self as usize]).6, n7: (Self::__zr_data_12_table()[self as usize]).7, n8: (Self::__zr_data_12_table()[self as usize]).8, n9: (Self::__zr_data_12_table()[self as usize]).9, n10: (Self::__zr_data_12_table()[self as usize]).10, n11: (Self::__zr_data_12_table()[self as usize]).11, n12: (Self::__zr_data_12_table()[self as usize]).12 }
    }
    fn __zr_values_13() -> &'static [Self; 1] {
        &[Self::A]
    }
    fn __zr_from_key_14(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "A" => (Some(Self::A), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Wide")))),
        }
    }
    fn __zr_from_value_15(value: &__zr_Wide_data) -> (Option<Self>, Option<ZrError>) {
        if value.n0 == (Self::__zr_data_12_table()[0]).0 && value.n1 == (Self::__zr_data_12_table()[0]).1 && value.n2 == (Self::__zr_data_12_table()[0]).2 && value.n3 == (Self::__zr_data_12_table()[0]).3 && value.n4 == (Self::__zr_data_12_table()[0]).4 && value.n5 == (Self::__zr_data_12_table()[0]).5 && value.n6 == (Self::__zr_data_12_table()[0]).6 && value.n7 == (Self::__zr_data_12_table()[0]).7 && value.n8 == (Self::__zr_data_12_table()[0]).8 && value.n9 == (Self::__zr_data_12_table()[0]).9 && value.n10 == (Self::__zr_data_12_table()[0]).10 && value.n11 == (Self::__zr_data_12_table()[0]).11 && value.n12 == (Self::__zr_data_12_table()[0]).12 { return (Some(Self::A), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Wide"))))
    }
    fn __zr_from_value_15_static(value: &(i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32)) -> (Option<Self>, Option<ZrError>) {
        if ((*value)).0 == (Self::__zr_data_12_table()[0]).0 && ((*value)).1 == (Self::__zr_data_12_table()[0]).1 && ((*value)).2 == (Self::__zr_data_12_table()[0]).2 && ((*value)).3 == (Self::__zr_data_12_table()[0]).3 && ((*value)).4 == (Self::__zr_data_12_table()[0]).4 && ((*value)).5 == (Self::__zr_data_12_table()[0]).5 && ((*value)).6 == (Self::__zr_data_12_table()[0]).6 && ((*value)).7 == (Self::__zr_data_12_table()[0]).7 && ((*value)).8 == (Self::__zr_data_12_table()[0]).8 && ((*value)).9 == (Self::__zr_data_12_table()[0]).9 && ((*value)).10 == (Self::__zr_data_12_table()[0]).10 && ((*value)).11 == (Self::__zr_data_12_table()[0]).11 && ((*value)).12 == (Self::__zr_data_12_table()[0]).12 { return (Some(Self::A), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Wide"))))
    }
}
impl ::std::fmt::Display for Wide {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::A => "A",
        })
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    println!("{} {}", Code::Ok, Code::__zr_data_0_table()[(Code::Ok) as usize]);
    println!("{}", (Wide::__zr_data_12_table()[(Wide::A) as usize]).12);
    for g in (Grade::__zr_values_5()).iter() {
        println!("{}:{}:{}:{}", (*g), (Grade::__zr_data_4_table()[((*g)) as usize]).0, (Grade::__zr_data_4_table()[((*g)) as usize]).1, (*g).passing());
    }
    for g in (Grade::__zr_values_5()).iter() {
        print!("{}", (*g));
    }
    println!();
    let (key, keyErr) = Code::__zr_from_key_2("NotFound");
    if !(keyErr).is_some() {
        println!("{}:{}", (key).unwrap(), Code::__zr_data_0_table()[((key).unwrap()) as usize]);
    }
    let (value, valueErr) = Code::__zr_from_value_3(200);
    if !(valueErr).is_some() {
        println!("{}:{}", (value).unwrap(), Code::__zr_data_0_table()[((value).unwrap()) as usize]);
    }
    let (grade, gradeErr) = Grade::__zr_from_value_7_static(&(Grade::__zr_data_4_table()[(Grade::F) as usize]));
    if !(gradeErr).is_some() {
        println!("{}", (grade).unwrap());
    }
    let (word, wordErr) = Word::__zr_from_value_11("hola");
    if !(wordErr).is_some() {
        println!("{}:{}", (word).unwrap(), Word::__zr_data_8_table()[((word).unwrap()) as usize]);
    }
    let (missing, missingErr) = Word::__zr_from_value_11("absent");
    println!("{} {}", !(missing).is_some(), (missingErr).is_some());
}
