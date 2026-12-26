#![forbid(unsafe_code)]
// Generado por zer desde fixed_mutable_read.zr. No editar.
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

fn fijo(xs: &mut [i32; 1]) {
    let mapped: [i32; 1] = { let __zr_tmp_0 = &*(xs); let __zr_tmp_1 = &(::std::boxed::Box::new(|n: i32| n + 1)); ::std::array::from_fn::<_, 1, _>(|__zr_tmp_2| { let __zr_tmp_3 = &__zr_tmp_0[__zr_tmp_2]; (__zr_tmp_1)((*__zr_tmp_3)) }) };
    {
        let __zr_tmp_4 = 3;
        let __zr_tmp_5 = (0) as usize;
        let _ = &((xs)[__zr_tmp_5]);
        (xs)[__zr_tmp_5] = __zr_tmp_4;
    }
    let first: Option<i32> = { let __zr_tmp_8 = &*(xs); let mut __zr_tmp_6 = __zr_tmp_8.iter().copied(); let __zr_tmp_9 = 0usize; let mut __zr_tmp_10 = None; let mut __zr_tmp_11: usize = 0; while let Some(__zr_tmp_7) = ::std::iter::Iterator::next(&mut __zr_tmp_6) { if __zr_tmp_11 == __zr_tmp_9 { __zr_tmp_10 = Some(__zr_tmp_7); break; } __zr_tmp_11 += 1; } __zr_tmp_10 };
    {
        let __zr_tmp_12 = 4;
        let __zr_tmp_13 = (0) as usize;
        let _ = &((xs)[__zr_tmp_13]);
        (xs)[__zr_tmp_13] = __zr_tmp_12;
    }
    let found: bool = { let __zr_tmp_16 = &*(xs); let mut __zr_tmp_14 = __zr_tmp_16.iter().copied(); let __zr_tmp_17 = 4; let mut __zr_tmp_18 = false; while let Some(__zr_tmp_15) = ::std::iter::Iterator::next(&mut __zr_tmp_14) { if __zr_tmp_15 == __zr_tmp_17 { __zr_tmp_18 = true; break; } } __zr_tmp_18 };
    {
        let __zr_tmp_20 = 5;
        let __zr_tmp_21 = (0) as usize;
        let _ = &((xs)[__zr_tmp_21]);
        (xs)[__zr_tmp_21] = __zr_tmp_20;
    }
    println!("{} {} {} {}", (mapped)[(0) as usize], (first).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), found, (xs)[(0) as usize]);
}

fn dinamico(xs: &mut Vec<i32>) {
    let mapped: Vec<i32> = { let __zr_tmp_24 = &*(xs); let mut __zr_tmp_22 = __zr_tmp_24.iter().copied(); let __zr_tmp_25 = &(::std::boxed::Box::new(|n: i32| n + 1)); let mut __zr_tmp_26 = ::std::vec::Vec::new(); while let Some(__zr_tmp_23) = ::std::iter::Iterator::next(&mut __zr_tmp_22) { __zr_tmp_26.push((__zr_tmp_25)(__zr_tmp_23)); } __zr_tmp_26 };
    {
        let __zr_tmp_28 = 3;
        let __zr_tmp_29 = (0) as usize;
        let _ = &((xs)[__zr_tmp_29]);
        (xs)[__zr_tmp_29] = __zr_tmp_28;
    }
    let first: Option<i32> = { let __zr_tmp_32 = &*(xs); let mut __zr_tmp_30 = __zr_tmp_32.iter().copied(); let __zr_tmp_33 = 0usize; let mut __zr_tmp_34 = None; let mut __zr_tmp_35: usize = 0; while let Some(__zr_tmp_31) = ::std::iter::Iterator::next(&mut __zr_tmp_30) { if __zr_tmp_35 == __zr_tmp_33 { __zr_tmp_34 = Some(__zr_tmp_31); break; } __zr_tmp_35 += 1; } __zr_tmp_34 };
    {
        let __zr_tmp_36 = 4;
        let __zr_tmp_37 = (0) as usize;
        let _ = &((xs)[__zr_tmp_37]);
        (xs)[__zr_tmp_37] = __zr_tmp_36;
    }
    let found: bool = { let __zr_tmp_40 = &*(xs); let mut __zr_tmp_38 = __zr_tmp_40.iter().copied(); let __zr_tmp_41 = 4; let mut __zr_tmp_42 = false; while let Some(__zr_tmp_39) = ::std::iter::Iterator::next(&mut __zr_tmp_38) { if __zr_tmp_39 == __zr_tmp_41 { __zr_tmp_42 = true; break; } } __zr_tmp_42 };
    {
        let __zr_tmp_44 = 5;
        let __zr_tmp_45 = (0) as usize;
        let _ = &((xs)[__zr_tmp_45]);
        (xs)[__zr_tmp_45] = __zr_tmp_44;
    }
    println!("{} {} {} {}", (mapped)[(0) as usize], (first).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), found, (xs)[(0) as usize]);
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut xs: [i32; 1] = [1];
    let mut ys: Vec<i32> = vec![1];
    fijo(&mut xs);
    dinamico(&mut ys);
}
