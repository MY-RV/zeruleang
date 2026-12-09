#![forbid(unsafe_code)]
// Generado por zer desde enums.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

#[derive(Clone, Debug)]
struct ZrError { msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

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

#[derive(Clone)]
struct __zr_Grade_data {
    points: i32,
    title: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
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
            _ => (None, Some(ZrError { msg: String::from("key inválida para Color") })),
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
enum Code {
    Ok,
    NotFound,
}
impl Code {
    fn __zr_data_4(self) -> i32 {
        match self {
            Self::Ok => 200,
            Self::NotFound => 404,
        }
    }
    fn __zr_values_5() -> &'static [Self; 2] {
        &[Self::Ok, Self::NotFound]
    }
    fn __zr_from_key_6(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "Ok" => (Some(Self::Ok), None),
            "NotFound" => (Some(Self::NotFound), None),
            _ => (None, Some(ZrError { msg: String::from("key inválida para Code") })),
        }
    }
    fn __zr_from_value_7(value: i32) -> (Option<Self>, Option<ZrError>) {
        if value == 200 { return (Some(Self::Ok), None); }
        if value == 404 { return (Some(Self::NotFound), None); }
        (None, Some(ZrError { msg: String::from("valor inválido para Code") }))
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
enum Greeting {
    Hi,
    Bye,
}
impl Greeting {
    fn __zr_data_8(self) -> String {
        match self {
            Self::Hi => String::from("hola"),
            Self::Bye => String::from("adiós"),
        }
    }
    fn __zr_values_9() -> &'static [Self; 2] {
        &[Self::Hi, Self::Bye]
    }
    fn __zr_from_key_10(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "Hi" => (Some(Self::Hi), None),
            "Bye" => (Some(Self::Bye), None),
            _ => (None, Some(ZrError { msg: String::from("key inválida para Greeting") })),
        }
    }
    fn __zr_from_value_11(value: &str) -> (Option<Self>, Option<ZrError>) {
        if value == "hola" { return (Some(Self::Hi), None); }
        if value == "adiós" { return (Some(Self::Bye), None); }
        (None, Some(ZrError { msg: String::from("valor inválido para Greeting") }))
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
enum Grade {
    A,
    F,
}
impl Grade {
    fn __zr_data_12(self) -> __zr_Grade_data {
        match self {
            Self::A => __zr_Grade_data { points: 4, title: String::from("alto") },
            Self::F => __zr_Grade_data { points: 0, title: String::from("bajo") },
        }
    }
    fn __zr_values_13() -> &'static [Self; 2] {
        &[Self::A, Self::F]
    }
    fn __zr_from_key_14(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "A" => (Some(Self::A), None),
            "F" => (Some(Self::F), None),
            _ => (None, Some(ZrError { msg: String::from("key inválida para Grade") })),
        }
    }
    fn __zr_from_value_15(value: &__zr_Grade_data) -> (Option<Self>, Option<ZrError>) {
        if value.points == 4 && value.title == "alto" { return (Some(Self::A), None); }
        if value.points == 0 && value.title == "bajo" { return (Some(Self::F), None); }
        (None, Some(ZrError { msg: String::from("valor inválido para Grade") }))
    }

    fn passing(self) -> bool {
        return self.__zr_data_12().points > 0;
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
    println!("{} {} {} {} {}", g, g.__zr_data_12().points, Code::Ok.__zr_data_4(), g.passing(), g.__zr_data_12().title);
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
        println!("{} {}", (k).unwrap(), (k).unwrap().__zr_data_4());
    }
    let (v, err2) = Code::__zr_from_value_7(404);
    if !(err2).is_some() {
        println!("{} {}", (v).unwrap(), (v).unwrap().__zr_data_4());
    }
    let (bad, err3) = Code::__zr_from_key_6("missing");
    if !(bad).is_some() {
        println!("{}", (err3).as_ref().unwrap());
    }
    let (bad2, err4) = Code::__zr_from_value_7(9);
    if !(bad2).is_some() {
        println!("{}", (err4).as_ref().unwrap());
    }
    let (text, textErr) = Greeting::__zr_from_value_11("hola");
    if !(textErr).is_some() {
        println!("{} {}", (text).unwrap(), (text).unwrap().__zr_data_8());
    }
    let (grade, gradeErr) = Grade::__zr_from_value_15(&g.__zr_data_12());
    if !(gradeErr).is_some() {
        println!("{}", (grade).unwrap());
    }
    println!("{}", add(2, 3));
    say();
}
