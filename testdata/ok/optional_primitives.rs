// Generado por zer desde optional_primitives.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn main() {
    let a: Option<i8> = Some(-1i8);
    let b: Option<i16> = Some(-2i16);
    let c: Option<i32> = Some(3);
    let d: Option<i64> = Some(4i64);
    let e: Option<u8> = Some(5u8);
    let f: Option<u16> = Some(6u16);
    let g: Option<u32> = Some(7u32);
    let h: Option<u64> = Some(8u64);
    let i: Option<f32> = Some(1.5f32);
    let j: Option<f64> = Some(2.5);
    if (a).is_some() && (b).is_some() && (c).is_some() && (d).is_some() && (e).is_some() && (f).is_some() && (g).is_some() && (h).is_some() && (i).is_some() && (j).is_some() {
        println!("{} {} {} {} {} {} {} {} {} {}", (a).unwrap(), (b).unwrap(), (c).unwrap(), (d).unwrap(), (e).unwrap(), (f).unwrap(), (g).unwrap(), (h).unwrap(), (i).unwrap(), (j).unwrap());
    }
    let choice: Option<i32> = if true { Some(5) } else { None };
    let other: Option<i32> = if false { None } else { Some(6) };
    println!("{} {}", (choice).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (other).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}
