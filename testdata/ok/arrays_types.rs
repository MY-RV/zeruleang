#![forbid(unsafe_code)]
// Generado por zer desde arrays_types.zr. No editar.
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

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let xs: Vec<i32> = vec![10, 20, 30];
    let a: i8 = 0i8;
    let b: i16 = 1i16;
    let c: i32 = 2;
    let d: i64 = 0i64;
    let e: u8 = 1u8;
    let f: u16 = 2u16;
    let g: u32 = 0u32;
    let h: u64 = 1u64;
    println!("{} {} {} {} {} {} {} {}", (xs)[(a) as usize], (xs)[(b) as usize], (xs)[(c) as usize], (xs)[(d) as usize], (xs)[(e) as usize], (xs)[(f) as usize], (xs)[(g) as usize], (xs)[(h) as usize]);
    let size: i32 = ((xs).len() as i32);
    if false {
        println!("{}", (xs)[(100) as usize]);
    }
    let wide: Vec<i64> = vec![1i64, 2i64, 3i64];
    let n: i64 = 2i64;
    let expressions: Vec<i64> = vec![1i64, n + 1i64, if true { 4i64 } else { n }];
    println!("{} {} {}", (expressions)[(0) as usize], (expressions)[(1) as usize], (expressions)[(2) as usize]);
    let small: Vec<u8> = vec![1u8, 255u8];
    let floats: Vec<f64> = vec![1f64, 2.5];
    let flags: Vec<bool> = vec![true, false];
    for v in (&(wide)).iter() {
        println!("{}", (*v) + 1i64);
    }
    for v in (&(flags)).iter() {
        println!("{}", !(*v));
    }
    println!("{} {}", (small)[(1) as usize], (floats)[(0) as usize]);
    for (i, _) in (&(xs)).iter().enumerate() {
        let i: i32 = i as i32;
        println!("{}", i);
    }
    for (_, v) in (&(vec![42])).iter().enumerate() {
        println!("{}", (*v));
    }
}
