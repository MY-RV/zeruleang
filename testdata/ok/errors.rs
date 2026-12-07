// Generado por zer desde errors.zr. No editar.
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
    println!("{}", ZrError { msg: ("directo").to_string() });
    let message: String = String::from("mensaje");
    let e: ZrError = ZrError { msg: (&message).to_string() };
    println!("{} {}", e, message);
    let copied: ZrError = (*(&e)).clone();
    println!("{}", copied);
    println!("{}", e);
    let mut optional: Option<ZrError> = None;
    println!("{}", (optional).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    optional = Some(ZrError { msg: ("opcional").to_string() });
    if (optional).is_some() {
        println!("{}", (optional).as_ref().unwrap());
    }
}
