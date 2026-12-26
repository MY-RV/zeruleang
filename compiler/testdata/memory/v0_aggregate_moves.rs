#![forbid(unsafe_code)]
// Generado por zer desde v0_aggregate_moves.zr. No editar.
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

#[derive(Clone, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Flag {
    On,
    Off,
}
impl Flag {
    fn __zr_values_1() -> &'static [Self; 2] {
        static VALUES: [Flag; 2] = [Flag::On, Flag::Off];
        &VALUES
    }
    fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "On" => (Some(Self::On), None),
            "Off" => (Some(Self::Off), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Flag")))),
        }
    }

    fn __zr_dispose(&self) {
        println!("close {}", self);
    }
}
impl ::std::fmt::Display for Flag {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::On => "On",
            Self::Off => "Off",
        })
    }
}

impl ::std::ops::Drop for Flag {
    fn drop(&mut self) { self.__zr_dispose(); }
}

fn main() {
    let p: (i32, i32) = (4, 5);
    let q: (i32, i32) = p;
    let n: Option<i32> = Some(7);
    let m: Option<i32> = n;
    let a: Flag = Flag::On;
    let b: Flag = (match &(a) { Flag::On => Flag::On, Flag::Off => Flag::Off });
    println!("{} {} {} {}", q.1, (m).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), a, b);
    ::std::mem::drop(b);
    println!("{}", a);
}
