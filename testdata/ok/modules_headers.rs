#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]
use crate::types::Remote;
use crate::types::read;

fn main() {
    let item: Remote = Remote { value: 42 };
    println!("{}", read(&item));
}

mod types {

    #[derive(Clone, Copy)]
    pub(crate) struct Remote {
        pub(crate) value: i32,
    }

    pub(crate) fn read(item: &Remote) -> i32 {
        return item.value;
    }
}
