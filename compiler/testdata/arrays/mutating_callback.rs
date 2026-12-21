#![forbid(unsafe_code)]
// Generado por zer desde mutating_callback.zr. No editar.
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
    let mut c: i32 = 0;
    let ys: Vec<i32> = { let __zr_tmp_2 = &(vec![1, 2]); let mut __zr_tmp_0 = __zr_tmp_2.iter().cloned(); let __zr_tmp_3 = &mut (|n: i32| {
        c += 1;
        return n + c;
    }); let mut __zr_tmp_4 = ::std::vec::Vec::new(); while let Some(__zr_tmp_1) = ::std::iter::Iterator::next(&mut __zr_tmp_0) { __zr_tmp_4.push((__zr_tmp_3)(__zr_tmp_1)); } __zr_tmp_4 };
    println!("{} {}", (ys)[(1) as usize], c);
    let fijo: [i32; 2] = [4, 5];
    let zs: [i32; 2] = { let __zr_tmp_6 = &(fijo); let __zr_tmp_7 = &mut (|n: i32| {
        c += 1;
        return n + c;
    }); ::std::array::from_fn::<_, 2, _>(|__zr_tmp_8| { let __zr_tmp_9 = &__zr_tmp_6[__zr_tmp_8]; (__zr_tmp_7)((*__zr_tmp_9)) }) };
    println!("{} {}", (zs)[(1) as usize], c);
    let par: Vec<i32> = { let __zr_tmp_12 = &(vec![1, 2, 3]); let mut __zr_tmp_10 = __zr_tmp_12.iter().cloned(); let __zr_tmp_13 = &mut (|n: i32| {
        c += 1;
        return n > 1;
    }); let mut __zr_tmp_14 = ::std::vec::Vec::new(); while let Some(__zr_tmp_11) = ::std::iter::Iterator::next(&mut __zr_tmp_10) { if (__zr_tmp_13)(__zr_tmp_11) { __zr_tmp_14.push(__zr_tmp_11); } } __zr_tmp_14 };
    println!("{} {}", ((par).len()), c);
    let mut f: ::std::boxed::Box<dyn FnMut(i32) -> i32 + '_> = ::std::boxed::Box::new(|n: i32| {
        c += n;
        return c;
    });
    let ws: Vec<i32> = { let __zr_tmp_18 = &(vec![1]); let mut __zr_tmp_16 = __zr_tmp_18.iter().cloned(); let __zr_tmp_19 = &mut (f); let mut __zr_tmp_20 = ::std::vec::Vec::new(); while let Some(__zr_tmp_17) = ::std::iter::Iterator::next(&mut __zr_tmp_16) { __zr_tmp_20.push((__zr_tmp_19)(__zr_tmp_17)); } __zr_tmp_20 };
    println!("{}", (ws)[(0) as usize]);
}
