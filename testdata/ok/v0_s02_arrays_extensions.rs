#![forbid(unsafe_code)]
// Generado por zer desde v0_s02_arrays_extensions.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

#[derive(Clone, Debug)]
struct ZrError { msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

mod zr_rt {
    ::std::thread_local! {
        static CURRENT_ORIGIN: ::std::cell::Cell<Option<u64>> = const { ::std::cell::Cell::new(None) };
        static PANIC_ORIGIN: ::std::cell::Cell<Option<u64>> = const { ::std::cell::Cell::new(None) };
    }
    static NEXT_ORIGIN: ::std::sync::atomic::AtomicU64 = ::std::sync::atomic::AtomicU64::new(1);
    pub(super) fn origin() -> u64 { NEXT_ORIGIN.fetch_add(1, ::std::sync::atomic::Ordering::Relaxed) }
    pub(super) struct Origin(Option<u64>);
    impl Origin {
        pub(super) fn enter(origin: Option<u64>) -> Self { Self(CURRENT_ORIGIN.with(|c| c.replace(origin))) }
    }
    impl Drop for Origin {
        fn drop(&mut self) { CURRENT_ORIGIN.with(|c| c.set(self.0)); }
    }
    pub(super) fn is_origin(payload: &(dyn ::std::any::Any + Send), origin: u64) -> bool {
        PANIC_ORIGIN.with(|p| p.get()) == Some(origin)
    }
    pub(super) fn run(main: fn()) {
        ::std::panic::set_hook(::std::boxed::Box::new(|_| PANIC_ORIGIN.with(|p| p.set(CURRENT_ORIGIN.with(|c| c.get())))));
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
    let __zr_origin_0 = crate::zr_rt::Origin::enter(None);
    let mut xs: Vec<i32> = vec![3, 4];
    { let __zr_tmp_1 = 1; let __zr_tmp_2 = 2; let __zr_tmp_3 = &mut (xs); if 0usize > __zr_tmp_3.len() { panic!("index out of bounds"); } let mut __zr_tmp_4 = 0usize; __zr_tmp_3.splice(__zr_tmp_4..__zr_tmp_4, [__zr_tmp_1, __zr_tmp_2]); __zr_tmp_4 += 2;  };
    let more: Vec<i32> = vec![7, 8];
    { let __zr_tmp_5 = 2usize; let __zr_tmp_6 = 5; let __zr_tmp_7 = 6; let __zr_tmp_8 = &mut (xs); if __zr_tmp_5 > __zr_tmp_8.len() { panic!("index out of bounds"); } let mut __zr_tmp_9 = __zr_tmp_5; __zr_tmp_8.splice(__zr_tmp_9..__zr_tmp_9, [__zr_tmp_6, __zr_tmp_7]); __zr_tmp_9 += 2;  };
    { let __zr_tmp_10 = ((xs).len()); let __zr_tmp_11 = &(more); let __zr_tmp_12 = &mut (xs); if __zr_tmp_10 > __zr_tmp_12.len() { panic!("index out of bounds"); } let mut __zr_tmp_13 = __zr_tmp_10; __zr_tmp_12.splice(__zr_tmp_13..__zr_tmp_13, __zr_tmp_11.iter().cloned()); __zr_tmp_13 += __zr_tmp_11.len();  };
    { let __zr_tmp_14 = [0]; let __zr_tmp_15 = &mut (xs); if 0usize > __zr_tmp_15.len() { panic!("index out of bounds"); } let mut __zr_tmp_16 = 0usize; __zr_tmp_15.splice(__zr_tmp_16..__zr_tmp_16, __zr_tmp_14.iter().cloned()); __zr_tmp_16 += __zr_tmp_14.len();  };
    '__zr_blk_17: for n in (&(xs)).iter() {
        print!("{} ", (*n));
    }
    println!();
    let before: usize = (xs).capacity();
    println!("removed {} {} {}", ({ let __zr_tmp_18 = &mut (xs); if __zr_tmp_18.is_empty() { None } else { Some(__zr_tmp_18.remove(0)) } }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), { let __zr_tmp_19 = 2usize; let __zr_tmp_20 = &mut (xs); if __zr_tmp_19 >= __zr_tmp_20.len() { panic!("index out of bounds"); } __zr_tmp_20.remove(__zr_tmp_19) }, ({ let __zr_tmp_21 = &mut (xs); __zr_tmp_21.pop() }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    '__zr_blk_22: for n in (&(xs)).iter() {
        print!("{} ", (*n));
    }
    println!();
    println!("capacity {}", (xs).capacity() == before);
    { let __zr_tmp_23 = &mut (xs); __zr_tmp_23.clear();  };
    println!("empty {}", !({ let __zr_tmp_24 = &mut (xs); if __zr_tmp_24.is_empty() { None } else { Some(__zr_tmp_24.remove(0)) } }).is_some());
    { let __zr_tmp_25 = 1; let __zr_tmp_26 = &mut (xs); if 0usize > __zr_tmp_26.len() { panic!("index out of bounds"); } __zr_tmp_26.insert(0usize, __zr_tmp_25);  };
    println!("single {} {}", ({ let __zr_tmp_27 = &mut (xs); if __zr_tmp_27.is_empty() { None } else { Some(__zr_tmp_27.remove(0)) } }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), !({ let __zr_tmp_28 = &mut (xs); if __zr_tmp_28.is_empty() { None } else { Some(__zr_tmp_28.remove(0)) } }).is_some());
    { let __zr_tmp_29 = 0usize; let __zr_tmp_30 = 9; let __zr_tmp_31 = &mut (xs); if __zr_tmp_29 > __zr_tmp_31.len() { panic!("index out of bounds"); } __zr_tmp_31.insert(__zr_tmp_29, __zr_tmp_30);  };
    println!("insert-empty {} {}", { let __zr_tmp_32 = 0usize; let __zr_tmp_33 = &mut (xs); if __zr_tmp_32 >= __zr_tmp_33.len() { panic!("index out of bounds"); } __zr_tmp_33.remove(__zr_tmp_32) }, ((xs).len()));
    let (value, err) = {
        let __zr_origin_34 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_36 = crate::zr_rt::Origin::enter(Some(__zr_origin_34));
            '__zr_blk_37: {
                break '__zr_blk_37 ({ let __zr_tmp_38 = 0usize; let __zr_tmp_39 = &mut (xs); if __zr_tmp_38 >= __zr_tmp_39.len() { panic!("index out of bounds"); } __zr_tmp_39.remove(__zr_tmp_38) });
            }
        })) {
            Ok(__zr_tmp_40) => {
                (Some(__zr_tmp_40), None)
            },
            Err(__zr_tmp_41) => {
                if !crate::zr_rt::is_origin(__zr_tmp_41.as_ref(), __zr_origin_34) { ::std::panic::resume_unwind(__zr_tmp_41); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_41.as_ref()) }))
            },
        }
    };
    println!("bounds {} {}", !(value).is_some(), (err).is_some());
    let mut words: Vec<String> = vec![String::from("c")];
    { let __zr_tmp_42 = String::from("d"); let __zr_tmp_43 = String::from("e"); let __zr_tmp_44 = &mut (words); __zr_tmp_44.extend([__zr_tmp_42, __zr_tmp_43]);  };
    { let __zr_tmp_45 = String::from("a"); let __zr_tmp_46 = String::from("b"); let __zr_tmp_47 = &mut (words); if 0usize > __zr_tmp_47.len() { panic!("index out of bounds"); } let mut __zr_tmp_48 = 0usize; __zr_tmp_47.splice(__zr_tmp_48..__zr_tmp_48, [__zr_tmp_45, __zr_tmp_46]); __zr_tmp_48 += 2;  };
    { let __zr_tmp_49 = 2usize; let __zr_tmp_50 = [String::from("middle")]; let __zr_tmp_51 = &mut (words); if __zr_tmp_49 > __zr_tmp_51.len() { panic!("index out of bounds"); } let mut __zr_tmp_52 = __zr_tmp_49; __zr_tmp_51.splice(__zr_tmp_52..__zr_tmp_52, __zr_tmp_50.iter().cloned()); __zr_tmp_52 += __zr_tmp_50.len();  };
    println!("words {} {} {}", ({ let __zr_tmp_53 = &mut (words); if __zr_tmp_53.is_empty() { None } else { Some(__zr_tmp_53.remove(0)) } }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), { let __zr_tmp_54 = 1usize; let __zr_tmp_55 = &mut (words); if __zr_tmp_54 >= __zr_tmp_55.len() { panic!("index out of bounds"); } __zr_tmp_55.remove(__zr_tmp_54) }, ({ let __zr_tmp_56 = &mut (words); __zr_tmp_56.pop() }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let mut mixed: Vec<i32> = vec![3, 4];
    { let __zr_tmp_57 = 1; let __zr_tmp_58 = [2]; let __zr_tmp_59 = &mut (mixed); if 0usize > __zr_tmp_59.len() { panic!("index out of bounds"); } let mut __zr_tmp_60 = 0usize; __zr_tmp_59.insert(__zr_tmp_60, __zr_tmp_57); __zr_tmp_60 += 1; __zr_tmp_59.splice(__zr_tmp_60..__zr_tmp_60, __zr_tmp_58.iter().cloned()); __zr_tmp_60 += __zr_tmp_58.len();  };
    { let __zr_tmp_61 = 2usize; let __zr_tmp_62 = 7; let __zr_tmp_63 = [8, 9]; let __zr_tmp_64 = 10; let __zr_tmp_65 = &mut (mixed); if __zr_tmp_61 > __zr_tmp_65.len() { panic!("index out of bounds"); } let mut __zr_tmp_66 = __zr_tmp_61; __zr_tmp_65.insert(__zr_tmp_66, __zr_tmp_62); __zr_tmp_66 += 1; __zr_tmp_65.splice(__zr_tmp_66..__zr_tmp_66, __zr_tmp_63.iter().cloned()); __zr_tmp_66 += __zr_tmp_63.len(); __zr_tmp_65.insert(__zr_tmp_66, __zr_tmp_64); __zr_tmp_66 += 1;  };
    println!("mixed {} {} {} {} {} {}", (mixed)[(0) as usize], (mixed)[(1) as usize], (mixed)[(2) as usize], (mixed)[(3) as usize], (mixed)[(4) as usize], (mixed)[(5) as usize]);
}
