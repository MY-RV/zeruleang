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
    ::std::thread_local! { static ARROW_ORIGIN: ::std::cell::Cell<Option<u64>> = const { ::std::cell::Cell::new(None) }; }
    pub(super) fn arrow_origin() -> Option<u64> { ARROW_ORIGIN.with(|c| c.take()) }
    pub(super) fn checked_arrow<T>(origin: u64, call: impl FnOnce() -> T) -> T {
        struct Restore(Option<u64>); impl Drop for Restore { fn drop(&mut self) { ARROW_ORIGIN.with(|c| c.set(self.0)); } }
        let _restore = Restore(ARROW_ORIGIN.with(|c| c.replace(Some(origin)))); call()
    }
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
    let __zr_call_origin_0 = crate::zr_rt::arrow_origin();
    let __zr_origin_1 = crate::zr_rt::Origin::enter(__zr_call_origin_0);
    let mut xs: Vec<i32> = vec![3, 4];
    { let __zr_tmp_2 = 1; let __zr_tmp_3 = 2; let __zr_tmp_4 = &mut (xs); if 0usize > __zr_tmp_4.len() { panic!("index out of bounds"); } let mut __zr_tmp_5 = 0usize; __zr_tmp_4.splice(__zr_tmp_5..__zr_tmp_5, [__zr_tmp_2, __zr_tmp_3]); __zr_tmp_5 += 2;  };
    let more: Vec<i32> = vec![7, 8];
    { let __zr_tmp_6 = 2usize; let __zr_tmp_7 = 5; let __zr_tmp_8 = 6; let __zr_tmp_9 = &mut (xs); if __zr_tmp_6 > __zr_tmp_9.len() { panic!("index out of bounds"); } let mut __zr_tmp_10 = __zr_tmp_6; __zr_tmp_9.splice(__zr_tmp_10..__zr_tmp_10, [__zr_tmp_7, __zr_tmp_8]); __zr_tmp_10 += 2;  };
    { let __zr_tmp_11 = ((xs).len()); let __zr_tmp_12 = &(more); let __zr_tmp_13 = &mut (xs); if __zr_tmp_11 > __zr_tmp_13.len() { panic!("index out of bounds"); } let mut __zr_tmp_14 = __zr_tmp_11; __zr_tmp_13.splice(__zr_tmp_14..__zr_tmp_14, __zr_tmp_12.iter().cloned()); __zr_tmp_14 += __zr_tmp_12.len();  };
    { let __zr_tmp_15 = [0]; let __zr_tmp_16 = &mut (xs); if 0usize > __zr_tmp_16.len() { panic!("index out of bounds"); } let mut __zr_tmp_17 = 0usize; __zr_tmp_16.splice(__zr_tmp_17..__zr_tmp_17, __zr_tmp_15.iter().cloned()); __zr_tmp_17 += __zr_tmp_15.len();  };
    '__zr_blk_18: for n in (&(xs)).iter() {
        print!("{} ", (*n));
    }
    println!();
    let before: usize = (xs).capacity();
    println!("removed {} {} {}", ({ let __zr_tmp_19 = &mut (xs); if __zr_tmp_19.is_empty() { None } else { Some(__zr_tmp_19.remove(0)) } }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), { let __zr_tmp_20 = 2usize; let __zr_tmp_21 = &mut (xs); if __zr_tmp_20 >= __zr_tmp_21.len() { panic!("index out of bounds"); } __zr_tmp_21.remove(__zr_tmp_20) }, ({ let __zr_tmp_22 = &mut (xs); __zr_tmp_22.pop() }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    '__zr_blk_23: for n in (&(xs)).iter() {
        print!("{} ", (*n));
    }
    println!();
    println!("capacity {}", (xs).capacity() == before);
    { let __zr_tmp_24 = &mut (xs); __zr_tmp_24.clear();  };
    println!("empty {}", !({ let __zr_tmp_25 = &mut (xs); if __zr_tmp_25.is_empty() { None } else { Some(__zr_tmp_25.remove(0)) } }).is_some());
    { let __zr_tmp_26 = 1; let __zr_tmp_27 = &mut (xs); if 0usize > __zr_tmp_27.len() { panic!("index out of bounds"); } __zr_tmp_27.insert(0usize, __zr_tmp_26);  };
    println!("single {} {}", ({ let __zr_tmp_28 = &mut (xs); if __zr_tmp_28.is_empty() { None } else { Some(__zr_tmp_28.remove(0)) } }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), !({ let __zr_tmp_29 = &mut (xs); if __zr_tmp_29.is_empty() { None } else { Some(__zr_tmp_29.remove(0)) } }).is_some());
    { let __zr_tmp_30 = 0usize; let __zr_tmp_31 = 9; let __zr_tmp_32 = &mut (xs); if __zr_tmp_30 > __zr_tmp_32.len() { panic!("index out of bounds"); } __zr_tmp_32.insert(__zr_tmp_30, __zr_tmp_31);  };
    println!("insert-empty {} {}", { let __zr_tmp_33 = 0usize; let __zr_tmp_34 = &mut (xs); if __zr_tmp_33 >= __zr_tmp_34.len() { panic!("index out of bounds"); } __zr_tmp_34.remove(__zr_tmp_33) }, ((xs).len()));
    let (value, err) = {
        let __zr_origin_35 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_37 = crate::zr_rt::Origin::enter(Some(__zr_origin_35));
            '__zr_blk_38: {
                break '__zr_blk_38 ({ let __zr_tmp_39 = 0usize; let __zr_tmp_40 = &mut (xs); if __zr_tmp_39 >= __zr_tmp_40.len() { panic!("index out of bounds"); } __zr_tmp_40.remove(__zr_tmp_39) });
            }
        })) {
            Ok(__zr_tmp_41) => {
                (Some(__zr_tmp_41), None)
            },
            Err(__zr_tmp_42) => {
                if !crate::zr_rt::is_origin(__zr_tmp_42.as_ref(), __zr_origin_35) { ::std::panic::resume_unwind(__zr_tmp_42); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_42.as_ref()) }))
            },
        }
    };
    println!("bounds {} {}", !(value).is_some(), (err).is_some());
    let mut words: Vec<String> = vec![String::from("c")];
    { let __zr_tmp_43 = String::from("d"); let __zr_tmp_44 = String::from("e"); let __zr_tmp_45 = &mut (words); __zr_tmp_45.extend([__zr_tmp_43, __zr_tmp_44]);  };
    { let __zr_tmp_46 = String::from("a"); let __zr_tmp_47 = String::from("b"); let __zr_tmp_48 = &mut (words); if 0usize > __zr_tmp_48.len() { panic!("index out of bounds"); } let mut __zr_tmp_49 = 0usize; __zr_tmp_48.splice(__zr_tmp_49..__zr_tmp_49, [__zr_tmp_46, __zr_tmp_47]); __zr_tmp_49 += 2;  };
    { let __zr_tmp_50 = 2usize; let __zr_tmp_51 = [String::from("middle")]; let __zr_tmp_52 = &mut (words); if __zr_tmp_50 > __zr_tmp_52.len() { panic!("index out of bounds"); } let mut __zr_tmp_53 = __zr_tmp_50; __zr_tmp_52.splice(__zr_tmp_53..__zr_tmp_53, __zr_tmp_51.iter().cloned()); __zr_tmp_53 += __zr_tmp_51.len();  };
    println!("words {} {} {}", ({ let __zr_tmp_54 = &mut (words); if __zr_tmp_54.is_empty() { None } else { Some(__zr_tmp_54.remove(0)) } }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), { let __zr_tmp_55 = 1usize; let __zr_tmp_56 = &mut (words); if __zr_tmp_55 >= __zr_tmp_56.len() { panic!("index out of bounds"); } __zr_tmp_56.remove(__zr_tmp_55) }, ({ let __zr_tmp_57 = &mut (words); __zr_tmp_57.pop() }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let mut mixed: Vec<i32> = vec![3, 4];
    { let __zr_tmp_58 = 1; let __zr_tmp_59 = [2]; let __zr_tmp_60 = &mut (mixed); if 0usize > __zr_tmp_60.len() { panic!("index out of bounds"); } let mut __zr_tmp_61 = 0usize; __zr_tmp_60.insert(__zr_tmp_61, __zr_tmp_58); __zr_tmp_61 += 1; __zr_tmp_60.splice(__zr_tmp_61..__zr_tmp_61, __zr_tmp_59.iter().cloned()); __zr_tmp_61 += __zr_tmp_59.len();  };
    { let __zr_tmp_62 = 2usize; let __zr_tmp_63 = 7; let __zr_tmp_64 = [8, 9]; let __zr_tmp_65 = 10; let __zr_tmp_66 = &mut (mixed); if __zr_tmp_62 > __zr_tmp_66.len() { panic!("index out of bounds"); } let mut __zr_tmp_67 = __zr_tmp_62; __zr_tmp_66.insert(__zr_tmp_67, __zr_tmp_63); __zr_tmp_67 += 1; __zr_tmp_66.splice(__zr_tmp_67..__zr_tmp_67, __zr_tmp_64.iter().cloned()); __zr_tmp_67 += __zr_tmp_64.len(); __zr_tmp_66.insert(__zr_tmp_67, __zr_tmp_65); __zr_tmp_67 += 1;  };
    println!("mixed {} {} {} {} {} {}", (mixed)[(0) as usize], (mixed)[(1) as usize], (mixed)[(2) as usize], (mixed)[(3) as usize], (mixed)[(4) as usize], (mixed)[(5) as usize]);
}
