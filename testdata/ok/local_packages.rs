#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]
use crate::lib::greet as hello;

fn main() {
    println!("{}", hello());
}

mod lib {
    use crate::lib_2::phrase;
    use heck::ToUpperCamelCase;

    pub fn greet() -> String {
        return <str as heck::ToUpperCamelCase>::to_upper_camel_case(&phrase());
    }
}

mod lib_2 {
    use crate::text::value;

    pub fn phrase() -> String {
        return value();
    }
}

mod text {

    pub(crate) fn value() -> String {
        return String::from("local package");
    }
}
