#![forbid(unsafe_code)]
// Generado por zer desde arrays_order.zr. No editar.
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

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut rows: Vec<Vec<i32>> = vec![vec![1]];
    {
        let __zr_tmp_1 = (row()) as usize;
        let _ = &((rows)[__zr_tmp_1]);
        let __zr_tmp_2 = (col()) as usize;
        let _ = &(((rows)[__zr_tmp_1])[__zr_tmp_2]);
        let __zr_tmp_0 = value();
        ((rows)[__zr_tmp_1])[__zr_tmp_2] += __zr_tmp_0;
    }
    {
        let __zr_tmp_3 = value();
        let __zr_tmp_4 = (row()) as usize;
        let _ = &((rows)[__zr_tmp_4]);
        let __zr_tmp_5 = (col()) as usize;
        let _ = &(((rows)[__zr_tmp_4])[__zr_tmp_5]);
        ((rows)[__zr_tmp_4])[__zr_tmp_5] = __zr_tmp_3;
    }
    { let __zr_tmp_6 = (row()) as usize; let _ = &((rows)[__zr_tmp_6]); let __zr_tmp_7 = value(); let __zr_tmp_8 = &mut ((rows)[__zr_tmp_6]); __zr_tmp_8.push(__zr_tmp_7);  };
    let mut target: Vec<i32> = vec![0];
    let source: Vec<i32> = vec![5];
    {
        let __zr_tmp_9 = (source)[(0) as usize];
        let __zr_tmp_10 = (idx(source)) as usize;
        let _ = &((target)[__zr_tmp_10]);
        (target)[__zr_tmp_10] = __zr_tmp_9;
    }
    println!("{}", (target)[(0) as usize]);
    println!("{} {}", ((rows)[(0) as usize])[(0) as usize], ((rows)[(0) as usize])[(1) as usize]);
}
