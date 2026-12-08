#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]
use crate::one_jobs::make as _;
use crate::one_jobs::Item as _;
use crate::one_jobs::Item as String;
use crate::one_jobs::make as first;
use crate::two_jobs::Item as Vec;
use crate::two_jobs::make as second;
use crate::one_jobs::Item as Option;
use crate::zr__::special;

fn jobs() -> i32 {
    return 5;
}

fn main() {
    let a: String = first();
    let b: Vec = second();
    let c: String = first();
    let text: ::std::option::Option<::std::string::String> = ::std::option::Option::Some(::std::string::String::from("ok"));
    let xs: ::std::vec::Vec<i32> = vec![a.id, b.id, c.id];
    println!("{}", ((xs).len() as i32));
    println!("{}", (text).as_ref().map(|v| v.to_string()).unwrap_or_else(|| ::std::string::String::from("nil")));
    println!("{}", jobs());
    println!("{}", special());
}

mod one_jobs {

    #[derive(Clone, Copy)]
    pub(crate) struct Item {
        pub(crate) id: i32,
    }

    pub(crate) fn make() -> Item {
        return Item { id: local() };
    }

    fn local() -> i32 {
        return 1;
    }
}

mod two_jobs {

    #[derive(Clone, Copy)]
    pub struct Item {
        pub id: i32,
    }

    pub fn make() -> Item {
        return Item { id: local() };
    }

    fn local() -> i32 {
        return 2;
    }
}

mod zr__ {

    pub(crate) fn special() -> i32 {
        return 6;
    }
}
