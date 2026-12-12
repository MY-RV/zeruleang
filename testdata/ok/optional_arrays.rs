#![forbid(unsafe_code)]
// Generado por zer desde optional_arrays.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

mod zr_rt {
    pub(super) fn run(main: fn()) {
        ::std::panic::set_hook(::std::boxed::Box::new(|_| {}));
        if let Err(error) = ::std::panic::catch_unwind(main) {
            eprintln!("limitación: {}", message(error.as_ref()));
            ::std::process::exit(1);
        }
    }
    pub(super) fn message(payload: &(dyn ::std::any::Any + Send)) -> ::std::string::String {
        let message = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap_or("fallo de la máquina");
        if message.contains("overflow") { "overflow entero".to_string() }
        else if message.contains("divide by zero") || message.contains("divisor of zero") { "división entera por cero".to_string() }
        else if message.contains("index out of bounds") { "índice fuera de rango".to_string() }
        else if message.contains("Option::unwrap()") { "valor vacío: revisa si es nil".to_string() }
        else { message.to_string() }
    }
}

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
        println!("{}: {}", i, (value).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut xs: Vec<Option<i32>> = vec![Some(1), None, Some(3)];
    { let __zr_tmp_0 = None; let __zr_tmp_1 = &mut (xs); __zr_tmp_1.push(__zr_tmp_0);  };
    { let __zr_tmp_2 = Some(5); let __zr_tmp_3 = &mut (xs); __zr_tmp_3.push(__zr_tmp_2);  };
    {
        let __zr_tmp_4 = Some(2);
        let __zr_tmp_5 = (1) as usize;
        let _ = &((xs)[__zr_tmp_5]);
        (xs)[__zr_tmp_5] = __zr_tmp_4;
    }
    show(&(xs));
    let value: Option<i32> = ((xs)[(0) as usize]).clone();
    if (value).is_some() {
        println!("{}", (value).unwrap() + 10);
    }
    for v in (&(xs)).iter() {
        if (v).is_some() {
            println!("{}", (v).unwrap() + 1);
        }
    }
    let content: Vec<Option<String>> = vec![Some(String::from("one")), None];
    let first: Option<String> = ((content)[(0) as usize]).clone();
    if (first).is_some() {
        println!("{}", (first).as_deref().unwrap());
    }
    println!("{}", ((content)[(0) as usize]).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let points: Vec<Option<Point>> = vec![Some(Point { x: 7 }), None];
    let p: Option<Point> = ((points)[(0) as usize]).clone();
    if (p).is_some() {
        let original: i32 = (p).as_ref().unwrap().x;
        let q: Point = (p).unwrap();
        println!("{} {}", original, q.x);
    }
    let mut flags: Flags = Flags { active: None, count: None };
    let flags2: Flags = flags.clone();
    println!("{} {}", (flags.active).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (flags2.count).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    flags.active = Some(false);
    if (flags.active).unwrap_or(false) {
        println!("error");
    } else {
        println!("false");
    }
    flags.active = Some(true);
    if (flags.active).unwrap_or(false) {
        println!("true");
    }
    let outer: Option<Vec<Option<i32>>> = Some(vec![None, Some(9)]);
    if (outer).is_some() {
        println!("{} {}", (((outer).as_ref().unwrap()).len()), (((outer).as_ref().unwrap())[(1) as usize]).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    }
}
