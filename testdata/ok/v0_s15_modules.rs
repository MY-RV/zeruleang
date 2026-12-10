#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Debug)]
pub(crate) struct ZrError { pub(crate) msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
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
                _ => (None, Some(crate::ZrError { msg: String::from("key inválida para Status") })),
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
