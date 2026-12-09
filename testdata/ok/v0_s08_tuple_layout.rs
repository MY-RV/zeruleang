#![forbid(unsafe_code)]
// Generado por zer desde v0_s08_tuple_layout.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone)]
struct Layout {
    pair: Option<(String, i32)>,
    rows: Vec<(String, i32)>,
}

fn main() {
    let layout: Layout = Layout { rows: vec![], pair: None };
    println!("{} {}", !(layout.pair).is_some(), ((layout.rows).len()));
}
