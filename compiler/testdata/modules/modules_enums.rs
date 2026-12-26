#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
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
use crate::jobs::Priority as P;
use crate::jobs::Code;
use crate::jobs::Status;
use crate::other::Priority as Other;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Priority {
    Local,
}
impl Priority {
    fn __zr_values_1() -> &'static [Self; 1] {
        &[Self::Local]
    }
    fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "Local" => (Some(Self::Local), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Priority")))),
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

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let p: P = P::High;
    let label: String = ('__zr_blk_4: {
    match p {
        P::Low => {
            break '__zr_blk_4 String::from("low");
        },
        P::High => {
            break '__zr_blk_4 String::from("top");
        },
    }
});
    println!("{} {} {} {} {}", p, label, p.label(), p.score(), (P::__zr_data_5_table()[(p) as usize]).0);
    println!("{} {} {} {}", P::best(), Other::High.label(), Priority::Local, Status::Ready);
    '__zr_blk_9: for item in (P::__zr_values_6()).iter() {
        println!("{}: {}", (*item), (*item).score());
    }
    println!("{}", ((P::__zr_values_6()).len()));
    let (key, err) = P::__zr_from_key_7("Low");
    if (err).is_some() {
        return;
    }
    println!("{} {}", (key).unwrap(), (key).unwrap().label());
    let mut data: crate::jobs::__zr_Priority_data = { let __zr_entry_10 = &(P::__zr_data_5_table()[(p) as usize]); crate::jobs::__zr_Priority_data { points: (__zr_entry_10).0 } };
    data.points = 1;
    let (found, failure) = P::__zr_from_value_8(&data);
    if !(failure).is_some() {
        println!("{}", (found).unwrap());
    }
    let (code, codeErr) = Code::__zr_from_value_14(404);
    if !(codeErr).is_some() {
        println!("{} {}", (code).unwrap(), Code::__zr_data_11_table()[((code).unwrap()) as usize]);
    }
    let (bad, badErr) = P::__zr_from_key_7("bad");
    if !(bad).is_some() {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((badErr).as_ref().unwrap())));
    }
}

mod jobs {

    #[derive(Clone, Copy)]
    pub(crate) struct __zr_Priority_data {
        pub(crate) points: i32,
    }

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    #[repr(u8)]
    pub(crate) enum Priority {
        Low,
        High,
    }
    impl Priority {
        pub(crate) fn __zr_data_5_table() -> &'static [(i32,); 2] {
            static DATA: [(i32,); 2] = [
                (1,),
                (4,),
            ];
            &DATA
        }
        pub(crate) fn __zr_data_5(self) -> __zr_Priority_data {
            __zr_Priority_data { points: (Self::__zr_data_5_table()[self as usize]).0 }
        }
        pub(crate) fn __zr_values_6() -> &'static [Self; 2] {
            &[Self::Low, Self::High]
        }
        pub(crate) fn __zr_from_key_7(value: &str) -> (Option<Self>, Option<crate::ZrError>) {
            match value {
                "Low" => (Some(Self::Low), None),
                "High" => (Some(Self::High), None),
                _ => (None, Some(crate::ZrError::from(String::from("key inválida para Priority")))),
            }
        }
        pub(crate) fn __zr_from_value_8(value: &__zr_Priority_data) -> (Option<Self>, Option<crate::ZrError>) {
            if value.points == (Self::__zr_data_5_table()[0]).0 { return (Some(Self::Low), None); }
            if value.points == (Self::__zr_data_5_table()[1]).0 { return (Some(Self::High), None); }
            (None, Some(crate::ZrError::from(String::from("valor inválido para Priority"))))
        }
        pub(crate) fn __zr_from_value_8_static(value: &(i32,)) -> (Option<Self>, Option<crate::ZrError>) {
            if ((*value)).0 == (Self::__zr_data_5_table()[0]).0 { return (Some(Self::Low), None); }
            if ((*value)).0 == (Self::__zr_data_5_table()[1]).0 { return (Some(Self::High), None); }
            (None, Some(crate::ZrError::from(String::from("valor inválido para Priority"))))
        }

        pub(crate) fn label(self) -> String {
            return ('__zr_blk_15: {
    match self {
        Priority::Low => {
            break '__zr_blk_15 String::from("low");
        },
        Priority::High => {
            break '__zr_blk_15 String::from("high");
        },
    }
});
        }

        pub(crate) fn score(self) -> i32 {
            return self.secret();
        }

        fn secret(self) -> i32 {
            return (Priority::__zr_data_5_table()[(self) as usize]).0;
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
    #[repr(u8)]
    pub(crate) enum Code {
        Ok,
        Missing,
    }
    impl Code {
        pub(crate) fn __zr_data_11_table() -> &'static [i32; 2] {
            static DATA: [i32; 2] = [
                200,
                404,
            ];
            &DATA
        }
        pub(crate) fn __zr_data_11(self) -> i32 {
            Self::__zr_data_11_table()[self as usize]
        }
        pub(crate) fn __zr_values_12() -> &'static [Self; 2] {
            &[Self::Ok, Self::Missing]
        }
        pub(crate) fn __zr_from_key_13(value: &str) -> (Option<Self>, Option<crate::ZrError>) {
            match value {
                "Ok" => (Some(Self::Ok), None),
                "Missing" => (Some(Self::Missing), None),
                _ => (None, Some(crate::ZrError::from(String::from("key inválida para Code")))),
            }
        }
        pub(crate) fn __zr_from_value_14(value: i32) -> (Option<Self>, Option<crate::ZrError>) {
            if value == Self::__zr_data_11_table()[0] { return (Some(Self::Ok), None); }
            if value == Self::__zr_data_11_table()[1] { return (Some(Self::Missing), None); }
            (None, Some(crate::ZrError::from(String::from("valor inválido para Code"))))
        }
        pub(crate) fn __zr_from_value_14_static(value: &i32) -> (Option<Self>, Option<crate::ZrError>) {
            if (*value) == Self::__zr_data_11_table()[0] { return (Some(Self::Ok), None); }
            if (*value) == Self::__zr_data_11_table()[1] { return (Some(Self::Missing), None); }
            (None, Some(crate::ZrError::from(String::from("valor inválido para Code"))))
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
    #[repr(u8)]
    pub enum Status {
        Ready,
        Done,
    }
    impl Status {
        pub fn __zr_values_17() -> &'static [Self; 2] {
            &[Self::Ready, Self::Done]
        }
        pub fn __zr_from_key_18(value: &str) -> (Option<Self>, Option<crate::ZrError>) {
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
}

mod other {

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    #[repr(u8)]
    pub(crate) enum Priority {
        Low,
        High,
    }
    impl Priority {
        pub(crate) fn __zr_values_21() -> &'static [Self; 2] {
            &[Self::Low, Self::High]
        }
        pub(crate) fn __zr_from_key_22(value: &str) -> (Option<Self>, Option<crate::ZrError>) {
            match value {
                "Low" => (Some(Self::Low), None),
                "High" => (Some(Self::High), None),
                _ => (None, Some(crate::ZrError::from(String::from("key inválida para Priority")))),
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
