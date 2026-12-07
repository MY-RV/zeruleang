// Generado por zer desde arrays_nested.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn empty() -> Vec<Vec<i32>> {
    return vec![];
}

fn width(xs: &[Vec<i32>]) -> i32 {
    return ((&((xs)[ (0) as usize])).len() as i32);
}

fn main() {
    let mut rows: Vec<Vec<i32>> = vec![vec![], vec![1, 2]];
    { let __zr_array_2 = (0) as usize; let _ = &((rows)[__zr_array_2]); let __zr_array_1 = 4; ((rows)[__zr_array_2]).push(__zr_array_1); };
    {
        let __zr_array_4 = (1) as usize;
        let _ = &((rows)[__zr_array_4]);
        let __zr_array_5 = (0) as usize;
        let _ = &(((rows)[__zr_array_4])[__zr_array_5]);
        let __zr_array_3 = 5;
        ((rows)[__zr_array_4])[__zr_array_5] += __zr_array_3;
    }
    { let __zr_array_6 = vec![7, 8, 9]; (rows).push(__zr_array_6); };
    { let __zr_array_7 = vec![]; (rows).push(__zr_array_7); };
    let mut row: Vec<i32> = ((rows)[ (1) as usize]).clone();
    {
        let __zr_array_8 = 99;
        let __zr_array_9 = (0) as usize;
        let _ = &((row)[__zr_array_9]);
        (row)[__zr_array_9] = __zr_array_8;
    }
    println!("{} {} {} {}", ((rows)[ (1) as usize])[ (0) as usize], (row)[ (0) as usize], width(&(rows)), ((empty()).len() as i32));
    for (i, values) in (&(rows)).iter().enumerate() {
        let i: i32 = i as i32;
        println!("{} {}", i, ((values).len() as i32));
        for v in (values).iter() {
            println!("{}", (*v));
        }
    }
    let mut words: Vec<Vec<String>> = vec![vec![String::from("a")], vec![]];
    { let __zr_array_11 = (0) as usize; let _ = &((words)[__zr_array_11]); let __zr_array_10 = String::from("b"); ((words)[__zr_array_11]).push(__zr_array_10); };
    let copy: Vec<Vec<String>> = (&(words)).to_vec();
    {
        let __zr_array_12 = String::from("c");
        let __zr_array_13 = (0) as usize;
        let _ = &((words)[__zr_array_13]);
        let __zr_array_14 = (0) as usize;
        let _ = &(((words)[__zr_array_13])[__zr_array_14]);
        ((words)[__zr_array_13])[__zr_array_14] = __zr_array_12;
    }
    println!("{} {}", (((copy)[ (0) as usize])[ (0) as usize]).as_str(), (((words)[ (0) as usize])[ (0) as usize]).as_str());
}
