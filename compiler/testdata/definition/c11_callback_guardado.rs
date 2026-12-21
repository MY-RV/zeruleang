#![forbid(unsafe_code)]
// Generado por zer desde c11_callback_guardado.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

struct Accion {
    ejecutar: ::std::boxed::Box<dyn FnOnce() -> ()>,
}

fn alGuardar(f: impl FnOnce() -> () + 'static) {
    let accion: Accion = Accion { ejecutar: ::std::boxed::Box::new(f) };
    (accion.ejecutar)();
}

fn leer(xs: &[i32]) {
    println!("{}", ((xs).len()));
}

fn main() {
    let dato: Vec<i32> = vec![1, 2, 3];
    let copia: Vec<i32> = (&(dato)).to_vec();
    alGuardar(::std::boxed::Box::new(move || {
        leer(&(copia));
    }));
    leer(&(dato));
}
