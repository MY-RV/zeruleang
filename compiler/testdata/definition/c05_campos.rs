#![forbid(unsafe_code)]
// Generado por zer desde c05_campos.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone)]
struct Cuenta {
    id: i64,
    saldo: i64,
    alias: Option<String>,
}

fn main() {
    let id: i64 = 7i64;
    let mut cuenta: Cuenta = Cuenta { id: id, saldo: 100i64, alias: None };
    cuenta.saldo = 50i64;
    println!("{} {} {}", cuenta.id, cuenta.saldo, (cuenta.alias).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}
