#![forbid(unsafe_code)]
// Generado por zer desde match_rune.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn main() {
    let r: char = '\u{f1}';
    match r {
        '\u{6e}' | '\u{f1}' => {
            println!("letra");
        },
        '\u{30}' => {
            println!("cero");
        },
        _ => {},
    }
    match r {
        '\u{30}' => {
            println!("cero");
        },
        _ => {},
    }
    let palabra: String = ('__zr_blk_0: {
    match r {
        '\u{f1}' => {
            break '__zr_blk_0 String::from("eñe");
        },
        _ => {
            break '__zr_blk_0 String::from("otra");
        },
    }
});
    println!("{}", palabra);
}
