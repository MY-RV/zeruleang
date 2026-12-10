#![forbid(unsafe_code)]
// Generado por zer desde v0_s07_protocol_text.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Copy)]
struct Value {
    n: i32,
}

impl Value {
    fn __zr_string(&self) -> String {
        return format!("value:{}", self.n);
    }

    fn text(&self) -> String {
        return String::from("method");
    }
}

impl ::std::fmt::Display for Value {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { write!(f, "{}", self.__zr_string()) }
}

fn main() {
    let v: Value = Value { n: 3 };
    println!("{}", v);
    println!("{}", v.text());
}
