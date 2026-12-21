#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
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
use crate::nested_api::Person;
use crate::nested_api::greeting as hello;
use crate::nested_api::Status;
use crate::numbers::answer;
use crate::lib::publicName;

fn main() {
    let person: Person = Person { name: String::from("Ada") };
    println!("{}", hello(&person));
    println!("{} {} {}", answer(), Status::Ready, publicName());
}

mod nested_api {
    use crate::words::prefix;

    #[derive(Clone)]
    pub(crate) struct Person {
        pub(crate) name: String,
    }

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    #[repr(u8)]
    pub enum Status {
        Ready,
        Done,
    }
    impl Status {
        pub fn __zr_values_1() -> &'static [Self; 2] {
            &[Self::Ready, Self::Done]
        }
        pub fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<crate::ZrError>) {
            match value {
                "Ready" => (Some(Self::Ready), None),
                "Done" => (Some(Self::Done), None),
                _ => (None, Some(crate::ZrError::from(String::from("key inválida para Status")))),
            }
        }
    }
    impl ::std::fmt::Display for Status {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            f.write_str(match self {
                Self::Ready => "Ready",
                Self::Done => "Done",
            })
        }
    }

    pub(crate) fn greeting(person: &Person) -> String {
        return format!("{} {}", prefix(), person.name);
    }
}

mod words {

    pub(crate) fn prefix() -> String {
        return String::from("hola");
    }
}

mod numbers {

    pub fn answer() -> i32 {
        return 42;
    }
}

mod lib {

    pub fn publicName() -> String {
        return String::from("library");
    }
}
