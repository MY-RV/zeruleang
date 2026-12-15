#![forbid(unsafe_code)]
// Generado por zer desde v0_s07_protocol_namespace.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Copy)]
struct Label {
    value: i32,
}

impl Label {
    fn text(&self) -> String {
        return format!("method:{}", self.value);
    }

    fn __zr_string(&self) -> String {
        return format!("protocol:{}", self.value);
    }
}

impl ::std::fmt::Display for Label {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { write!(f, "{}", self.__zr_string()) }
}

fn main() {
    let label: Label = Label { value: 3 };
    println!("{}", label.text());
    println!("{}", label);
}
