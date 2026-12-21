#![forbid(unsafe_code)]
// Generado por zer desde v0_s02_arrays_callbacks.zr. No editar.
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
struct Lookup {
    n: i32,
}

#[derive(Clone, Copy)]
struct Key {
    n: i32,
}

impl Lookup {
    fn get(&self, i: i32) -> i32 {
        return self.n + i;
    }
}

impl Key {
    fn __zr_eq(&self, other: &Key) -> bool {
        return self.n == other.n;
    }
}

impl ::std::cmp::PartialEq for Key {
    fn eq(&self, other: &Self) -> bool { self.__zr_eq(other) }
}

fn double(n: i32) -> i64 {
    return i64::from(n) + 1i64;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let lookup: Lookup = Lookup { n: 40 };
    println!("{}", lookup.get(2));
    let xs: Vec<i32> = vec![1, 2, 3];
    println!("{}", (({ let __zr_tmp_2 = &(xs); let mut __zr_tmp_0 = __zr_tmp_2.iter().cloned(); let __zr_tmp_3 = &(::std::boxed::Box::new(|n: i32| {
        let value: i32 = n + 1;
        return value;
    })); let mut __zr_tmp_4 = ::std::vec::Vec::new(); while let Some(__zr_tmp_1) = ::std::iter::Iterator::next(&mut __zr_tmp_0) { __zr_tmp_4.push((__zr_tmp_3)(__zr_tmp_1)); } __zr_tmp_4 }).len()));
    let chained: Vec<i32> = { let __zr_tmp_14 = &({ let __zr_tmp_17 = &(xs); let mut __zr_tmp_15 = __zr_tmp_17.iter().cloned(); let __zr_tmp_18 = &(::std::boxed::Box::new(|n: i32| {
        let value: i32 = n + 1;
        return value;
    })); let mut __zr_tmp_19 = ::std::vec::Vec::new(); while let Some(__zr_tmp_16) = ::std::iter::Iterator::next(&mut __zr_tmp_15) { __zr_tmp_19.push((__zr_tmp_18)(__zr_tmp_16)); } __zr_tmp_19 }); let mut __zr_tmp_6 = __zr_tmp_14.iter().cloned(); let __zr_tmp_21 = &(::std::boxed::Box::new(|m: i32| m * 2)); let mut __zr_tmp_22 = ::std::vec::Vec::new(); while let Some(__zr_tmp_7) = ::std::iter::Iterator::next(&mut __zr_tmp_6) { __zr_tmp_22.push((__zr_tmp_21)(__zr_tmp_7)); } __zr_tmp_22 };
    println!("{}", (chained)[(0) as usize]);
    let ys: Vec<i64> = { let __zr_tmp_26 = &(xs); let mut __zr_tmp_24 = __zr_tmp_26.iter().cloned(); let __zr_tmp_27 = &(::std::boxed::Box::new(double)); let mut __zr_tmp_28 = ::std::vec::Vec::new(); while let Some(__zr_tmp_25) = ::std::iter::Iterator::next(&mut __zr_tmp_24) { __zr_tmp_28.push((__zr_tmp_27)(__zr_tmp_25)); } __zr_tmp_28 };
    println!("{} {}", (ys)[(0) as usize], (ys)[(2) as usize]);
    let labels: Vec<String> = { let __zr_tmp_32 = &(xs); let mut __zr_tmp_30 = __zr_tmp_32.iter().cloned(); let __zr_tmp_33 = &(::std::boxed::Box::new(|n: i32| format!("v{}", n))); let mut __zr_tmp_34 = ::std::vec::Vec::new(); while let Some(__zr_tmp_31) = ::std::iter::Iterator::next(&mut __zr_tmp_30) { __zr_tmp_34.push((__zr_tmp_33)(__zr_tmp_31)); } __zr_tmp_34 };
    println!("{}", ((labels)[(1) as usize]).as_str());
    let mut calls: i32 = 0;
    let mut filtered: Vec<i32> = vec![];
    {
        '__zr_blk_36: {
            let mut keep: ::std::boxed::Box<dyn FnMut(i32) -> bool + '_> = ::std::boxed::Box::new(|n: i32| {
                calls += 1;
                return n > 1;
            });
            filtered = { let __zr_tmp_39 = &(xs); let mut __zr_tmp_37 = __zr_tmp_39.iter().cloned(); let __zr_tmp_40 = &mut (keep); let mut __zr_tmp_41 = ::std::vec::Vec::new(); while let Some(__zr_tmp_38) = ::std::iter::Iterator::next(&mut __zr_tmp_37) { if (__zr_tmp_40)(__zr_tmp_38) { __zr_tmp_41.push(__zr_tmp_38); } } __zr_tmp_41 };
        }
    };
    println!("{} {} {}", calls, ((filtered).len()), (filtered)[(0) as usize]);
    let keys: Vec<Key> = vec![Key { n: 7 }];
    println!("{}", { let __zr_tmp_45 = &(keys); let mut __zr_tmp_43 = __zr_tmp_45.iter().cloned(); let __zr_tmp_46 = Key { n: 7 }; let mut __zr_tmp_47 = false; while let Some(__zr_tmp_44) = ::std::iter::Iterator::next(&mut __zr_tmp_43) { if { let __zr_tmp_49 = &__zr_tmp_44; let __zr_tmp_50 = &__zr_tmp_46; __zr_tmp_49.__zr_eq(__zr_tmp_50) } { __zr_tmp_47 = true; break; } } __zr_tmp_47 });
    let mut nested: Vec<Vec<i32>> = vec![vec![1]];
    { let __zr_tmp_51 = (0) as usize; let _ = &((nested)[__zr_tmp_51]); let __zr_tmp_52 = 2; let __zr_tmp_53 = 3; let __zr_tmp_54 = &mut ((nested)[__zr_tmp_51]); __zr_tmp_54.extend([__zr_tmp_52, __zr_tmp_53]);  };
    println!("{}", { let __zr_tmp_55 = (0) as usize; let _ = &((nested)[__zr_tmp_55]); let __zr_tmp_56 = 1usize; let __zr_tmp_57 = &mut ((nested)[__zr_tmp_55]); if __zr_tmp_56 >= __zr_tmp_57.len() { panic!("index out of bounds"); } __zr_tmp_57.remove(__zr_tmp_56) });
    println!("{}", (&((nested)[(0) as usize])).capacity() >= ((&((nested)[(0) as usize])).len()));
}
