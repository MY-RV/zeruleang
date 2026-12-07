// Generado por zer desde struct_names.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone)]
struct r#type {
    r#match: ::std::string::String,
    self_: i32,
}

#[derive(Clone)]
struct String {
    value: ::std::string::String,
}

impl r#type {
    fn new() -> r#type {
        return r#type { r#match: ::std::string::String::from("ok"), self_: 1 };
    }

    fn r#loop(&mut self) {
        self.self_ += 1;
    }

    fn r#match(&self) -> ::std::string::String {
        return self.r#match.clone();
    }
}

fn main() {
    let mut t: r#type = r#type::new();
    t.r#loop();
    println!("{} {}", t.r#match(), t.self_);
    let s: String = String { value: ::std::string::String::from("text") };
    println!("{}", s.value);
}
