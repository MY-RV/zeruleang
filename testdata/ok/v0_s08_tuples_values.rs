#![forbid(unsafe_code)]
// Generado por zer desde v0_s08_tuples_values.zr. No editar.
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

#[derive(Clone)]
struct Record {
    pair: (String, i32),
    entries: Vec<(String, i32)>,
}

fn pair() -> (String, i32) {
    return (String::from("return"), 2);
}

fn nested() -> ((String, String), i32) {
    return ((String::from("left"), String::from("right")), 3);
}

fn identity<'zr, T: ::std::clone::Clone + 'static>(value: &'zr (T, i32)) -> &'zr T {
    return &(value.0);
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut p: (String, i32) = (String::from("ana"), 30);
    println!("{}:{}", p.0, p.1);
    p.1 = 31;
    println!("{}", p.1);
    let n: ((String, i32), i32) = ((String::from("inner"), 4), 5);
    println!("{}:{}:{}", n.0.0, n.0.1, n.1);
    let (a, b) = pair();
    println!("{}:{}", a, b);
    let __zr_tuple_12: ((String, String), i32) = nested();
    let (mut left, mut right, mut count) = (__zr_tuple_12.0.0, __zr_tuple_12.0.1, __zr_tuple_12.1);
    println!("{}:{}:{}", left, right, count);
    for i in 0..2 {
        let __zr_tuple_14: ((String, String), i32) = nested();
        (left, right, count) = (__zr_tuple_14.0.0, __zr_tuple_14.0.1, __zr_tuple_14.1);
    }
    println!("{}:{}:{}", left, right, count);
    let mut records: Vec<(String, i32)> = vec![(String::from("array"), 6)];
    println!("{}:{}", (records)[(0) as usize].0, (records)[(0) as usize].1);
    {
        let __zr_tmp_0 = 7;
        let __zr_tmp_1 = (0) as usize;
        let _ = &((records)[__zr_tmp_1]);
        (records)[__zr_tmp_1].1 = __zr_tmp_0;
    }
    let mut record: Record = Record { pair: (String::from("field"), 8), entries: records };
    record.pair.1 = 9;
    println!("{}:{}:{}", record.pair.0, record.pair.1, (record.entries)[(0) as usize].1);
    println!("{}", (identity::<String>(&(("generic").to_string(), 10))).as_str());
}
