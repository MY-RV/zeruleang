#![forbid(unsafe_code)]
// Generado por zer desde c04_match_numerico.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn registrar(codigo: i32) {
    println!("{}", codigo);
}

fn responder(codigo: i32) {
    match codigo {
        200 | 201 => {
            println!("bien");
        },
        404 => {
            registrar(codigo);
            println!("no existe");
        },
        _ => {},
    }
}

fn main() {
    responder(200);
    responder(201);
    responder(404);
    responder(500);
}
