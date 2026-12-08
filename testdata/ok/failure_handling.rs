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
    let mut __zr_tmp_13 = crate::zr_rt::Defers(::std::vec::Vec::new());
    println!("{}", rescued());
    __zr_tmp_12 = 1;
    let __zr_tmp_14 = &raw mut __zr_tmp_12;
    __zr_tmp_13.0.push(::std::boxed::Box::new(move || unsafe {
        let __zr_origin_15 = crate::zr_rt::Origin::enter(None);
        println!("final {}", (*__zr_tmp_14));
    }));
    __zr_tmp_12 = 2;
    let value: i32 = {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_17: {
                let mut __zr_tmp_18 = crate::zr_rt::Defers(::std::vec::Vec::new());
                __zr_tmp_18.0.push(::std::boxed::Box::new(move || unsafe {
                    let __zr_origin_19 = crate::zr_rt::Origin::enter(None);
                    println!("limpiar");
                }));
                break '__zr_blk_17 risky();
            }
        })) {
            Ok(__zr_tmp_20) => {
                __zr_tmp_20
            },
            Err(__zr_tmp_21) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_21.as_ref()) };
                '__zr_blk_17: {
                    let mut __zr_tmp_22 = crate::zr_rt::Defers(::std::vec::Vec::new());
                    println!("{}", e);
                    break '__zr_blk_17 5;
                }
            },
        }
    };
    println!("{}", value);
    let (a, err) = {
        let __zr_origin_23 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_25 = crate::zr_rt::Origin::enter(Some(__zr_origin_23));
            '__zr_blk_26: {
                break '__zr_blk_26 3 * 4;
            }
        })) {
            Ok(__zr_tmp_27) => {
                (Some(__zr_tmp_27), None)
            },
            Err(__zr_tmp_28) => {
                if !crate::zr_rt::is_origin(__zr_tmp_28.as_ref(), __zr_origin_23) { ::std::panic::resume_unwind(__zr_tmp_28); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_28.as_ref()) }))
            },
        }
    };
    if !(err).is_some() {
        println!("{}", (a).unwrap() + 1);
    }
    let (b, err2) = {
        let __zr_origin_29 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_31 = crate::zr_rt::Origin::enter(Some(__zr_origin_29));
            '__zr_blk_32: {
                let max: i32 = 2147483647;
                break '__zr_blk_32 max + 1;
            }
        })) {
            Ok(__zr_tmp_33) => {
                (Some(__zr_tmp_33), None)
            },
            Err(__zr_tmp_34) => {
                if !crate::zr_rt::is_origin(__zr_tmp_34.as_ref(), __zr_origin_29) { ::std::panic::resume_unwind(__zr_tmp_34); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_34.as_ref()) }))
            },
        }
    };
    println!("{}: {}", (b).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err2).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (c, err3) = {
        let __zr_origin_35 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_37 = crate::zr_rt::Origin::enter(Some(__zr_origin_35));
            '__zr_blk_38: {
                let zero: i32 = 0;
                break '__zr_blk_38 10 / zero;
            }
        })) {
            Ok(__zr_tmp_39) => {
                (Some(__zr_tmp_39), None)
            },
            Err(__zr_tmp_40) => {
                if !crate::zr_rt::is_origin(__zr_tmp_40.as_ref(), __zr_origin_35) { ::std::panic::resume_unwind(__zr_tmp_40); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_40.as_ref()) }))
            },
        }
    };
    println!("{}: {}", (c).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err3).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (d, err4) = {
        let __zr_origin_41 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_43 = crate::zr_rt::Origin::enter(Some(__zr_origin_41));
            '__zr_blk_44: {
                crate::zr_rt::fail(&("explícito").to_string(), Some(__zr_origin_41));
                break '__zr_blk_44 1;
            }
        })) {
            Ok(__zr_tmp_45) => {
                (Some(__zr_tmp_45), None)
            },
            Err(__zr_tmp_46) => {
                if !crate::zr_rt::is_origin(__zr_tmp_46.as_ref(), __zr_origin_41) { ::std::panic::resume_unwind(__zr_tmp_46); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_46.as_ref()) }))
            },
        }
    };
    println!("{}: {}", (d).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err4).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_48: {
                let (ignored, err5) = {
                    let __zr_origin_49 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_51 = crate::zr_rt::Origin::enter(Some(__zr_origin_49));
                        '__zr_blk_52: {
                            break '__zr_blk_52 calleeOverflow();
                        }
                    })) {
                        Ok(__zr_tmp_53) => {
                            (Some(__zr_tmp_53), None)
                        },
                        Err(__zr_tmp_54) => {
                            if !crate::zr_rt::is_origin(__zr_tmp_54.as_ref(), __zr_origin_49) { ::std::panic::resume_unwind(__zr_tmp_54); }
                            (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_54.as_ref()) }))
                        },
                    }
                };
                println!("no");
            }
        })) {
            Ok(__zr_tmp_55) => {
                __zr_tmp_55
            },
            Err(__zr_tmp_56) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_56.as_ref()) };
                '__zr_blk_48: {
                    println!("afuera: {}", e);
                }
            },
        }
    };
    '__zr_blk_57: for i in 0..2 {
        let mut __zr_tmp_58 = crate::zr_rt::Defers(::std::vec::Vec::new());
        let __zr_tmp_59 = &raw const i;
        __zr_tmp_58.0.push(::std::boxed::Box::new(move || unsafe {
            let __zr_origin_60 = crate::zr_rt::Origin::enter(None);
            println!("vuelta {}", (*__zr_tmp_59));
        }));
        println!("cuerpo {}", i);
    }
    {
        let mut __zr_tmp_61 = crate::zr_rt::Defers(::std::vec::Vec::new());
        'files: for i in 0..2 {
            '__zr_blk_62: for j in 0..2 {
                let name: String = format!("{}{}", i, j);
                let mut __zr_tmp_63 = name;
                __zr_tmp_61.0.push(::std::boxed::Box::new(move || unsafe {
                    let __zr_origin_64 = crate::zr_rt::Origin::enter(None);
                    println!("{}", __zr_tmp_63);
                }));
            }
        }
    }
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_66: {
                crate::zr_rt::fail(&("primero").to_string(), None);
            }
        })) {
            Ok(__zr_tmp_67) => {
                __zr_tmp_67
            },
            Err(__zr_tmp_68) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_68.as_ref()) };
                '__zr_blk_66: {
                    {
                        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                            '__zr_blk_70: {
                                crate::zr_rt::fail(&(e).to_string(), None);
                            }
                        })) {
                            Ok(__zr_tmp_71) => {
                                __zr_tmp_71
                            },
                            Err(__zr_tmp_72) => {
                                let mut other = ZrError { msg: crate::zr_rt::message(__zr_tmp_72.as_ref()) };
                                '__zr_blk_70: {
                                    println!("redisparo: {}", other);
                                }
                            },
                        }
                    };
                }
            },
        }
    };
    '__zr_blk_73: for i in 0..2 {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            if i == 0 {
                crate::zr_rt::fail(&("vuelta fallida").to_string(), None);
            }
            println!("sigue {}", i);
        })) {
            Ok(__zr_tmp_75) => {
                __zr_tmp_75
            },
            Err(__zr_tmp_76) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_76.as_ref()) };
                println!("{}", e);
            },
        }
    }
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_78: {
                let mut __zr_tmp_79: String;
                let mut __zr_tmp_80 = crate::zr_rt::Defers(::std::vec::Vec::new());
                __zr_tmp_79 = String::from("recurso");
                let __zr_tmp_81 = &raw mut __zr_tmp_79;
                __zr_tmp_80.0.push(::std::boxed::Box::new(move || unsafe {
                    let __zr_origin_82 = crate::zr_rt::Origin::enter(None);
                    println!("{}", (*__zr_tmp_81));
                }));
                crate::zr_rt::fail(&("local").to_string(), None);
            }
        })) {
            Ok(__zr_tmp_83) => {
                __zr_tmp_83
            },
            Err(__zr_tmp_84) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_84.as_ref()) };
                '__zr_blk_78: {
                    let mut __zr_tmp_85 = crate::zr_rt::Defers(::std::vec::Vec::new());
                    println!("{}", e);
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_87: {
                let mut __zr_tmp_88 = crate::zr_rt::Defers(::std::vec::Vec::new());
                __zr_tmp_88.0.push(::std::boxed::Box::new(move || unsafe {
                    let __zr_origin_89 = crate::zr_rt::Origin::enter(None);
                    crate::zr_rt::fail(&("último").to_string(), None);
                }));
                __zr_tmp_88.0.push(::std::boxed::Box::new(move || unsafe {
                    let __zr_origin_90 = crate::zr_rt::Origin::enter(None);
                    println!("segundo defer");
                    crate::zr_rt::fail(&("primero").to_string(), None);
                }));
            }
        })) {
            Ok(__zr_tmp_91) => {
                __zr_tmp_91
            },
            Err(__zr_tmp_92) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_92.as_ref()) };
                '__zr_blk_87: {
                    let mut __zr_tmp_93 = crate::zr_rt::Defers(::std::vec::Vec::new());
                    println!("{}", e);
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_95: {
                let mut __zr_tmp_96 = crate::zr_rt::Defers(::std::vec::Vec::new());
                __zr_tmp_96.0.push(::std::boxed::Box::new(move || unsafe {
                    let __zr_origin_97 = crate::zr_rt::Origin::enter(None);
                    crate::zr_rt::fail(&("secundario").to_string(), None);
                }));
                crate::zr_rt::fail(&("original").to_string(), None);
            }
        })) {
            Ok(__zr_tmp_98) => {
                __zr_tmp_98
            },
            Err(__zr_tmp_99) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_99.as_ref()) };
                '__zr_blk_95: {
                    let mut __zr_tmp_100 = crate::zr_rt::Defers(::std::vec::Vec::new());
                    println!("{}", e);
                }
            },
        }
    };
    if true {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            crate::zr_rt::fail(&("rama").to_string(), None);
        })) {
            Ok(__zr_tmp_102) => {
                __zr_tmp_102
            },
            Err(__zr_tmp_103) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_103.as_ref()) };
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
        Ok(__zr_tmp_105) => __zr_tmp_105,
        Err(__zr_tmp_106) => {
            let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_106.as_ref()) };
            '__zr_blk_107: {
                println!("{}", e);
            }
        },
    }
}
