// Generado por zer desde arrays_views.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn copy(xs: &[i32]) -> Vec<i32> {
    return xs.to_vec();
}

fn append(mut xs: Vec<i32>) -> Vec<i32> {
    { let __zr_array_1 = 3; (xs).push(__zr_array_1); };
    {
        let __zr_array_3 = (0) as usize;
        let _ = &((xs)[__zr_array_3]);
        let __zr_array_2 = 4;
        (xs)[__zr_array_3] += __zr_array_2;
    }
    return xs;
}

fn main() {
    let mut xs: Vec<i32> = vec![1, 2];
    let owned: Vec<i32> = copy(&(xs));
    let added: Vec<i32> = append(owned);
    println!("{} {} {}", (xs)[ (0) as usize], (added)[ (0) as usize], ((added).len() as i32));
    let mut words: Vec<String> = vec![String::from("ana"), String::from("bea")];
    for (i, word) in (&(words)).iter().enumerate() {
        let i: i32 = i as i32;
        let saved: String = word.to_string();
        println!("{} {} {}", i, saved, word.as_str());
    }
    { let __zr_array_4 = ((words)[ (0) as usize]).clone(); (words).push(__zr_array_4); };
    {
        let __zr_array_5 = ((words)[ (0) as usize]).clone();
        let __zr_array_6 = (1) as usize;
        let _ = &((words)[__zr_array_6]);
        (words)[__zr_array_6] = __zr_array_5;
    }
    println!("{} {} {}", ((words)[ (0) as usize]).as_str(), ((words)[ (1) as usize]).as_str(), ((words)[ (2) as usize]).as_str());
    let tail: String = String::from("!");
    {
        let __zr_array_8 = (0) as usize;
        let _ = &((words)[__zr_array_8]);
        let __zr_array_7 = tail.clone();
        (words)[__zr_array_8] += &__zr_array_7;
    }
    println!("{} {}", ((words)[ (0) as usize]).as_str(), tail);
    let ys: Vec<i32> = (if true { (&(xs)).to_vec() } else { vec![9] });
    println!("{} {}", ((ys).len() as i32), ((xs).len() as i32));
    let immediate: Vec<i32> = (&(vec![6, 7])).to_vec();
    println!("{}", (immediate)[ (0) as usize]);
    {
        let __zr_array_10 = (((xs).len() as i32) - 1) as usize;
        let _ = &((xs)[__zr_array_10]);
        let __zr_array_9 = (xs)[ (0) as usize];
        (xs)[__zr_array_10] += __zr_array_9;
    }
    println!("{}", (xs)[ (1) as usize]);
    let consumed: Vec<i32> = vec![8, 9];
    for v in (&(append(consumed))).iter() {
        println!("{}", (*v));
    }
    for v in (&(copy(&(xs)))).iter() {
        println!("{}", (*v));
    }
}
