// Generado por zer desde enums.zr. No editar.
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
    fn __zr_tuple_1() -> &'static [Self; 2] {
        &[Self::Red, Self::Green]
    }
    fn __zr_tuple_2(value: &str) -> (Option<Self>, Option<ZrError>) {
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
    fn __zr_tuple_4(self) -> i32 {
        match self {
            Self::Ok => 200,
            Self::NotFound => 404,
        }
    }
    fn __zr_tuple_5() -> &'static [Self; 2] {
        &[Self::Ok, Self::NotFound]
    }
    fn __zr_tuple_6(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "Ok" => (Some(Self::Ok), None),
            "NotFound" => (Some(Self::NotFound), None),
            _ => (None, Some(ZrError { msg: String::from("key inválida para Code") })),
        }
    }
    fn __zr_tuple_7(value: i32) -> (Option<Self>, Option<ZrError>) {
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
enum Text {
    Hi,
    Bye,
}
impl Text {
    fn __zr_tuple_8(self) -> String {
        match self {
            Self::Hi => String::from("hola"),
            Self::Bye => String::from("adiós"),
        }
    }
    fn __zr_tuple_9() -> &'static [Self; 2] {
        &[Self::Hi, Self::Bye]
    }
    fn __zr_tuple_10(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "Hi" => (Some(Self::Hi), None),
            "Bye" => (Some(Self::Bye), None),
            _ => (None, Some(ZrError { msg: String::from("key inválida para Text") })),
        }
    }
    fn __zr_tuple_11(value: &str) -> (Option<Self>, Option<ZrError>) {
        if value == "hola" { return (Some(Self::Hi), None); }
        if value == "adiós" { return (Some(Self::Bye), None); }
        (None, Some(ZrError { msg: String::from("valor inválido para Text") }))
    }
}
impl ::std::fmt::Display for Text {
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
    fn __zr_tuple_12(self) -> __zr_Grade_data {
        match self {
            Self::A => __zr_Grade_data { points: 4, title: String::from("alto") },
            Self::F => __zr_Grade_data { points: 0, title: String::from("bajo") },
        }
    }
    fn __zr_tuple_13() -> &'static [Self; 2] {
        &[Self::A, Self::F]
    }
    fn __zr_tuple_14(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "A" => (Some(Self::A), None),
            "F" => (Some(Self::F), None),
            _ => (None, Some(ZrError { msg: String::from("key inválida para Grade") })),
        }
    }
    fn __zr_tuple_15(value: &__zr_Grade_data) -> (Option<Self>, Option<ZrError>) {
        if value.points == 4 && value.title == "alto" { return (Some(Self::A), None); }
        if value.points == 0 && value.title == "bajo" { return (Some(Self::F), None); }
        (None, Some(ZrError { msg: String::from("valor inválido para Grade") }))
    }

    fn passing(self) -> bool {
        return self.__zr_tuple_12().points > 0;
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

fn main() {
    let g: Grade = Grade::A;
    let copy: Grade = g;
    println!("{} {} {} {} {}", g, g.__zr_tuple_12().points, Code::Ok.__zr_tuple_4(), g.passing(), g.__zr_tuple_12().title);
    println!("{} {} {}", copy.identity(), copy.isA(), Grade::best());
    for c in (Color::__zr_tuple_1()).iter() {
        println!("{}", (*c));
    }
    let n: i32 = ((Grade::__zr_tuple_13()).len() as i32);
    println!("{} {} {}", n, Color::Red == Color::Green, Color::Red != Color::Green);
    let mut colors: Vec<Color> = Color::__zr_tuple_1().to_vec();
    { let __zr_array_1 = Color::Red; (colors).push(__zr_array_1); };
    for (i, c) in (&(colors)).iter().enumerate() {
        let i: i32 = i as i32;
        println!("{}: {}", i, (*c));
    }
    let (k, err) = Code::__zr_tuple_6("Ok");
    if !(err).is_some() {
        println!("{} {}", (k).unwrap(), (k).unwrap().__zr_tuple_4());
    }
    let (v, err2) = Code::__zr_tuple_7(404);
    if !(err2).is_some() {
        println!("{} {}", (v).unwrap(), (v).unwrap().__zr_tuple_4());
    }
    let (bad, err3) = Code::__zr_tuple_6("missing");
    if !(bad).is_some() {
        println!("{}", (err3).as_ref().unwrap());
    }
    let (bad2, err4) = Code::__zr_tuple_7(9);
    if !(bad2).is_some() {
        println!("{}", (err4).as_ref().unwrap());
    }
    let (text, textErr) = Text::__zr_tuple_11("hola");
    if !(textErr).is_some() {
        println!("{} {}", (text).unwrap(), (text).unwrap().__zr_tuple_8());
    }
    let (grade, gradeErr) = Grade::__zr_tuple_15(&g.__zr_tuple_12());
    if !(gradeErr).is_some() {
        println!("{}", (grade).unwrap());
    }
    println!("{}", add(2, 3));
    say();
}
