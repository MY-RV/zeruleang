// Generado por zer desde failure_handling.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, unused_unsafe, arithmetic_overflow, unconditional_panic)]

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
        if let Some(e) = payload.downcast_ref::<Failure>() { return e.origin == Some(origin); }
        PANIC_ORIGIN.with(|p| p.get()) == Some(origin)
    }
    pub(super) struct Failure { pub message: ::std::string::String, pub origin: Option<u64> }
    pub(super) fn fail(message: &str, origin: Option<u64>) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string(), origin })
    }
    pub(super) fn run(main: fn()) {
        ::std::panic::set_hook(::std::boxed::Box::new(|_| PANIC_ORIGIN.with(|p| p.set(CURRENT_ORIGIN.with(|c| c.get())))));
        if let Err(error) = ::std::panic::catch_unwind(main) {
            eprintln!("limitación: {}", message(error.as_ref()));
            ::std::process::exit(1);
        }
    }
    pub(super) fn message(payload: &(dyn ::std::any::Any + Send)) -> ::std::string::String {
        if let Some(e) = payload.downcast_ref::<Failure>() { return e.message.clone(); }
        let message = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap_or("fallo de la máquina");
        if message.contains("overflow") { "overflow entero".to_string() }
        else if message.contains("divide by zero") || message.contains("divisor of zero") { "división entera por cero".to_string() }
        else if message.contains("index out of bounds") { "índice fuera de rango".to_string() }
        else if message.contains("Option::unwrap()") { "valor vacío: revisa si es nil".to_string() }
        else { message.to_string() }
    }
    pub(super) struct Defers<'a>(pub ::std::vec::Vec<::std::boxed::Box<dyn FnOnce() + 'a>>);
    impl Drop for Defers<'_> {
        fn drop(&mut self) {
            let unwinding = ::std::thread::panicking();
            let original_origin = PANIC_ORIGIN.with(|p| p.get());
            let mut failure = None;
            while let Some(action) = self.0.pop() {
                if let Err(error) = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(action)) {
                    failure = Some((error, PANIC_ORIGIN.with(|p| p.get())));
                }
            }
            if unwinding { PANIC_ORIGIN.with(|p| p.set(original_origin)); }
            else if let Some((error, origin)) = failure {
                PANIC_ORIGIN.with(|p| p.set(origin));
                ::std::panic::resume_unwind(error);
            }
        }
    }
}

fn risky() -> i32 {
    let __zr_origin_0 = crate::zr_rt::Origin::enter(None);
    crate::zr_rt::fail(&(ZrError { msg: ("falló").to_string() }).to_string(), None);
}

fn calleeOverflow() -> i32 {
    let __zr_origin_1 = crate::zr_rt::Origin::enter(None);
    let n: i32 = 2147483647;
    return n + 1;
}

fn rescued() -> i32 {
    let __zr_origin_2 = crate::zr_rt::Origin::enter(None);
    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
        let mut __zr_tmp_4 = crate::zr_rt::Defers(::std::vec::Vec::new());
        __zr_tmp_4.0.push(::std::boxed::Box::new(move || unsafe {
            let __zr_origin_5 = crate::zr_rt::Origin::enter(None);
            println!("limpieza función");
        }));
        crate::zr_rt::fail(&("función").to_string(), None);
    })) {
        Ok(__zr_tmp_6) => {
            unreachable!()
        },
        Err(__zr_tmp_7) => {
            let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_7.as_ref()) };
            let mut __zr_tmp_8 = crate::zr_rt::Defers(::std::vec::Vec::new());
            let __zr_tmp_9 = &raw mut e;
            __zr_tmp_8.0.push(::std::boxed::Box::new(move || unsafe {
                let __zr_origin_10 = crate::zr_rt::Origin::enter(None);
                println!("limpieza handler: {}", (*__zr_tmp_9));
            }));
            return 6;
        },
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_origin_11 = crate::zr_rt::Origin::enter(None);
    let mut __zr_tmp_12: i32;
    let mut __zr_tmp_13: i32;
    let mut __zr_tmp_14: Option<i32>;
    let mut __zr_tmp_15: Option<ZrError>;
    let mut __zr_tmp_16: Option<i32>;
    let mut __zr_tmp_17: Option<ZrError>;
    let mut __zr_tmp_18: Option<i32>;
    let mut __zr_tmp_19: Option<ZrError>;
    let mut __zr_tmp_20: Option<i32>;
    let mut __zr_tmp_21: Option<ZrError>;
    let mut __zr_tmp_22 = crate::zr_rt::Defers(::std::vec::Vec::new());
    println!("{}", rescued());
    __zr_tmp_12 = 1;
    let __zr_tmp_23 = &raw mut __zr_tmp_12;
    __zr_tmp_22.0.push(::std::boxed::Box::new(move || unsafe {
        let __zr_origin_24 = crate::zr_rt::Origin::enter(None);
        println!("final {}", (*__zr_tmp_23));
    }));
    __zr_tmp_12 = 2;
    __zr_tmp_13 = {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_26: {
                let mut __zr_tmp_27 = crate::zr_rt::Defers(::std::vec::Vec::new());
                __zr_tmp_27.0.push(::std::boxed::Box::new(move || unsafe {
                    let __zr_origin_28 = crate::zr_rt::Origin::enter(None);
                    println!("limpiar");
                }));
                break '__zr_blk_26 risky();
            }
        })) {
            Ok(__zr_tmp_29) => {
                __zr_tmp_29
            },
            Err(__zr_tmp_30) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_30.as_ref()) };
                '__zr_blk_26: {
                    let mut __zr_tmp_31 = crate::zr_rt::Defers(::std::vec::Vec::new());
                    println!("{}", e);
                    break '__zr_blk_26 5;
                }
            },
        }
    };
    println!("{}", __zr_tmp_13);
    let (__zr_tmp_32, __zr_tmp_33) = {
        let __zr_origin_34 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_36 = crate::zr_rt::Origin::enter(Some(__zr_origin_34));
            '__zr_blk_37: {
                break '__zr_blk_37 3 * 4;
            }
        })) {
            Ok(__zr_tmp_38) => {
                (Some(__zr_tmp_38), None)
            },
            Err(__zr_tmp_39) => {
                if !crate::zr_rt::is_origin(__zr_tmp_39.as_ref(), __zr_origin_34) { ::std::panic::resume_unwind(__zr_tmp_39); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_39.as_ref()) }))
            },
        }
    };
    __zr_tmp_14 = __zr_tmp_32;
    __zr_tmp_15 = __zr_tmp_33;
    if !(__zr_tmp_15).is_some() {
        println!("{}", (__zr_tmp_14).unwrap() + 1);
    }
    let (__zr_tmp_40, __zr_tmp_41) = {
        let __zr_origin_42 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_44 = crate::zr_rt::Origin::enter(Some(__zr_origin_42));
            '__zr_blk_45: {
                let max: i32 = 2147483647;
                break '__zr_blk_45 max + 1;
            }
        })) {
            Ok(__zr_tmp_46) => {
                (Some(__zr_tmp_46), None)
            },
            Err(__zr_tmp_47) => {
                if !crate::zr_rt::is_origin(__zr_tmp_47.as_ref(), __zr_origin_42) { ::std::panic::resume_unwind(__zr_tmp_47); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_47.as_ref()) }))
            },
        }
    };
    __zr_tmp_16 = __zr_tmp_40;
    __zr_tmp_17 = __zr_tmp_41;
    println!("{}: {}", (__zr_tmp_16).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (__zr_tmp_17).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (__zr_tmp_48, __zr_tmp_49) = {
        let __zr_origin_50 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_52 = crate::zr_rt::Origin::enter(Some(__zr_origin_50));
            '__zr_blk_53: {
                let zero: i32 = 0;
                break '__zr_blk_53 10 / zero;
            }
        })) {
            Ok(__zr_tmp_54) => {
                (Some(__zr_tmp_54), None)
            },
            Err(__zr_tmp_55) => {
                if !crate::zr_rt::is_origin(__zr_tmp_55.as_ref(), __zr_origin_50) { ::std::panic::resume_unwind(__zr_tmp_55); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_55.as_ref()) }))
            },
        }
    };
    __zr_tmp_18 = __zr_tmp_48;
    __zr_tmp_19 = __zr_tmp_49;
    println!("{}: {}", (__zr_tmp_18).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (__zr_tmp_19).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (__zr_tmp_56, __zr_tmp_57) = {
        let __zr_origin_58 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_60 = crate::zr_rt::Origin::enter(Some(__zr_origin_58));
            '__zr_blk_61: {
                crate::zr_rt::fail(&("explícito").to_string(), Some(__zr_origin_58));
                break '__zr_blk_61 1;
            }
        })) {
            Ok(__zr_tmp_62) => {
                (Some(__zr_tmp_62), None)
            },
            Err(__zr_tmp_63) => {
                if !crate::zr_rt::is_origin(__zr_tmp_63.as_ref(), __zr_origin_58) { ::std::panic::resume_unwind(__zr_tmp_63); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_63.as_ref()) }))
            },
        }
    };
    __zr_tmp_20 = __zr_tmp_56;
    __zr_tmp_21 = __zr_tmp_57;
    println!("{}: {}", (__zr_tmp_20).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (__zr_tmp_21).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_65: {
                let (ignored, err5) = {
                    let __zr_origin_66 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_68 = crate::zr_rt::Origin::enter(Some(__zr_origin_66));
                        '__zr_blk_69: {
                            break '__zr_blk_69 calleeOverflow();
                        }
                    })) {
                        Ok(__zr_tmp_70) => {
                            (Some(__zr_tmp_70), None)
                        },
                        Err(__zr_tmp_71) => {
                            if !crate::zr_rt::is_origin(__zr_tmp_71.as_ref(), __zr_origin_66) { ::std::panic::resume_unwind(__zr_tmp_71); }
                            (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_71.as_ref()) }))
                        },
                    }
                };
                println!("no");
            }
        })) {
            Ok(__zr_tmp_72) => {
                __zr_tmp_72
            },
            Err(__zr_tmp_73) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_73.as_ref()) };
                '__zr_blk_65: {
                    println!("afuera: {}", e);
                }
            },
        }
    };
    '__zr_blk_74: for i in 0..2 {
        let mut __zr_tmp_75 = crate::zr_rt::Defers(::std::vec::Vec::new());
        let __zr_tmp_76 = &raw const i;
        __zr_tmp_75.0.push(::std::boxed::Box::new(move || unsafe {
            let __zr_origin_77 = crate::zr_rt::Origin::enter(None);
            println!("vuelta {}", (*__zr_tmp_76));
        }));
        println!("cuerpo {}", i);
    }
    {
        let mut __zr_tmp_78 = crate::zr_rt::Defers(::std::vec::Vec::new());
        'files: for i in 0..2 {
            '__zr_blk_79: for j in 0..2 {
                let name: String = format!("{}{}", i, j);
                let mut __zr_tmp_80 = name;
                __zr_tmp_78.0.push(::std::boxed::Box::new(move || unsafe {
                    let __zr_origin_81 = crate::zr_rt::Origin::enter(None);
                    println!("{}", __zr_tmp_80);
                }));
            }
        }
    }
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_83: {
                crate::zr_rt::fail(&("primero").to_string(), None);
            }
        })) {
            Ok(__zr_tmp_84) => {
                __zr_tmp_84
            },
            Err(__zr_tmp_85) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_85.as_ref()) };
                '__zr_blk_83: {
                    {
                        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                            '__zr_blk_87: {
                                crate::zr_rt::fail(&(e).to_string(), None);
                            }
                        })) {
                            Ok(__zr_tmp_88) => {
                                __zr_tmp_88
                            },
                            Err(__zr_tmp_89) => {
                                let mut other = ZrError { msg: crate::zr_rt::message(__zr_tmp_89.as_ref()) };
                                '__zr_blk_87: {
                                    println!("redisparo: {}", other);
                                }
                            },
                        }
                    };
                }
            },
        }
    };
    '__zr_blk_90: for i in 0..2 {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            if i == 0 {
                crate::zr_rt::fail(&("vuelta fallida").to_string(), None);
            }
            println!("sigue {}", i);
        })) {
            Ok(__zr_tmp_92) => {
                __zr_tmp_92
            },
            Err(__zr_tmp_93) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_93.as_ref()) };
                println!("{}", e);
            },
        }
    }
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_95: {
                let mut __zr_tmp_96: String;
                let mut __zr_tmp_97 = crate::zr_rt::Defers(::std::vec::Vec::new());
                __zr_tmp_96 = String::from("recurso");
                let __zr_tmp_98 = &raw mut __zr_tmp_96;
                __zr_tmp_97.0.push(::std::boxed::Box::new(move || unsafe {
                    let __zr_origin_99 = crate::zr_rt::Origin::enter(None);
                    println!("{}", (*__zr_tmp_98));
                }));
                crate::zr_rt::fail(&("local").to_string(), None);
            }
        })) {
            Ok(__zr_tmp_100) => {
                __zr_tmp_100
            },
            Err(__zr_tmp_101) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_101.as_ref()) };
                '__zr_blk_95: {
                    let mut __zr_tmp_102 = crate::zr_rt::Defers(::std::vec::Vec::new());
                    println!("{}", e);
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_104: {
                let mut __zr_tmp_105 = crate::zr_rt::Defers(::std::vec::Vec::new());
                __zr_tmp_105.0.push(::std::boxed::Box::new(move || unsafe {
                    let __zr_origin_106 = crate::zr_rt::Origin::enter(None);
                    crate::zr_rt::fail(&("último").to_string(), None);
                }));
                __zr_tmp_105.0.push(::std::boxed::Box::new(move || unsafe {
                    let __zr_origin_107 = crate::zr_rt::Origin::enter(None);
                    println!("segundo defer");
                    crate::zr_rt::fail(&("primero").to_string(), None);
                }));
            }
        })) {
            Ok(__zr_tmp_108) => {
                __zr_tmp_108
            },
            Err(__zr_tmp_109) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_109.as_ref()) };
                '__zr_blk_104: {
                    let mut __zr_tmp_110 = crate::zr_rt::Defers(::std::vec::Vec::new());
                    println!("{}", e);
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_112: {
                let mut __zr_tmp_113 = crate::zr_rt::Defers(::std::vec::Vec::new());
                __zr_tmp_113.0.push(::std::boxed::Box::new(move || unsafe {
                    let __zr_origin_114 = crate::zr_rt::Origin::enter(None);
                    crate::zr_rt::fail(&("secundario").to_string(), None);
                }));
                crate::zr_rt::fail(&("original").to_string(), None);
            }
        })) {
            Ok(__zr_tmp_115) => {
                __zr_tmp_115
            },
            Err(__zr_tmp_116) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_116.as_ref()) };
                '__zr_blk_112: {
                    let mut __zr_tmp_117 = crate::zr_rt::Defers(::std::vec::Vec::new());
                    println!("{}", e);
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            if true {
                crate::zr_rt::fail(&("rama").to_string(), None);
            }
        })) {
            Ok(__zr_tmp_119) => {
                __zr_tmp_119
            },
            Err(__zr_tmp_120) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_120.as_ref()) };
                println!("{}", e);
            },
        }
    }
    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
        match 1 {
            1 => {
                crate::zr_rt::fail(&("switch").to_string(), None);
            },
            _ => {
                println!("no");
            },
        }
    })) {
        Ok(__zr_tmp_122) => __zr_tmp_122,
        Err(__zr_tmp_123) => {
            let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_123.as_ref()) };
            '__zr_blk_124: {
                println!("{}", e);
            }
        },
    }
}
