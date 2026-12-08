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
use crate::jobs::Priority as P;
use crate::jobs::Code;
use crate::jobs::Status;
use crate::other::Priority as Other;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Priority {
    Local,
}
impl Priority {
    fn __zr_tuple_1() -> &'static [Self; 1] {
        &[Self::Local]
    }
    fn __zr_tuple_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "Local" => (Some(Self::Local), None),
            _ => (None, Some(ZrError { msg: String::from("key inválida para Priority") })),
        }
    }
}
impl ::std::fmt::Display for Priority {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::Local => "Local",
        })
    }
}

fn main() {
    let p: P = P::High;
    let label: String = ('__zr_switch_1: {
    match p {
        P::Low => {
            break '__zr_switch_1 String::from("low");
        },
        P::High => {
            break '__zr_switch_1 String::from("top");
        },
    }
});
    println!("{} {} {} {} {}", p, label, p.label(), p.score(), p.__zr_tuple_4().points);
    println!("{} {} {} {}", P::best(), Other::High.label(), Priority::Local, Status::Ready);
    '__zr_tuple_8: for item in (P::__zr_tuple_5()).iter() {
        println!("{}: {}", (*item), (*item).score());
    }
    println!("{}", ((P::__zr_tuple_5()).len() as i32));
    let (key, err) = P::__zr_tuple_6("Low");
    if (err).is_some() {
        return;
    }
    println!("{} {}", (key).unwrap(), (key).unwrap().label());
    let mut data: crate::jobs::__zr_Priority_data = p.__zr_tuple_4();
    data.points = 1;
    let (found, failure) = P::__zr_tuple_7(&data);
    if !(failure).is_some() {
        println!("{}", (found).unwrap());
    }
    let (code, codeErr) = Code::__zr_tuple_12(404);
    if !(codeErr).is_some() {
        println!("{} {}", (code).unwrap(), (code).unwrap().__zr_tuple_9());
    }
    let (bad, badErr) = P::__zr_tuple_6("bad");
    if !(bad).is_some() {
        println!("{}", (badErr).as_ref().unwrap());
    }
}

mod jobs {

    #[derive(Clone, Copy)]
    pub(crate) struct __zr_Priority_data {
        pub(crate) points: i32,
    }

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub(crate) enum Priority {
        Low,
        High,
    }
    impl Priority {
        pub(crate) fn __zr_tuple_4(self) -> __zr_Priority_data {
            match self {
                Self::Low => __zr_Priority_data { points: 1 },
                Self::High => __zr_Priority_data { points: 4 },
            }
        }
        pub(crate) fn __zr_tuple_5() -> &'static [Self; 2] {
            &[Self::Low, Self::High]
        }
        pub(crate) fn __zr_tuple_6(value: &str) -> (Option<Self>, Option<crate::ZrError>) {
            match value {
                "Low" => (Some(Self::Low), None),
                "High" => (Some(Self::High), None),
                _ => (None, Some(crate::ZrError { msg: String::from("key inválida para Priority") })),
            }
        }
        pub(crate) fn __zr_tuple_7(value: &__zr_Priority_data) -> (Option<Self>, Option<crate::ZrError>) {
            if value.points == 1 { return (Some(Self::Low), None); }
            if value.points == 4 { return (Some(Self::High), None); }
            (None, Some(crate::ZrError { msg: String::from("valor inválido para Priority") }))
        }

        pub(crate) fn label(self) -> String {
            return ('__zr_switch_2: {
    match self {
        Priority::Low => {
            break '__zr_switch_2 String::from("low");
        },
        Priority::High => {
            break '__zr_switch_2 String::from("high");
        },
    }
});
        }

        pub(crate) fn score(self) -> i32 {
            return self.secret();
        }

        fn secret(self) -> i32 {
            return self.__zr_tuple_4().points;
        }

        fn fileOnly(self) -> String {
            return String::from("jobs");
        }

        pub(crate) fn best() -> Priority {
            return Priority::High;
        }
    }
    impl ::std::fmt::Display for Priority {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            f.write_str(match self {
                Self::Low => "Low",
                Self::High => "High",
            })
        }
    }

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub(crate) enum Code {
        Ok,
        Missing,
    }
    impl Code {
        pub(crate) fn __zr_tuple_9(self) -> i32 {
            match self {
                Self::Ok => 200,
                Self::Missing => 404,
            }
        }
        pub(crate) fn __zr_tuple_10() -> &'static [Self; 2] {
            &[Self::Ok, Self::Missing]
        }
        pub(crate) fn __zr_tuple_11(value: &str) -> (Option<Self>, Option<crate::ZrError>) {
            match value {
                "Ok" => (Some(Self::Ok), None),
                "Missing" => (Some(Self::Missing), None),
                _ => (None, Some(crate::ZrError { msg: String::from("key inválida para Code") })),
            }
        }
        pub(crate) fn __zr_tuple_12(value: i32) -> (Option<Self>, Option<crate::ZrError>) {
            if value == 200 { return (Some(Self::Ok), None); }
            if value == 404 { return (Some(Self::Missing), None); }
            (None, Some(crate::ZrError { msg: String::from("valor inválido para Code") }))
        }
    }
    impl ::std::fmt::Display for Code {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            f.write_str(match self {
                Self::Ok => "Ok",
                Self::Missing => "Missing",
            })
        }
    }

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Status {
        Ready,
        Done,
    }
    impl Status {
        pub fn __zr_tuple_14() -> &'static [Self; 2] {
            &[Self::Ready, Self::Done]
        }
        pub fn __zr_tuple_15(value: &str) -> (Option<Self>, Option<crate::ZrError>) {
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
}

mod other {

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub(crate) enum Priority {
        Low,
        High,
    }
    impl Priority {
        pub(crate) fn __zr_tuple_18() -> &'static [Self; 2] {
            &[Self::Low, Self::High]
        }
        pub(crate) fn __zr_tuple_19(value: &str) -> (Option<Self>, Option<crate::ZrError>) {
            match value {
                "Low" => (Some(Self::Low), None),
                "High" => (Some(Self::High), None),
                _ => (None, Some(crate::ZrError { msg: String::from("key inválida para Priority") })),
            }
        }

        pub(crate) fn label(self) -> String {
            return String::from("other");
        }
    }
    impl ::std::fmt::Display for Priority {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            f.write_str(match self {
                Self::Low => "Low",
                Self::High => "High",
            })
        }
    }
}
