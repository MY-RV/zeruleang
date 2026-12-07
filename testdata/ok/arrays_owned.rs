// Generado por zer desde arrays_owned.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

fn main() {
    let xs: Vec<i32> = make();
    let ys: Vec<i32> = (&(xs)).to_vec();
    let mut moved: Vec<i32> = xs;
    { let __zr_array_1 = 8; (moved).push(__zr_array_1); };
    println!("{} {}", ((ys).len() as i32), ((moved).len() as i32));
    let kept: Vec<i32> = keep(moved);
    println!("{}", sumLater(&(kept)));
    let mut empty: Vec<i32> = vec![];
    empty = vec![];
    println!("{} {}", sumLater(&(vec![])), ((empty).len() as i32));
    let mut restored: Vec<i32> = vec![4];
    let destination: Vec<i32> = restored;
    restored = vec![5];
    println!("{} {}", (destination)[ (0) as usize], (restored)[ (0) as usize]);
    let mut words: Vec<String> = vec![String::from("ana"), String::from("bea")];
    let first: String = ((words)[ (0) as usize]).clone();
    {
        let __zr_array_2 = String::from("luz");
        let __zr_array_3 = (0) as usize;
        let _ = &((words)[__zr_array_3]);
        (words)[__zr_array_3] = __zr_array_2;
    }
    {
        let __zr_array_5 = (1) as usize;
        let _ = &((words)[__zr_array_5]);
        let __zr_array_4 = String::from("!");
        (words)[__zr_array_5] += &__zr_array_4;
    }
    println!("{} {} {}", first, ((words)[ (0) as usize]).as_str(), ((words)[ (1) as usize]).as_str());
    let name: String = String::from("sol");
    { let __zr_array_6 = name; (words).push(__zr_array_6); };
    let extra: String = String::from("mar");
    let more: Vec<String> = vec![extra];
    println!("{} {}", ((words)[ (2) as usize]).as_str(), ((more)[ (0) as usize]).as_str());
    let copied: Vec<i32> = copyView(&(kept));
    println!("{} {}", ((copied).len() as i32), ((kept).len() as i32));
}

fn make() -> Vec<i32> {
    return vec![1, 2];
}

fn keep(xs: Vec<i32>) -> Vec<i32> {
    return xs;
}

fn sumLater(xs: &[i32]) -> i32 {
    let mut total: i32 = 0;
    for v in (xs).iter() {
        total += (*v);
    }
    return total;
}

fn copyView(xs: &[i32]) -> Vec<i32> {
    return (xs).to_vec();
}
