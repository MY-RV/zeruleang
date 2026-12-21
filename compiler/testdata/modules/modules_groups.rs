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
use crate::jobs::Job as Work;
use crate::jobs::describe;
use crate::jobs::pair;
use crate::jobs::defaults;
use crate::jobs::chooseSettings;
use crate::priority_2::Priority as P;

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

fn defaultRetries() -> i32 {
    return 99;
}

fn check(__zr_group_1: &str, __zr_group_2: P, __zr_group_3: i32) -> String {
    return format!("{} {} {}", __zr_group_1, __zr_group_2, __zr_group_3);
}

fn main() {
    let name: String = String::from("build");
    let job: Work = Work::new(&name, P::Normal, 3);
    println!("{} {} {}", job.name, job.priority, job.retries);
    let custom: Work = Work::new("deploy", P::High, 5);
    println!("{} {} {}", custom.name, custom.priority, custom.retries);
    let fromAlias: Work = Work::fromOptions("alias", P::Normal, crate::options::__zr_default_1());
    println!("{} {} {}", fromAlias.name, fromAlias.priority, fromAlias.retries);
    let seeded: Work = Work::withSeed("seeded", crate::jobs::__zr_default_10());
    println!("{} {} {}", seeded.name, seeded.priority, seeded.retries);
    println!("{}", describe("describe", P::Normal, crate::options::__zr_default_1()));
    println!("{}", check("imported-type", P::Normal, crate::options::__zr_default_1()));
    let __zr_group_10: String = String::from("local");
    let __zr_group_11: P = P::Low;
    println!("{}", describe(&__zr_group_10, __zr_group_11, crate::options::__zr_default_1()));
    let (priority, retries) = pair();
    println!("{} {} {} {}", priority, retries, Priority::Local, defaultRetries());
    let (__zr_group_12, __zr_group_13, __zr_group_14) = chooseSettings(false);
    println!("{} {} {}", __zr_group_12, __zr_group_13, __zr_group_14);
    let (__zr_group_15, __zr_group_16, __zr_group_17) = defaults();
    println!("{} {} {}", __zr_group_15, __zr_group_16, __zr_group_17);
}

mod jobs {
    use crate::priority_2::Priority;

    #[derive(Clone)]
    pub(crate) struct Job {
        pub(crate) name: String,
        pub(crate) priority: Priority,
        pub(crate) retries: i32,
    }

    impl Job {
        pub(crate) fn new(name: &str, priority: Priority, retries: i32) -> Job {
            return Job { name: name.to_string(), priority: priority, retries: retries };
        }

        pub(crate) fn fromOptions(__zr_group_7: &str, __zr_group_8: Priority, __zr_group_9: i32) -> Job {
            return Job::new(__zr_group_7, __zr_group_8, __zr_group_9);
        }

        fn seed() -> i32 {
            return 7;
        }

        pub(crate) fn withSeed(name: &str, retries: i32) -> Job {
            return Job { name: name.to_string(), priority: Priority::Normal, retries: retries };
        }
    }

    pub(crate) fn describe(__zr_group_4: &str, __zr_group_5: Priority, __zr_group_6: i32) -> String {
        return format!("{} {} {}", __zr_group_4, __zr_group_5, __zr_group_6);
    }

    pub(crate) fn pair() -> (Priority, i32) {
        return (Priority::Normal, 3);
    }

    pub(crate) fn defaults() -> (String, Priority, i32) {
        return (String::from("returned"), Priority::Normal, 3);
    }

    pub(crate) fn chooseSettings(high: bool) -> (String, Priority, i32) {
        return ('__zr_blk_4: {
    match high {
        true => {
            break '__zr_blk_4 (String::from("a"), Priority::Normal, 3);
        },
        false => {
            break '__zr_blk_4 (String::from("b"), Priority::High, 4);
        },
    }
});
    }

    pub(crate) fn __zr_default_10() -> i32 {
        return Job::seed();
    }
}

mod priority_2 {

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    #[repr(u8)]
    pub(crate) enum Priority {
        Low,
        Normal,
        High,
    }
    impl Priority {
        pub(crate) fn __zr_values_6() -> &'static [Self; 3] {
            &[Self::Low, Self::Normal, Self::High]
        }
        pub(crate) fn __zr_from_key_7(value: &str) -> (Option<Self>, Option<crate::ZrError>) {
            match value {
                "Low" => (Some(Self::Low), None),
                "Normal" => (Some(Self::Normal), None),
                "High" => (Some(Self::High), None),
                _ => (None, Some(crate::ZrError::from(String::from("key inválida para Priority")))),
            }
        }
    }
    impl ::std::fmt::Display for Priority {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            f.write_str(match self {
                Self::Low => "Low",
                Self::Normal => "Normal",
                Self::High => "High",
            })
        }
    }
}

mod options {
    use crate::priority_2::Priority;

    fn defaultRetries() -> i32 {
        return 3;
    }

    pub(crate) fn __zr_default_1() -> i32 {
        return defaultRetries();
    }
}
