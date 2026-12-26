#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn main() {
    let s: String = String::from("owned");
    println!("{}", crate::ops_ext::ZrExtensionDescribe::describe(&(s)));
    println!("{}", crate::ops_ext::ZrExtensionDescribe::describe(&(String::from("literal"))));
    println!("{}", crate::ops_ext::ZrExtensionDescribe::describe(&(s)));
}

mod ops_ext {

    pub(crate) trait ZrExtensionDescribe {
        fn describe(&self) -> String;
    }
    impl ZrExtensionDescribe for String {
        fn describe(&self) -> String {
            return format!("text:{}", self);
        }
    }
}
