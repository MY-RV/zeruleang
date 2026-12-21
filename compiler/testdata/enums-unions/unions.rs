#![forbid(unsafe_code)]
// Generado por zer desde unions.zr. No editar.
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

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum __zr_union_1 {
    Case0,
    Case1,
    Case2,
}
impl ::std::fmt::Display for __zr_union_1 {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Case0 => write!(f, "{}", "cleanup"),
            Self::Case1 => write!(f, "{}", "email"),
            Self::Case2 => write!(f, "{}", "llm"),
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum __zr_union_2 {
    Case0(Circle),
    Case1(Rect),
}

#[derive(Clone, Copy)]
pub(crate) enum __zr_union_3 {
    Case0(Circle),
    Case1,
}

#[derive(Clone, Copy)]
pub(crate) enum __zr_union_4 {
    Case0,
    Case1(u32),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum __zr_union_5 {
    Case0,
    Case1,
    Case2,
}
impl ::std::fmt::Display for __zr_union_5 {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Case0 => write!(f, "{}", -1),
            Self::Case1 => write!(f, "{}", 0),
            Self::Case2 => write!(f, "{}", 2),
        }
    }
}

#[derive(Clone, Copy)]
struct Circle {
    radius: i32,
}

#[derive(Clone, Copy)]
struct Rect {
    width: i32,
}

#[derive(Clone)]
struct Task {
    kind: __zr_union_1,
    shape: __zr_union_2,
}

fn isX(x: __zr_union_3) -> bool {
    return matches!(&(x), __zr_union_3::Case1);
}

fn kind() -> __zr_union_1 {
    return __zr_union_1::Case1;
}

fn label(k: __zr_union_1) -> String {
    return ('__zr_blk_0: {
    match &(k) {
        __zr_union_1::Case2 => {
            break '__zr_blk_0 String::from("model");
        },
        __zr_union_1::Case1 | __zr_union_1::Case0 => {
            break '__zr_blk_0 String::from("other");
        },
    }
});
}

fn area(s: __zr_union_2) -> i32 {
    return ('__zr_blk_1: {
    match &(s) {
        __zr_union_2::Case0(s) => {
            break '__zr_blk_1 s.radius * s.radius;
        },
        __zr_union_2::Case1(s) => {
            break '__zr_blk_1 s.width;
        },
    }
});
}

fn parse(s: &str) -> (Option<__zr_union_1>, Option<ZrError>) {
    return (match { match s { "cleanup" => ::std::result::Result::Ok(__zr_union_1::Case0), "email" => ::std::result::Result::Ok(__zr_union_1::Case1), "llm" => ::std::result::Result::Ok(__zr_union_1::Case2), _ => ::std::result::Result::Err(ZrError::from(String::from("valor inválido para unión"))) } } { ::std::result::Result::Ok(__zr_value_2) => (Some(__zr_value_2), None), ::std::result::Result::Err(__zr_error_3) => (None, Some(__zr_error_3)) });
}

fn size(s: __zr_union_4) -> u32 {
    return ('__zr_blk_4: {
    match &(s) {
        __zr_union_4::Case1(s) => {
            break '__zr_blk_4 (*s);
        },
        __zr_union_4::Case0 => {
            break '__zr_blk_4 99u32;
        },
    }
});
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let k: __zr_union_1 = kind();
    println!("{}: {}", k, label(k));
    println!("{}", matches!(&(k), __zr_union_1::Case1));
    println!("{}", !matches!(&(k), __zr_union_1::Case2));
    let code: __zr_union_5 = __zr_union_5::Case0;
    match &(code) {
        __zr_union_5::Case0 => {
            println!("negative");
        },
        __zr_union_5::Case1 | __zr_union_5::Case2 => {
            println!("positive");
        },
    }
    let t: Task = Task { kind: __zr_union_1::Case0, shape: __zr_union_2::Case0(Circle { radius: 3 }) };
    println!("{}", area(t.shape));
    let shape: __zr_union_2 = __zr_union_2::Case1(Rect { width: 8 });
    println!("{}", area(shape));
    println!("{}", area(shape));
    println!("{}", size(__zr_union_4::Case1(12u32)));
    println!("{}", size(__zr_union_4::Case0));
    let (v, err) = (match { match "email" { "cleanup" => ::std::result::Result::Ok(__zr_union_1::Case0), "email" => ::std::result::Result::Ok(__zr_union_1::Case1), "llm" => ::std::result::Result::Ok(__zr_union_1::Case2), _ => ::std::result::Result::Err(ZrError::from(String::from("valor inválido para unión"))) } } { ::std::result::Result::Ok(__zr_value_5) => (Some(__zr_value_5), None), ::std::result::Result::Err(__zr_error_6) => (None, Some(__zr_error_6)) });
    if !(err).is_some() {
        println!("{}", (v).unwrap());
    }
    let (bad, problem) = parse("bad");
    if (problem).is_some() {
        println!("invalid");
    }
    let (good, issue) = parse("llm");
    if (issue).is_some() {
        return;
    }
    println!("{}", (good).unwrap());
    println!("{}", label((good).unwrap()));
    println!("{}", isX(__zr_union_3::Case1));
    println!("{}", isX(__zr_union_3::Case0(Circle { radius: 1 })));
}
