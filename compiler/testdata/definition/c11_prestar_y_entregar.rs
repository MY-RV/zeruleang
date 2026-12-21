#![forbid(unsafe_code)]
// Generado por zer desde c11_prestar_y_entregar.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn guardarEnDisco(xs: Vec<i32>) {
}

fn contar(xs: &[i32]) -> usize {
    return ((xs).len());
}

fn agregar(xs: &mut Vec<i32>) {
    { let __zr_tmp_0 = 4; let __zr_tmp_1 = &mut (*(xs)); __zr_tmp_1.push(__zr_tmp_0);  };
}

fn archivar(xs: Vec<i32>) {
    guardarEnDisco(xs);
}

fn main() {
    let mut datos: Vec<i32> = vec![1, 2, 3];
    agregar(&mut datos);
    println!("{}", contar(&(datos)));
    archivar(datos);
}
