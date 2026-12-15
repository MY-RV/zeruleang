#![forbid(unsafe_code)]
// Generado por zer desde struct_flow.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone)]
struct Item {
    text: String,
}

fn choose(c: bool) -> Item {
    return if c { Item { text: String::from("a") } } else { Item { text: String::from("b") } };
}

fn main() {
    let mut a: Item = choose(true);
    let b: Item = a.clone();
    if true {
        a.text = String::from("c");
    }
    for _ in 0..2 {
        println!("{}", b.text);
    }
    println!("{}", a.text);
    let c: Item = if true { a } else { b };
    println!("{}", c.text);
    mutuallyExclusive();
}

fn take(i: Item) -> String {
    return i.text;
}

fn mutuallyExclusive() {
    let i: Item = Item { text: String::from("one branch") };
    let s: String = if true { take(i) } else { take(i) };
    println!("{}", s);
}
