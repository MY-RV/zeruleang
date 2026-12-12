#![forbid(unsafe_code)]
// Generado por zer desde v0_audit_union_tuple.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone)]
pub(crate) enum __zr_union_1 {
    Case0((i32, bool)),
    Case1,
}

#[derive(Clone)]
pub(crate) enum __zr_union_2 {
    Case0((i64, bool)),
    Case1,
}

fn ver(v: &__zr_union_1) -> i32 {
    return ('__zr_blk_0: {
    match v {
        __zr_union_1::Case0(v) => {
            break '__zr_blk_0 v.0;
        },
        __zr_union_1::Case1 => {
            break '__zr_blk_0 7;
        },
    }
});
}

fn ancho(v: &__zr_union_2) -> i64 {
    return ('__zr_blk_1: {
    match v {
        __zr_union_2::Case0(v) => {
            break '__zr_blk_1 v.0;
        },
        __zr_union_2::Case1 => {
            break '__zr_blk_1 0i64;
        },
    }
});
}

fn main() {
    println!("{}", ver(&(__zr_union_1::Case0((3, true)))));
    println!("{}", ancho(&(__zr_union_2::Case0((3000000000i64, true)))));
}
