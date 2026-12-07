// Generado por zer desde optional_truth.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Debug)]
struct ZrError { msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

fn choose(ok: bool) -> (Option<bool>, Option<ZrError>) {
    if ok {
        return (Some(false), None);
    }
    return (None, Some(ZrError { msg: ("falló").to_string() }));
}

fn main() {
    let mut b: Option<bool> = None;
    if (b) == Some(true) {
        println!("incorrecto");
    } else {
        println!("nil: false");
    }
    b = Some(false);
    if (b) == Some(true) {
        println!("incorrecto");
    } else {
        println!("false: false");
    }
    if (b).is_some() {
        println!("presente: {}", (b).unwrap());
    }
    b = Some(true);
    if (b) == Some(true) {
        println!("true: true");
    }
    while (b) == Some(true) {
        println!("vuelta");
        b = Some(false);
    }
    println!("{}", !((b) == Some(true)));
    if (b) == Some(true) || true {
        println!("or");
    }
    if (b) == Some(true) && true {
        println!("incorrecto");
    }
    let values: Vec<Option<bool>> = vec![None, Some(false), Some(true)];
    for v in (&(values)).iter() {
        if ((*v)) == Some(true) {
            println!("sí");
        } else {
            println!("no");
        }
    }
    let zero: Option<i32> = Some(0);
    let empty: Option<String> = Some(String::from(""));
    if (zero).is_some() && (empty).is_some() {
        println!("0 y string presentes");
    }
    let (value, err) = choose(true);
    if (err).is_some() {
        return;
    }
    if (value) == Some(true) {
        println!("incorrecto");
    } else {
        println!("valor false");
    }
}
