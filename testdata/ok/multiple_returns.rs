// Generado por zer desde multiple_returns.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Debug)]
struct ZrError { msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

fn main() {
    let (n, err) = parse("42");
    if (err).is_some() {
        return;
    }
    println!("{}", (n).unwrap() + 1);
    let (_v, _e) = parse("");
    println!("{}", (_e).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (_v, _e) = parse("1");
    let mut a: Option<i32> = None;
    let mut e: Option<ZrError> = None;
    (a, e) = parse("1");
    if (e).is_some() {
        return;
    }
    println!("{}", (a).unwrap() + 2);
    let (v, _) = pair();
    println!("{}", v);
    let mut p: Option<i32> = None;
    let mut q: String = String::from("");
    let (__zr_tuple_1, __zr_tuple_2) = pair();
    p = Some(__zr_tuple_1);
    q = __zr_tuple_2;
    println!("{} {}", (p).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), q);
    let (_, _) = parse("1");
    let (mut left, mut right) = ordered();
    println!("{} {}", left, right);
    left = String::from("y");
    println!("{}", left);
    (_, right) = ordered();
    println!("{}", right);
    let __zr_tuple_0: i32 = 9;
    let (__zr_tuple_3, _) = counted();
    p = Some(__zr_tuple_3);
    println!("{} {}", (p).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), __zr_tuple_0);
    for i in 0..2 {
        let (k, failure) = parse("1");
        if (failure).is_some() {
            continue;
        }
        println!("{}", (k).unwrap() + i);
    }
    loop {
        let (k2, failure2) = parse("1");
        if (failure2).is_some() {
            break;
        }
        println!("{}", (k2).unwrap() + 3);
        break;
    }
}

fn parse(s: &str) -> (Option<i32>, Option<ZrError>) {
    if s == "" {
        return (None, Some(ZrError { msg: ("vacío").to_string() }));
    }
    return (Some(42), None);
}

fn pair() -> (i32, String) {
    return (3, String::from("descartado"));
}

fn ordered() -> (String, String) {
    let text: String = String::from("x");
    return (text.clone(), text);
}

fn counted() -> (i32, i32) {
    println!("una llamada");
    return (4, 5);
}
