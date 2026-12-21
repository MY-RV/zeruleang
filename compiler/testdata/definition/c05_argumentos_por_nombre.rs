#![forbid(unsafe_code)]
// Generado por zer desde c05_argumentos_por_nombre.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn avisar(mensaje: &str, canal: i32) {
    println!("{} {}", mensaje, canal);
}

fn reintentar(intentos: i32) {
    println!("{}", intentos);
}

fn enviar(mensaje: &str, urgente: bool, intentos: i32, canal: i32) {
    if urgente {
        avisar(mensaje, canal);
    }
    reintentar(intentos);
}

fn main() {
    enviar("hola", true, 1, 5);
    let __zr_group_6: i32 = 3;
    let __zr_group_7: bool = false;
    enviar("adiós", __zr_group_7, __zr_group_6, 5);
}
