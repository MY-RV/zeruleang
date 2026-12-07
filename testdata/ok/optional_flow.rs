// Generado por zer desde optional_flow.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn main() {
    let x: Option<i32> = Some(4);
    if (x).is_some() && (x).unwrap() > 0 {
        println!("{}", (x).unwrap() + 1);
    }
    if !(x).is_some() || (x).unwrap() > 0 {
        println!("válido");
    }
    if !(x).is_some() {
        return;
    }
    println!("{}", (x).unwrap() + 2);
    loop {
        let y: Option<i32> = Some(8);
        if !(y).is_some() {
            break;
        }
        println!("{}", (y).unwrap() + 1);
        break;
    }
    for i in 0..2 {
        let z: Option<i32> = Some(2);
        if !(z).is_some() {
            continue;
        }
        println!("{}", (z).unwrap() * 2);
    }
    let mut w: Option<i32> = Some(3);
    while (w).is_some() {
        println!("{}", (w).unwrap() + 1);
        w = None;
    }
    let a: Option<i32> = None;
    if (a).is_some() {
        println!("{}", (a).unwrap() + 1);
    } else if (x).is_some() {
        println!("{}", (x).unwrap() + 3);
    }
    if !!(x).is_some() {
        println!("{}", (x).unwrap() + 4);
    }
}
