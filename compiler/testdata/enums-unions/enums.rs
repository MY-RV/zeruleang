#![forbid(unsafe_code)]
// Generado por zer desde enums.zr. No editar.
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Color {
    Red,
    Green,
}
impl Color {
    fn __zr_values_1() -> &'static [Self; 2] {
        &[Self::Red, Self::Green]
    }
    fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "Red" => (Some(Self::Red), None),
            "Green" => (Some(Self::Green), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Color")))),
        }
    }
}
impl ::std::fmt::Display for Color {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::Red => "Red",
            Self::Green => "Green",
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Code {
    Ok,
    NotFound,
}
impl Code {
    fn __zr_data_4_table() -> &'static [i32; 2] {
        static DATA: [i32; 2] = [
            200,
            404,
        ];
        &DATA
    }
    fn __zr_data_4(self) -> i32 {
        Self::__zr_data_4_table()[self as usize]
    }
    fn __zr_values_5() -> &'static [Self; 2] {
        &[Self::Ok, Self::NotFound]
    }
    fn __zr_from_key_6(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "Ok" => (Some(Self::Ok), None),
            "NotFound" => (Some(Self::NotFound), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Code")))),
        }
    }
    fn __zr_from_value_7(value: i32) -> (Option<Self>, Option<ZrError>) {
        if value == Self::__zr_data_4_table()[0] { return (Some(Self::Ok), None); }
        if value == Self::__zr_data_4_table()[1] { return (Some(Self::NotFound), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Code"))))
    }
    fn __zr_from_value_7_static(value: &i32) -> (Option<Self>, Option<ZrError>) {
        if (*value) == Self::__zr_data_4_table()[0] { return (Some(Self::Ok), None); }
        if (*value) == Self::__zr_data_4_table()[1] { return (Some(Self::NotFound), None); }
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
enum Greeting {
    Hi,
    Bye,
}
impl Greeting {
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
        &[Self::Hi, Self::Bye]
    }
    fn __zr_from_key_10(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "Hi" => (Some(Self::Hi), None),
            "Bye" => (Some(Self::Bye), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Greeting")))),
        }
    }
    fn __zr_from_value_11(value: &str) -> (Option<Self>, Option<ZrError>) {
        if value == Self::__zr_data_8_table()[0] { return (Some(Self::Hi), None); }
        if value == Self::__zr_data_8_table()[1] { return (Some(Self::Bye), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Greeting"))))
    }
    fn __zr_from_value_11_static(value: &&'static str) -> (Option<Self>, Option<ZrError>) {
        if (*value) == Self::__zr_data_8_table()[0] { return (Some(Self::Hi), None); }
        if (*value) == Self::__zr_data_8_table()[1] { return (Some(Self::Bye), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Greeting"))))
    }
}
impl ::std::fmt::Display for Greeting {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::Hi => "Hi",
            Self::Bye => "Bye",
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
    fn __zr_data_12_table() -> &'static [(i32, &'static str); 2] {
        static DATA: [(i32, &'static str); 2] = [
            (4, "alto"),
            (0, "bajo"),
        ];
        &DATA
    }
    fn __zr_data_12(self) -> __zr_Grade_data {
        __zr_Grade_data { points: (Self::__zr_data_12_table()[self as usize]).0, title: ((Self::__zr_data_12_table()[self as usize]).1).to_owned() }
    }
    fn __zr_values_13() -> &'static [Self; 2] {
        &[Self::A, Self::F]
    }
    fn __zr_from_key_14(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "A" => (Some(Self::A), None),
            "F" => (Some(Self::F), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Grade")))),
        }
    }
    fn __zr_from_value_15(value: &__zr_Grade_data) -> (Option<Self>, Option<ZrError>) {
        if value.points == (Self::__zr_data_12_table()[0]).0 && value.title == (Self::__zr_data_12_table()[0]).1 { return (Some(Self::A), None); }
        if value.points == (Self::__zr_data_12_table()[1]).0 && value.title == (Self::__zr_data_12_table()[1]).1 { return (Some(Self::F), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Grade"))))
    }
    fn __zr_from_value_15_static(value: &(i32, &'static str)) -> (Option<Self>, Option<ZrError>) {
        if ((*value)).0 == (Self::__zr_data_12_table()[0]).0 && ((*value)).1 == (Self::__zr_data_12_table()[0]).1 { return (Some(Self::A), None); }
        if ((*value)).0 == (Self::__zr_data_12_table()[1]).0 && ((*value)).1 == (Self::__zr_data_12_table()[1]).1 { return (Some(Self::F), None); }
        (None, Some(ZrError::from(String::from("valor inválido para Grade"))))
    }

    fn passing(self) -> bool {
        return (Grade::__zr_data_12_table()[(self) as usize]).0 > 0;
    }

    fn identity(self) -> Grade {
        return self;
    }

    fn isA(self) -> bool {
        return self == Grade::A;
    }

    fn best() -> Grade {
        return Grade::A;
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

fn add(a: i32, b: i32) -> i32 {
    return a + b;
}

fn say() {
    println!("arrow");
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let g: Grade = Grade::A;
    let copy: Grade = g;
    println!("{} {} {} {} {}", g, (Grade::__zr_data_12_table()[(g) as usize]).0, Code::__zr_data_4_table()[(Code::Ok) as usize], g.passing(), (Grade::__zr_data_12_table()[(g) as usize]).1);
    println!("{} {} {}", copy.identity(), copy.isA(), Grade::best());
    for c in (Color::__zr_values_1()).iter() {
        println!("{}", (*c));
    }
    let n: usize = ((Grade::__zr_values_13()).len());
    println!("{} {} {}", n, Color::Red == Color::Green, Color::Red != Color::Green);
    let mut colors: Vec<Color> = Color::__zr_values_1().to_vec();
    { let __zr_tmp_16 = Color::Red; let __zr_tmp_17 = &mut (colors); __zr_tmp_17.push(__zr_tmp_16);  };
    for (i, c) in (&(colors)).iter().enumerate() {
        println!("{}: {}", i, (*c));
    }
    let (k, err) = Code::__zr_from_key_6("Ok");
    if !(err).is_some() {
        println!("{} {}", (k).unwrap(), Code::__zr_data_4_table()[((k).unwrap()) as usize]);
    }
    let (v, err2) = Code::__zr_from_value_7(404);
    if !(err2).is_some() {
        println!("{} {}", (v).unwrap(), Code::__zr_data_4_table()[((v).unwrap()) as usize]);
    }
    let (bad, err3) = Code::__zr_from_key_6("missing");
    if !(bad).is_some() {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err3).as_ref().unwrap())));
    }
    let (bad2, err4) = Code::__zr_from_value_7(9);
    if !(bad2).is_some() {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((err4).as_ref().unwrap())));
    }
    let (content, textErr) = Greeting::__zr_from_value_11("hola");
    if !(textErr).is_some() {
        println!("{} {}", (content).unwrap(), Greeting::__zr_data_8_table()[((content).unwrap()) as usize]);
    }
    let (grade, gradeErr) = Grade::__zr_from_value_15_static(&(Grade::__zr_data_12_table()[(g) as usize]));
    if !(gradeErr).is_some() {
        println!("{}", (grade).unwrap());
    }
    println!("{}", add(2, 3));
    say();
}
