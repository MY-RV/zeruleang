#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]
use crate::parts::Part;
use crate::parts::replace;
use crate::parts::takeAnother;

#[derive(Clone)]
pub struct Lease {
    pub(crate) part: Part,
}

impl Lease {
    fn __zr_dispose(&self) {
        println!("close {}", self.part.label());
    }
}

impl ::std::ops::Drop for Lease {
    fn drop(&mut self) { if self.part.__zr_fields_present() { self.__zr_dispose(); } }
}

fn main() {
    let lease: Lease = Lease { part: Part::new(String::from("old")) };
    replace(lease, true);
    takeAnother();
}

mod parts {
    use crate::Lease;

    #[derive(Clone)]
    pub struct Part {
        name: ::std::option::Option<String>,
    }

    impl Part {
        pub fn new(name: String) -> Part {
            return Part { name: ::std::option::Option::Some(name) };
        }

        pub fn label(&self) -> String {
            return (*self.name.as_ref().unwrap()).clone();
        }

        pub(crate) fn __zr_fields_present(&self) -> bool { self.name.is_some() }
    }

    fn take(name: String) {
        println!("take {}", name);
    }

    pub fn replace(mut lease: Lease, first: bool) {
        take(lease.part.name.take().unwrap());
        if first {
            { let __zr_tmp_0 = ::std::option::Option::Some(String::from("first")); lease.part.name = __zr_tmp_0; }
            return;
        }
        { let __zr_tmp_1 = ::std::option::Option::Some(String::from("second")); lease.part.name = __zr_tmp_1; }
    }

    pub fn takeAnother() {
        let mut part: Part = Part { name: ::std::option::Option::Some(String::from("another owner")) };
        take(part.name.take().unwrap());
    }
}
