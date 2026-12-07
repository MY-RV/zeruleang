// Generado por zer desde optionals.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn take(x: Option<i32>) {
    println!("{}", (x).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}

fn empty() -> Option<String> {
    return None;
}

fn main() {
    let mut n: Option<i32> = None;
    println!("{}", (n).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    n = Some(0);
    if (n).is_some() {
        println!("{}", (n).unwrap() + 1);
    }
    let s: Option<String> = Some(String::from(""));
    if (s).is_some() {
        println!("string presente");
    }
    let b: Option<bool> = Some(false);
    if (b) == Some(true) {
        println!("bool presente");
    }
    take(None);
    take(Some(7));
    println!("{}", (empty()).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let wide: Option<i64> = Some(8i64);
    let decimal: Option<f32> = Some(2f32);
    if (wide).is_some() && (decimal).is_some() {
        println!("{} {}", (wide).unwrap(), (decimal).unwrap());
    }
    println!("{}", !(n).is_some());
    println!("{}", (n).is_some());
}
