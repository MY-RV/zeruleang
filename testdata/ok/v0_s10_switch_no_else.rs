#![forbid(unsafe_code)]
// Generado por zer desde v0_s10_switch_no_else.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn main() {
    let n: i32 = 7;
    match n {
        1 => {
            println!("uno");
        },
        _ => {},
    }
    match "b" {
        "a" => {
            println!("a");
        },
        _ => {},
    }
    let x: Option<i32> = ('__zr_blk_0: {
    match n {
        1 => {
            break '__zr_blk_0 Some(10);
        },
        _ => {},
    }
    None
});
    println!("{}", (match x { Some(__zr_tmp_1) => __zr_tmp_1, None => -1 }));
    let y: Option<i32> = ('__zr_blk_2: {
    match n {
        7 => {
            break '__zr_blk_2 Some(70);
        },
        _ => {},
    }
    None
});
    println!("{}", (match y { Some(__zr_tmp_3) => __zr_tmp_3, None => -1 }));
    println!("fin");
}
