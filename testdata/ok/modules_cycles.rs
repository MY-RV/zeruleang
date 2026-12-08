// Generado por zer desde main.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]
use crate::left_2::left;

pub(crate) fn base() -> i32 {
    return 10;
}

fn main() {
    println!("{}", left(3));
}

mod left_2 {
    use crate::right_2::right;
    use crate::base;

    pub(crate) fn left(n: i32) -> i32 {
        if n == 0 {
            return base();
        }
        return right(n - 1) + 1;
    }
}

mod right_2 {
    use crate::left_2::left;

    pub(crate) fn right(n: i32) -> i32 {
        if n == 0 {
            return 10;
        }
        return left(n - 1) + 1;
    }
}
