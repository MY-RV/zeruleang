#![forbid(unsafe_code)]
// Generado por zer desde v0_s10_flow.zr. No editar.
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
pub(crate) enum __zr_union_1 {
    Case0(i32),
    Case1(String),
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

fn main() {
    let n: Option<i32> = ('__zr_blk_4: {
    match Color::Red {
        Color::Red => {
            break '__zr_blk_4 None;
        },
        Color::Blue => {
            break '__zr_blk_4 Some(7);
        },
    }
});
    println!("{}", (n).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let m: Option<i32> = ('__zr_blk_5: {
    match Color::Blue {
        Color::Red => {
            break '__zr_blk_5 None;
        },
        Color::Blue => {
            break '__zr_blk_5 Some(7);
        },
    }
});
    println!("{}", (m).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let c: __zr_union_1 = __zr_union_1::Case1(String::from("hello"));
    println!("{}", ('__zr_blk_6: {
    match &c {
        __zr_union_1::Case0(c) => {
            break '__zr_blk_6 (*c);
        },
        __zr_union_1::Case1(c) => {
            break '__zr_blk_6 5;
        },
    }
}));
    match Color::Blue {
        Color::Red => {
            println!("red");
        },
        Color::Blue => {
            println!("blue");
        },
    }
    if true {
        println!("braces");
    }
    '__zr_blk_7: for i in 0..3 {
        if i > 1 {
            println!("{}", i);
        }
    }
}
