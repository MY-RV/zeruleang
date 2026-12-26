#![forbid(unsafe_code)]
// Generado por zer desde unions_more.zr. No editar.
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
pub(crate) enum __zr_union_1 {
    Case0(Circle),
    Case1(Rect),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum __zr_union_2 {
    Case0,
    Case1,
}
impl ::std::fmt::Display for __zr_union_2 {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Case0 => write!(f, "{}", -1),
            Self::Case1 => write!(f, "{}", 2),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum __zr_union_3 {
    Case0,
    Case1,
    Case2,
}
impl ::std::fmt::Display for __zr_union_3 {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Case0 => write!(f, "{}", -1),
            Self::Case1 => write!(f, "{}", 2),
            Self::Case2 => write!(f, "{}", 3),
        }
    }
}

#[derive(Clone)]
pub(crate) enum __zr_union_4 {
    Case0(Circle),
    Case1(Rect),
    Case2,
}

#[derive(Clone)]
pub(crate) enum __zr_union_5 {
    Case0(Vec<i32>),
    Case1,
}

#[derive(Clone)]
pub(crate) enum __zr_union_6 {
    Case0(Option<i32>),
    Case1,
}

#[derive(Clone, Copy)]
pub(crate) enum __zr_union_7 {
    Case0,
    Case1(u32),
}

#[derive(Clone)]
pub(crate) enum __zr_union_8 {
    Case0(i32),
    Case1(String),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum __zr_union_9 {
    Case0,
    Case1,
}
impl ::std::fmt::Display for __zr_union_9 {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Case0 => write!(f, "{}", 1i8),
            Self::Case1 => write!(f, "{}", 300u16),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum __zr_union_10 {
    Case0,
    Case1,
}
impl ::std::fmt::Display for __zr_union_10 {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Case0 => write!(f, "{}", "ab"),
            Self::Case1 => write!(f, "{}", "other"),
        }
    }
}

#[derive(Clone)]
struct Circle {
    name: String,
    radius: i32,
}

#[derive(Clone, Copy)]
struct Rect {
    width: i32,
}

#[derive(Clone)]
struct Holder {
    shape: __zr_union_1,
    tag: i32,
}

fn widen(x: __zr_union_2) -> __zr_union_3 {
    return (match x { __zr_union_2::Case0 => __zr_union_3::Case0, __zr_union_2::Case1 => __zr_union_3::Case1 });
}

fn wideName(c: &__zr_union_4) -> String {
    return ('__zr_blk_0: {
    match c {
        __zr_union_4::Case0(c) => {
            break '__zr_blk_0 c.name.clone();
        },
        __zr_union_4::Case1(c) => {
            break '__zr_blk_0 String::from("rect");
        },
        __zr_union_4::Case2 => {
            break '__zr_blk_0 String::from("none");
        },
    }
});
}

fn itemsLen(x: &__zr_union_5) -> usize {
    return ('__zr_blk_1: {
    match x {
        __zr_union_5::Case0(x) => {
            break '__zr_blk_1 ((x).len());
        },
        __zr_union_5::Case1 => {
            break '__zr_blk_1 0usize;
        },
    }
});
}

fn maybe(x: &__zr_union_6) -> String {
    return ('__zr_blk_2: {
    match x {
        __zr_union_6::Case0(x) => {
            break '__zr_blk_2 format!("{}", (x).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        },
        __zr_union_6::Case1 => {
            break '__zr_blk_2 String::from("none");
        },
    }
});
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    println!("{}", widen(__zr_union_2::Case0));
    let n: __zr_union_9 = __zr_union_9::Case1;
    println!("{}", n);
    match &(n) {
        __zr_union_9::Case0 => {
            println!("small");
        },
        __zr_union_9::Case1 => {
            println!("wide");
        },
    }
    let (k, err) = (match { match (format!("{}{}", ("a").to_string(), ("b").to_string())).as_str() { "ab" => ::std::result::Result::Ok(__zr_union_10::Case0), "other" => ::std::result::Result::Ok(__zr_union_10::Case1), _ => ::std::result::Result::Err(ZrError::from(String::from("valor inválido para unión"))) } } { ::std::result::Result::Ok(__zr_value_3) => (Some(__zr_value_3), None), ::std::result::Result::Err(__zr_error_4) => (None, Some(__zr_error_4)) });
    if (err).is_some() {
        return;
    }
    println!("{}", (k).unwrap());
    let xs: __zr_union_5 = __zr_union_5::Case0(vec![1, 2, 3]);
    println!("{}", itemsLen(&xs));
    let value: Option<i32> = None;
    let optional: __zr_union_6 = __zr_union_6::Case0(value);
    println!("{}", maybe(&optional));
    let mut h: Holder = Holder { shape: __zr_union_1::Case0(Circle { name: String::from("round"), radius: 2 }), tag: 0 };
    match &(h.shape) {
        __zr_union_1::Case0(__zr_case_36) => {
            h.tag = 7;
            println!("{}", __zr_case_36.name);
        },
        __zr_union_1::Case1(__zr_case_39) => {
            println!("{}", __zr_case_39.width);
        },
    }
    println!("{}", h.tag);
    let shape: __zr_union_1 = __zr_union_1::Case0(Circle { name: String::from("widened"), radius: 4 });
    println!("{}", wideName(&(match (*(&shape)).clone() { __zr_union_1::Case0(__zr_tmp_5) => __zr_union_4::Case0(__zr_tmp_5), __zr_union_1::Case1(__zr_tmp_6) => __zr_union_4::Case1(__zr_tmp_6) })));
    println!("{}", wideName(&(match (*(&shape)).clone() { __zr_union_1::Case0(__zr_tmp_7) => __zr_union_4::Case0(__zr_tmp_7), __zr_union_1::Case1(__zr_tmp_8) => __zr_union_4::Case1(__zr_tmp_8) })));
    let own: __zr_union_4 = (match shape { __zr_union_1::Case0(__zr_tmp_9) => __zr_union_4::Case0(__zr_tmp_9), __zr_union_1::Case1(__zr_tmp_10) => __zr_union_4::Case1(__zr_tmp_10) });
    println!("{}", wideName(&own));
    println!("{}", isTwelve(__zr_union_7::Case1(12u32)));
    println!("{}", isTwelve(__zr_union_7::Case1(13u32)));
    println!("{}", describeText(&(__zr_union_8::Case1(String::from("hello")))));
    println!("{}", describeText(&(__zr_union_8::Case1(String::from("other")))));
    println!("{}", describeText(&(__zr_union_8::Case0(1))));
}

fn isTwelve(x: __zr_union_7) -> bool {
    return matches!(&(x), __zr_union_7::Case1(__zr_tmp_11) if *__zr_tmp_11 == 12u32);
}

fn describeText(x: &__zr_union_8) -> String {
    return ('__zr_blk_12: {
    match x {
        __zr_union_8::Case1(__zr_tmp_13) if __zr_tmp_13.as_str() == "hello" => {
            break '__zr_blk_12 String::from("word");
        },
        __zr_union_8::Case1(__zr_tmp_14) if __zr_tmp_14.as_str() == "bye" => {
            break '__zr_blk_12 String::from("word");
        },
        __zr_union_8::Case1(x) => {
            break '__zr_blk_12 x.to_string();
        },
        __zr_union_8::Case0(x) => {
            break '__zr_blk_12 String::from("number");
        },
    }
});
}
