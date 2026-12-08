#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]
use heck::ToSnakeCase;
use heck::ToUpperCamelCase;

fn main() {
    println!("{}", <str as heck::ToSnakeCase>::to_snake_case("HelloWorld"));
    println!("{}", <str as heck::ToSnakeCase>::to_snake_case(&<str as heck::ToUpperCamelCase>::to_upper_camel_case("hello-world")));
}
