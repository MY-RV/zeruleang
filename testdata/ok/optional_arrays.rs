// Generado por zer desde optional_arrays.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case)]

#[derive(Clone, Copy)]
struct Point {
    x: i32,
}

#[derive(Clone, Copy)]
struct Flags {
    active: Option<bool>,
    count: Option<i32>,
}

fn show(xs: &[Option<i32>]) {
    for (i, value) in (xs).iter().enumerate() {
        let i: i32 = i as i32;
        println!("{}: {}", i, ((*value)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    }
}

fn main() {
    let mut xs: Vec<Option<i32>> = vec![Some(1), None, Some(3)];
    { let __zr_array_1 = None; (xs).push(__zr_array_1); };
    { let __zr_array_2 = Some(5); (xs).push(__zr_array_2); };
    {
        let __zr_array_3 = Some(2);
        let __zr_array_4 = (1) as usize;
        let _ = &((xs)[__zr_array_4]);
        (xs)[__zr_array_4] = __zr_array_3;
    }
    show(&(xs));
    let value: Option<i32> = (xs)[ (0) as usize];
    if (value).is_some() {
        println!("{}", (value).unwrap() + 10);
    }
    for v in (&(xs)).iter() {
        if ((*v)).is_some() {
            println!("{}", ((*v)).unwrap() + 1);
        }
    }
    let text: Vec<Option<String>> = vec![Some(String::from("one")), None];
    let first: Option<String> = ((text)[ (0) as usize]).clone();
    if (first).is_some() {
        println!("{}", (first).as_deref().unwrap());
    }
    println!("{}", ((text)[ (0) as usize]).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let points: Vec<Option<Point>> = vec![Some(Point { x: 7 }), None];
    let p: Option<Point> = (points)[ (0) as usize];
    if (p).is_some() {
        let q: Point = (p).unwrap();
        println!("{} {}", (p).unwrap().x, q.x);
    }
    let mut flags: Flags = Flags { active: None, count: None };
    let flags2: Flags = flags;
    println!("{} {}", (flags.active).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (flags2.count).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    flags.active = Some(false);
    if (flags.active) == Some(true) {
        println!("error");
    } else {
        println!("false");
    }
    flags.active = Some(true);
    if (flags.active) == Some(true) {
        println!("true");
    }
    let outer: Option<Vec<Option<i32>>> = Some(vec![None, Some(9)]);
    if (outer).is_some() {
        println!("{} {}", (((outer).as_ref().unwrap()).len() as i32), (((outer).as_ref().unwrap())[ (1) as usize]).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    }
}
