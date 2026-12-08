#![forbid(unsafe_code)]
// Generado por zer desde arrays_nested.zr. No editar.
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

fn empty() -> Vec<Vec<i32>> {
    return vec![];
}

fn width(xs: &[Vec<i32>]) -> i32 {
    return ((&((xs)[(0) as usize])).len() as i32);
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut rows: Vec<Vec<i32>> = vec![vec![], vec![1, 2]];
    { let __zr_tmp_1 = (0) as usize; let _ = &((rows)[__zr_tmp_1]); let __zr_tmp_0 = 4; ((rows)[__zr_tmp_1]).push(__zr_tmp_0); };
    {
        let __zr_tmp_3 = (1) as usize;
        let _ = &((rows)[__zr_tmp_3]);
        let __zr_tmp_4 = (0) as usize;
        let _ = &(((rows)[__zr_tmp_3])[__zr_tmp_4]);
        let __zr_tmp_2 = 5;
        ((rows)[__zr_tmp_3])[__zr_tmp_4] += __zr_tmp_2;
    }
    { let __zr_tmp_5 = vec![7, 8, 9]; (rows).push(__zr_tmp_5); };
    { let __zr_tmp_6 = vec![]; (rows).push(__zr_tmp_6); };
    let mut row: Vec<i32> = ((rows)[(1) as usize]).clone();
    {
        let __zr_tmp_7 = 99;
        let __zr_tmp_8 = (0) as usize;
        let _ = &((row)[__zr_tmp_8]);
        (row)[__zr_tmp_8] = __zr_tmp_7;
    }
    println!("{} {} {} {}", ((rows)[(1) as usize])[(0) as usize], (row)[(0) as usize], width(&(rows)), ((empty()).len() as i32));
    for (i, values) in (&(rows)).iter().enumerate() {
        let i: i32 = i as i32;
        println!("{} {}", i, ((values).len() as i32));
        for v in (values).iter() {
            println!("{}", (*v));
        }
    }
    let mut words: Vec<Vec<String>> = vec![vec![String::from("a")], vec![]];
    { let __zr_tmp_10 = (0) as usize; let _ = &((words)[__zr_tmp_10]); let __zr_tmp_9 = String::from("b"); ((words)[__zr_tmp_10]).push(__zr_tmp_9); };
    let copy: Vec<Vec<String>> = (&(words)).to_vec();
    {
        let __zr_tmp_11 = String::from("c");
        let __zr_tmp_12 = (0) as usize;
        let _ = &((words)[__zr_tmp_12]);
        let __zr_tmp_13 = (0) as usize;
        let _ = &(((words)[__zr_tmp_12])[__zr_tmp_13]);
        ((words)[__zr_tmp_12])[__zr_tmp_13] = __zr_tmp_11;
    }
    println!("{} {}", (((copy)[(0) as usize])[(0) as usize]).as_str(), (((words)[(0) as usize])[(0) as usize]).as_str());
}
