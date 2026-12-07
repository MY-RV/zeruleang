// Generado por zer desde arrays_order.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn row() -> i32 {
    println!("row");
    return 0;
}

fn col() -> i32 {
    println!("col");
    return 0;
}

fn value() -> i32 {
    println!("value");
    return 2;
}

fn idx(xs: Vec<i32>) -> i32 {
    return 0;
}

fn main() {
    let mut rows: Vec<Vec<i32>> = vec![vec![1]];
    {
        let __zr_array_2 = (row()) as usize;
        let _ = &((rows)[__zr_array_2]);
        let __zr_array_3 = (col()) as usize;
        let _ = &(((rows)[__zr_array_2])[__zr_array_3]);
        let __zr_array_1 = value();
        ((rows)[__zr_array_2])[__zr_array_3] += __zr_array_1;
    }
    {
        let __zr_array_4 = value();
        let __zr_array_5 = (row()) as usize;
        let _ = &((rows)[__zr_array_5]);
        let __zr_array_6 = (col()) as usize;
        let _ = &(((rows)[__zr_array_5])[__zr_array_6]);
        ((rows)[__zr_array_5])[__zr_array_6] = __zr_array_4;
    }
    { let __zr_array_8 = (row()) as usize; let _ = &((rows)[__zr_array_8]); let __zr_array_7 = value(); ((rows)[__zr_array_8]).push(__zr_array_7); };
    let mut target: Vec<i32> = vec![0];
    let source: Vec<i32> = vec![5];
    {
        let __zr_array_9 = (source)[ (0) as usize];
        let __zr_array_10 = (idx(source)) as usize;
        let _ = &((target)[__zr_array_10]);
        (target)[__zr_array_10] = __zr_array_9;
    }
    println!("{}", (target)[ (0) as usize]);
    println!("{} {}", ((rows)[ (0) as usize])[ (0) as usize], ((rows)[ (0) as usize])[ (1) as usize]);
}
