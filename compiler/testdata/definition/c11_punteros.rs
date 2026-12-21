#![forbid(unsafe_code)]
// Generado por zer desde c11_punteros.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn main() {
    let mut x: i32 = 5;
    let p: ::zrrt::pointer::Ptr<i32> = ::zrrt::pointer::Ptr::__zr_addr(&raw mut x);
    {
        println!("{}", (*(p).__zr_borrow()));
    };
}
