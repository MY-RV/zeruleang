#![forbid(unsafe_code)]
// Generado por zer desde match.zr. No editar.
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

#[derive(Clone, Copy)]
pub(crate) enum __zr_union_1 {
    Case0(A),
    Case1(B),
}

#[derive(Clone)]
struct User {
    name: String,
}

#[derive(Clone, Copy)]
struct A {
    n: i32,
}

#[derive(Clone, Copy)]
struct B {
    count: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Color {
    Red,
    Blue,
}
impl Color {
    fn __zr_values_1() -> &'static [Self; 2] {
        &[Self::Red, Self::Blue]
    }
    fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "Red" => (Some(Self::Red), None),
            "Blue" => (Some(Self::Blue), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Color")))),
        }
    }
}
impl ::std::fmt::Display for Color {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::Red => "Red",
            Self::Blue => "Blue",
        })
    }
}

impl User {
    fn rename(&mut self) {
        self.name = String::from("Eva");
    }
}

fn number(n: &Option<i64>) -> i64 {
    return ('__zr_blk_4: {
    match (n).as_ref() {
        None => {
            break '__zr_blk_4 0i64;
        },
        Some(_) => {
            break '__zr_blk_4 (n).unwrap() + 1i64;
        },
    }
});
}

fn label(s: &Option<String>) -> String {
    return ('__zr_blk_5: {
    match (s).as_ref() {
        None => {
            break '__zr_blk_5 String::from("-");
        },
        _ => {
            break '__zr_blk_5 format!("texto {}", (s).as_deref().unwrap());
        },
    }
});
}

fn color(c: &Option<Color>) -> bool {
    return ('__zr_blk_6: {
    match (c).as_ref() {
        Some(_) => {
            break '__zr_blk_6 (c).unwrap() == Color::Red;
        },
        _ => {
            break '__zr_blk_6 false;
        },
    }
});
}

fn count(v: &Option<__zr_union_1>) -> i32 {
    return ('__zr_blk_7: {
    match (v).as_ref() {
        None => {
            break '__zr_blk_7 0;
        },
        Some(__zr_union_1::Case0(v)) => {
            break '__zr_blk_7 v.n;
        },
        Some(__zr_union_1::Case1(v)) => {
            break '__zr_blk_7 v.count;
        },
    }
});
}

fn remaining(v: &Option<__zr_union_1>) -> i32 {
    return ('__zr_blk_8: {
    match (v).as_ref() {
        None => {
            break '__zr_blk_8 0;
        },
        Some(__zr_union_1::Case0(v)) => {
            break '__zr_blk_8 v.n;
        },
        Some(__zr_union_1::Case1(v)) => {
            break '__zr_blk_8 v.count;
        },
    }
});
}

fn rename(u: &mut Option<User>) {
    match (u).as_ref() {
        None => {
        },
        Some(_) => {
            (u).as_mut().unwrap().rename();
        },
    }
}

fn show(u: &Option<User>) {
    match (u).as_ref() {
        None => {
            println!("nadie");
        },
        _ => {
            println!("{}", (u).as_ref().unwrap().name);
        },
    }
}

fn take(u: Option<User>) -> User {
    return ('__zr_blk_9: {
    match (u).as_ref() {
        None => {
            break '__zr_blk_9 User { name: String::from("-") };
        },
        Some(_) => {
            break '__zr_blk_9 (u).unwrap();
        },
    }
});
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    println!("{}", number(&None));
    println!("{}", number(&Some(4i64)));
    println!("{}", label(&None));
    println!("{}", label(&Some(("ok").to_string())));
    println!("{}", color(&Some(Color::Red)));
    println!("{}", color(&None));
    println!("{}", count(&None));
    println!("{}", count(&Some(__zr_union_1::Case0(A { n: 3 }))));
    println!("{}", count(&Some(__zr_union_1::Case1(B { count: 7 }))));
    println!("{}", remaining(&Some(__zr_union_1::Case1(B { count: 8 }))));
    let mut u: Option<User> = Some(User { name: String::from("Ana") });
    show(&u);
    rename(&mut u);
    let user: User = take(u);
    println!("{}", user.name);
    show(&None);
    let n: Option<i32> = Some(4);
    let x: i32 = ('__zr_blk_10: {
    match (n).as_ref() {
        None => {
            break '__zr_blk_10 1;
        },
        Some(_) => {
            break '__zr_blk_10 (n).unwrap();
        },
    }
});
    println!("{}", x + 1);
}
