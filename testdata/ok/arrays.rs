// Generado por zer desde arrays.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn sum(xs: &[i32]) -> i32 {
    let mut total: i32 = 0;
    for v in (xs).iter() {
        total += (*v);
    }
    return total;
}

fn main() {
    let mut xs: Vec<i32> = vec![1, 2, 3];
    let mut names: Vec<String> = vec![];
    { let __zr_array_1 = String::from("ana"); (names).push(__zr_array_1); };
    {
        let __zr_array_2 = 10;
        let __zr_array_3 = (0) as usize;
        let _ = &((xs)[__zr_array_3]);
        (xs)[__zr_array_3] = __zr_array_2;
    }
    {
        let __zr_array_5 = (1) as usize;
        let _ = &((xs)[__zr_array_5]);
        let __zr_array_4 = 5;
        (xs)[__zr_array_5] += __zr_array_4;
    }
    for (i, v) in (&(xs)).iter().enumerate() {
        let i: i32 = i as i32;
        println!("{}: {}", i, (*v));
    }
    println!("{} {}", sum(&(xs)), ((xs).len() as i32));
    for i in 0..((xs).len() as i32) {
        println!("{}", (xs)[ (i) as usize]);
    }
    println!("{}", ((names)[ (0) as usize]).as_str());
}
