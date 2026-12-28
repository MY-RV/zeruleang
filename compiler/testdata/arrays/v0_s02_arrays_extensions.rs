#![forbid(unsafe_code)]
// Generado por zer desde v0_s02_arrays_extensions.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

pub(crate) trait ZrErrorTrait: 'static {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait>;
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait;
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait;
    fn errmsg(&self) -> String;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn ZrErrorTrait> {
    fn clone(&self) -> Self { self.__zr_clone_error() }
}
impl ZrErrorTrait for ::std::boxed::Box<dyn ZrErrorTrait> {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait> { ZrErrorTrait::__zr_clone_error(&**self) }
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait { &**self }
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait { &mut **self }
    fn errmsg(&self) -> String { ZrErrorTrait::errmsg(&**self) }
}
pub(crate) type ZrError = ::std::boxed::Box<dyn ZrErrorTrait>;
#[derive(Clone)]
struct ZrBasicError(String);
impl ZrErrorTrait for ZrBasicError {
    fn __zr_clone_error(&self) -> ZrError { ::std::boxed::Box::new(self.clone()) }
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait { self }
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait { self }
    fn errmsg(&self) -> String { self.0.clone() }
}
impl ::std::convert::From<String> for ZrError {
    fn from(message: String) -> Self { ::std::boxed::Box::new(ZrBasicError(message)) }
}
impl ::std::fmt::Display for dyn ZrErrorTrait {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { f.write_str(&self.errmsg()) }
}
impl ::std::fmt::Debug for dyn ZrErrorTrait {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { ::std::fmt::Display::fmt(self, f) }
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
    pub(super) fn is_arithmetic_origin(payload: &(dyn ::std::any::Any + Send), origin: u64) -> bool {
        let native = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied());
        PANIC_ORIGIN.with(|p| p.get()) == Some(origin) && native.is_some_and(|message| {
            message.starts_with("attempt to ") && (message.ends_with("with overflow") || message.ends_with("by zero") || message.ends_with("divisor of zero"))
        })
    }
    pub(super) fn caught_error(payload: ::std::boxed::Box<dyn ::std::any::Any + Send>) -> super::ZrError {
        super::ZrError::from(message(payload.as_ref()))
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
    { let __zr_tmp_11 = ((xs).len()); let __zr_tmp_12 = &(more); let __zr_tmp_13 = &mut (xs); if __zr_tmp_11 > __zr_tmp_13.len() { panic!("index out of bounds"); } let mut __zr_tmp_14 = __zr_tmp_11; __zr_tmp_13.splice(__zr_tmp_14..__zr_tmp_14, __zr_tmp_12.iter().copied()); __zr_tmp_14 += __zr_tmp_12.len();  };
    { let __zr_tmp_15 = [0]; let __zr_tmp_16 = &mut (xs); if 0usize > __zr_tmp_16.len() { panic!("index out of bounds"); } let mut __zr_tmp_17 = 0usize; let __zr_tmp_18 = __zr_tmp_15.len(); __zr_tmp_16.splice(__zr_tmp_17..__zr_tmp_17, __zr_tmp_15); __zr_tmp_17 += __zr_tmp_18;  };
    '__zr_blk_19: for n in (&(xs)).iter() {
        print!("{} ", (*n));
    }
    println!();
    let before: usize = (xs).capacity();
    println!("removed {} {} {}", { let __zr_tmp_20 = &mut (xs); (if __zr_tmp_20.is_empty() { None } else { Some(__zr_tmp_20.remove(0)) }).expect("arreglo vacío: usa tryPopStart()") }, { let __zr_tmp_21 = 2usize; let __zr_tmp_22 = &mut (xs); if __zr_tmp_21 >= __zr_tmp_22.len() { panic!("index out of bounds"); } __zr_tmp_22.remove(__zr_tmp_21) }, { let __zr_tmp_23 = &mut (xs); __zr_tmp_23.pop().expect("arreglo vacío: usa tryPop()") });
    '__zr_blk_24: for n in (&(xs)).iter() {
        print!("{} ", (*n));
    }
    println!();
    println!("capacity {}", (xs).capacity() == before);
    { let __zr_tmp_25 = &mut (xs); __zr_tmp_25.clear();  };
    let (_, emptyErr) = (match { let __zr_tmp_26 = &mut (xs); (if __zr_tmp_26.is_empty() { None } else { Some(__zr_tmp_26.remove(0)) }).ok_or_else(|| ZrError::from(String::from("arreglo vacío: comprueba len()"))) } { ::std::result::Result::Ok(__zr_value_27) => (Some(__zr_value_27), None), ::std::result::Result::Err(__zr_error_28) => (None, Some(__zr_error_28)) });
    println!("empty {}", (emptyErr).is_some());
    { let __zr_tmp_29 = 1; let __zr_tmp_30 = &mut (xs); if 0usize > __zr_tmp_30.len() { panic!("index out of bounds"); } __zr_tmp_30.insert(0usize, __zr_tmp_29);  };
    let single: i32 = { let __zr_tmp_31 = &mut (xs); (if __zr_tmp_31.is_empty() { None } else { Some(__zr_tmp_31.remove(0)) }).expect("arreglo vacío: usa tryPopStart()") };
    let (_, singleErr) = (match { let __zr_tmp_32 = &mut (xs); (if __zr_tmp_32.is_empty() { None } else { Some(__zr_tmp_32.remove(0)) }).ok_or_else(|| ZrError::from(String::from("arreglo vacío: comprueba len()"))) } { ::std::result::Result::Ok(__zr_value_33) => (Some(__zr_value_33), None), ::std::result::Result::Err(__zr_error_34) => (None, Some(__zr_error_34)) });
    println!("single {} {}", single, (singleErr).is_some());
    { let __zr_tmp_35 = 0usize; let __zr_tmp_36 = 9; let __zr_tmp_37 = &mut (xs); if __zr_tmp_35 > __zr_tmp_37.len() { panic!("index out of bounds"); } __zr_tmp_37.insert(__zr_tmp_35, __zr_tmp_36);  };
    println!("insert-empty {} {}", { let __zr_tmp_38 = 0usize; let __zr_tmp_39 = &mut (xs); if __zr_tmp_38 >= __zr_tmp_39.len() { panic!("index out of bounds"); } __zr_tmp_39.remove(__zr_tmp_38) }, ((xs).len()));
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_41: {
                let (value, err) = (match {
                    let __zr_origin_42 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_44 = crate::zr_rt::Origin::enter(Some(__zr_origin_42));
                        '__zr_blk_45: {
                            break '__zr_blk_45 ({ let __zr_tmp_46 = 0usize; let __zr_tmp_47 = &mut (xs); if __zr_tmp_46 >= __zr_tmp_47.len() { panic!("index out of bounds"); } __zr_tmp_47.remove(__zr_tmp_46) });
                        }
                    })) {
                        Ok(__zr_tmp_48) => {
                            ::std::result::Result::Ok(__zr_tmp_48)
                        },
                        Err(__zr_tmp_49) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_49.as_ref(), __zr_origin_42) { ::std::panic::resume_unwind(__zr_tmp_49); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_49))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_50) => (Some(__zr_value_50), None), ::std::result::Result::Err(__zr_error_51) => (None, Some(__zr_error_51)) });
            }
        })) {
            Ok(__zr_tmp_52) => {
                __zr_tmp_52
            },
            Err(__zr_tmp_53) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_53);
                '__zr_blk_41: {
                    println!("bounds");
                }
            },
        }
    };
    let mut words: Vec<String> = vec![String::from("c")];
    { let __zr_tmp_54 = String::from("d"); let __zr_tmp_55 = String::from("e"); let __zr_tmp_56 = &mut (words); __zr_tmp_56.extend([__zr_tmp_54, __zr_tmp_55]);  };
    { let __zr_tmp_57 = String::from("a"); let __zr_tmp_58 = String::from("b"); let __zr_tmp_59 = &mut (words); if 0usize > __zr_tmp_59.len() { panic!("index out of bounds"); } let mut __zr_tmp_60 = 0usize; __zr_tmp_59.splice(__zr_tmp_60..__zr_tmp_60, [__zr_tmp_57, __zr_tmp_58]); __zr_tmp_60 += 2;  };
    { let __zr_tmp_61 = 2usize; let __zr_tmp_62 = vec![String::from("middle")]; let __zr_tmp_63 = &mut (words); if __zr_tmp_61 > __zr_tmp_63.len() { panic!("index out of bounds"); } let mut __zr_tmp_64 = __zr_tmp_61; let __zr_tmp_65 = __zr_tmp_62.len(); __zr_tmp_63.splice(__zr_tmp_64..__zr_tmp_64, __zr_tmp_62); __zr_tmp_64 += __zr_tmp_65;  };
    println!("words {} {} {}", { let __zr_tmp_66 = &mut (words); (if __zr_tmp_66.is_empty() { None } else { Some(__zr_tmp_66.remove(0)) }).expect("arreglo vacío: usa tryPopStart()") }, { let __zr_tmp_67 = 1usize; let __zr_tmp_68 = &mut (words); if __zr_tmp_67 >= __zr_tmp_68.len() { panic!("index out of bounds"); } __zr_tmp_68.remove(__zr_tmp_67) }, { let __zr_tmp_69 = &mut (words); __zr_tmp_69.pop().expect("arreglo vacío: usa tryPop()") });
    let mut mixed: Vec<i32> = vec![3, 4];
    { let __zr_tmp_70 = 1; let __zr_tmp_71 = [2]; let __zr_tmp_72 = &mut (mixed); if 0usize > __zr_tmp_72.len() { panic!("index out of bounds"); } let mut __zr_tmp_73 = 0usize; __zr_tmp_72.insert(__zr_tmp_73, __zr_tmp_70); __zr_tmp_73 += 1; let __zr_tmp_74 = __zr_tmp_71.len(); __zr_tmp_72.splice(__zr_tmp_73..__zr_tmp_73, __zr_tmp_71); __zr_tmp_73 += __zr_tmp_74;  };
    { let __zr_tmp_75 = 2usize; let __zr_tmp_76 = 7; let __zr_tmp_77 = [8, 9]; let __zr_tmp_78 = 10; let __zr_tmp_79 = &mut (mixed); if __zr_tmp_75 > __zr_tmp_79.len() { panic!("index out of bounds"); } let mut __zr_tmp_80 = __zr_tmp_75; __zr_tmp_79.insert(__zr_tmp_80, __zr_tmp_76); __zr_tmp_80 += 1; let __zr_tmp_81 = __zr_tmp_77.len(); __zr_tmp_79.splice(__zr_tmp_80..__zr_tmp_80, __zr_tmp_77); __zr_tmp_80 += __zr_tmp_81; __zr_tmp_79.insert(__zr_tmp_80, __zr_tmp_78); __zr_tmp_80 += 1;  };
    println!("mixed {} {} {} {} {} {}", (mixed)[(0) as usize], (mixed)[(1) as usize], (mixed)[(2) as usize], (mixed)[(3) as usize], (mixed)[(4) as usize], (mixed)[(5) as usize]);
}
