#![forbid(unsafe_code)]
// Generado por zer desde v0_s04_variadic_values.zr. No editar.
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
struct Label {
    value: String,
}

#[derive(Clone, Copy)]
struct Counter {
    value: i32,
}

fn sum(base: i32, items: &[i32]) -> i32 {
    let mut total: i32 = base;
    for item in (items).iter() {
        total += (*item);
    }
    return total;
}

fn texts(items: &[&str]) {
    for item in (items).iter().copied() {
        println!("{}", item);
    }
}

fn forward(items: &[&str]) {
    { let __zr_variadic_6: &[&str] = items; let __zr_tmp_0: &[&str] = __zr_variadic_6; texts(__zr_tmp_0) };
}

fn make() -> String {
    return String::from("made");
}

fn labels(items: &[&Label]) {
    for item in (items).iter().copied() {
        println!("{}", item.value);
    }
}

fn take(items: &[String]) {
    for item in (items).iter() {
        println!("{}", item.as_str());
    }
}

fn bump(items: &mut [&mut Counter]) {
    for item in (items).iter_mut() {
        item.value += 1;
    }
}

fn forwardBump(items: &mut [&mut Counter]) {
    { let __zr_variadic_15: &mut [&mut Counter] = &mut *items; let __zr_tmp_1: &mut [&mut Counter] = __zr_variadic_15; bump(__zr_tmp_1) };
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    println!("{}", sum(10, &[]));
    println!("{}", { let __zr_tmp_2 = 10; let __zr_variadic_17: i32 = 1; let __zr_tmp_3: &[i32] = &[__zr_variadic_17]; sum(__zr_tmp_2, __zr_tmp_3) });
    println!("{}", { let __zr_tmp_4 = 10; let __zr_variadic_18: i32 = 1; let __zr_variadic_19: i32 = 2; let __zr_variadic_20: i32 = 3; let __zr_tmp_5: &[i32] = &[__zr_variadic_18, __zr_variadic_19, __zr_variadic_20]; sum(__zr_tmp_4, __zr_tmp_5) });
    let xs: Vec<i32> = vec![2, 3];
    println!("{}", { let __zr_tmp_6 = 10; let __zr_variadic_21: &[i32] = &(xs); let __zr_tmp_7: &[i32] = __zr_variadic_21; sum(__zr_tmp_6, __zr_tmp_7) });
    println!("{}", { let __zr_tmp_8 = 10; let __zr_variadic_22: i32 = 1; let __zr_variadic_23: &[i32] = &(xs); let __zr_variadic_24: i32 = 4; let __zr_variadic_25: &[i32] = &(xs); let __zr_tmp_12: &[i32] = &({ let mut __zr_tmp_9: ::std::vec::Vec<i32> = ::std::vec::Vec::new(); __zr_tmp_9.push(__zr_variadic_22); for __zr_tmp_10 in (__zr_variadic_23).iter() { __zr_tmp_9.push(*__zr_tmp_10); } __zr_tmp_9.push(__zr_variadic_24); for __zr_tmp_11 in (__zr_variadic_25).iter() { __zr_tmp_9.push(*__zr_tmp_11); } __zr_tmp_9 })[..]; sum(__zr_tmp_8, __zr_tmp_12) });
    println!("{}", ((xs).len()));
    let content: String = String::from("borrowed");
    { let __zr_variadic_26: &str = &content; let __zr_tmp_13: &[&str] = &[__zr_variadic_26]; texts(__zr_tmp_13) };
    println!("{}", content);
    let label: Label = Label { value: String::from("label") };
    { let __zr_variadic_27: &Label = &label; let __zr_tmp_14: &[&Label] = &[__zr_variadic_27]; labels(__zr_tmp_14) };
    println!("{}", label.value);
    { let __zr_variadic_28: &str = "forwarded"; let __zr_tmp_15: &[&str] = &[__zr_variadic_28]; forward(__zr_tmp_15) };
    { let __zr_variadic_29: &str = "head"; let __zr_variadic_30: &[String] = &(vec![String::from("a"), String::from("b")]); let __zr_variadic_31: &str = &make(); let __zr_tmp_18: &[&str] = &({ let mut __zr_tmp_16: ::std::vec::Vec<&str> = ::std::vec::Vec::new(); __zr_tmp_16.push(__zr_variadic_29); for __zr_tmp_17 in (__zr_variadic_30).iter() { __zr_tmp_16.push(__zr_tmp_17.as_str()); } __zr_tmp_16.push(__zr_variadic_31); __zr_tmp_16 })[..]; texts(__zr_tmp_18) };
    let a: String = String::from("taken");
    { let __zr_variadic_32: String = a.clone(); let __zr_tmp_19: &[String] = &[__zr_variadic_32]; take(__zr_tmp_19) };
    println!("{}", a);
    let values: Vec<String> = vec![String::from("spread-taken")];
    { let __zr_variadic_33: Vec<String> = (&(values)).to_vec(); let __zr_tmp_22: &[String] = &({ let mut __zr_tmp_20: ::std::vec::Vec<String> = ::std::vec::Vec::new(); for __zr_tmp_21 in __zr_variadic_33 { __zr_tmp_20.push(__zr_tmp_21); } __zr_tmp_20 })[..]; take(__zr_tmp_22) };
    println!("{}", ((values)[(0) as usize]).as_str());
    let mut c: Counter = Counter { value: 1 };
    let mut d: Counter = Counter { value: 2 };
    { let __zr_variadic_34: &mut Counter = &mut c; let __zr_variadic_35: &mut Counter = &mut d; let __zr_tmp_23: &mut [&mut Counter] = &mut [&mut *__zr_variadic_34, &mut *__zr_variadic_35]; bump(__zr_tmp_23) };
    { let __zr_variadic_36: &mut Counter = &mut c; let __zr_variadic_37: &mut Counter = &mut d; let __zr_tmp_24: &mut [&mut Counter] = &mut [&mut *__zr_variadic_36, &mut *__zr_variadic_37]; forwardBump(__zr_tmp_24) };
    println!("{}:{}", c.value, d.value);
}
