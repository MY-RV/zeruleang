// Generado por zer desde checked_native_origin.zr. No editar.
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

fn outside() {
    let __zr_origin_0 = crate::zr_rt::Origin::enter(None);
    println!("{}", 1 / 0);
}

fn recursive(n: i32) -> i32 {
    let __zr_origin_1 = crate::zr_rt::Origin::enter(None);
    let mut __zr_tmp_2: Option<i32>;
    let mut __zr_tmp_3: Option<ZrError>;
    let mut __zr_tmp_4 = crate::zr_rt::Defers(::std::vec::Vec::new());
    let (__zr_tmp_5, __zr_tmp_6) = {
        let __zr_origin_7 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_9 = crate::zr_rt::Origin::enter(Some(__zr_origin_7));
            '__zr_blk_10: {
                if n == 0 {
                    __zr_tmp_4.0.push(::std::boxed::Box::new(move || unsafe {
                        let __zr_origin_11 = crate::zr_rt::Origin::enter(Some(__zr_origin_7));
                        println!("{}", 1 / 0);
                    }));
                    break '__zr_blk_10 0;
                }
                break '__zr_blk_10 recursive(n - 1);
            }
        })) {
            Ok(__zr_tmp_12) => {
                (Some(__zr_tmp_12), None)
            },
            Err(__zr_tmp_13) => {
                if !crate::zr_rt::is_origin(__zr_tmp_13.as_ref(), __zr_origin_7) { ::std::panic::resume_unwind(__zr_tmp_13); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_13.as_ref()) }))
            },
        }
    };
    __zr_tmp_2 = __zr_tmp_5;
    __zr_tmp_3 = __zr_tmp_6;
    if (__zr_tmp_3).is_some() {
        println!("no: recursión capturada");
    }
    return 1;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_origin_14 = crate::zr_rt::Origin::enter(None);
    let (value, err) = {
        let __zr_origin_15 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_17 = crate::zr_rt::Origin::enter(Some(__zr_origin_15));
            '__zr_blk_18: {
                let mut __zr_tmp_19 = crate::zr_rt::Defers(::std::vec::Vec::new());
                __zr_tmp_19.0.push(::std::boxed::Box::new(move || unsafe {
                    let __zr_origin_20 = crate::zr_rt::Origin::enter(Some(__zr_origin_15));
                    {
                        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                            '__zr_blk_22: {
                                outside();
                            }
                        })) {
                            Ok(__zr_tmp_23) => {
                                __zr_tmp_23
                            },
                            Err(__zr_tmp_24) => {
                                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_24.as_ref()) };
                                '__zr_blk_22: {
                                    println!("rescate secundario");
                                }
                            },
                        }
                    };
                }));
                __zr_tmp_19.0.push(::std::boxed::Box::new(move || unsafe {
                    let __zr_origin_25 = crate::zr_rt::Origin::enter(Some(__zr_origin_15));
                    println!("{}", 1 / 0);
                }));
                break '__zr_blk_18 7;
            }
        })) {
            Ok(__zr_tmp_26) => {
                (Some(__zr_tmp_26), None)
            },
            Err(__zr_tmp_27) => {
                if !crate::zr_rt::is_origin(__zr_tmp_27.as_ref(), __zr_origin_15) { ::std::panic::resume_unwind(__zr_tmp_27); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_27.as_ref()) }))
            },
        }
    };
    println!("{}: {}", (value).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_29: {
                let (result, calledErr) = {
                    let __zr_origin_30 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_32 = crate::zr_rt::Origin::enter(Some(__zr_origin_30));
                        '__zr_blk_33: {
                            let mut __zr_tmp_34 = crate::zr_rt::Defers(::std::vec::Vec::new());
                            __zr_tmp_34.0.push(::std::boxed::Box::new(move || unsafe {
                                let __zr_origin_35 = crate::zr_rt::Origin::enter(Some(__zr_origin_30));
                                println!("{}", 1 / 0);
                            }));
                            outside();
                            break '__zr_blk_33 1;
                        }
                    })) {
                        Ok(__zr_tmp_36) => {
                            (Some(__zr_tmp_36), None)
                        },
                        Err(__zr_tmp_37) => {
                            if !crate::zr_rt::is_origin(__zr_tmp_37.as_ref(), __zr_origin_30) { ::std::panic::resume_unwind(__zr_tmp_37); }
                            (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_37.as_ref()) }))
                        },
                    }
                };
                println!("no: llamada capturada");
            }
        })) {
            Ok(__zr_tmp_38) => {
                __zr_tmp_38
            },
            Err(__zr_tmp_39) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_39.as_ref()) };
                '__zr_blk_29: {
                    println!("llamada: {}", e);
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_41: {
                println!("{}", recursive(1));
            }
        })) {
            Ok(__zr_tmp_42) => {
                __zr_tmp_42
            },
            Err(__zr_tmp_43) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_43.as_ref()) };
                '__zr_blk_41: {
                    println!("recursión: {}", e);
                }
            },
        }
    };
    let (good, outerErr) = {
        let __zr_origin_44 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_46 = crate::zr_rt::Origin::enter(Some(__zr_origin_44));
            '__zr_blk_47: {
                let (nested, innerErr) = {
                    let __zr_origin_48 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_50 = crate::zr_rt::Origin::enter(Some(__zr_origin_48));
                        '__zr_blk_51: {
                            println!("{}", 1 / 0);
                            break '__zr_blk_51 1;
                        }
                    })) {
                        Ok(__zr_tmp_52) => {
                            (Some(__zr_tmp_52), None)
                        },
                        Err(__zr_tmp_53) => {
                            if !crate::zr_rt::is_origin(__zr_tmp_53.as_ref(), __zr_origin_48) { ::std::panic::resume_unwind(__zr_tmp_53); }
                            (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_53.as_ref()) }))
                        },
                    }
                };
                if (innerErr).is_some() {
                    println!("interior: {}", (innerErr).as_ref().unwrap());
                }
                break '__zr_blk_47 9;
            }
        })) {
            Ok(__zr_tmp_54) => {
                (Some(__zr_tmp_54), None)
            },
            Err(__zr_tmp_55) => {
                if !crate::zr_rt::is_origin(__zr_tmp_55.as_ref(), __zr_origin_44) { ::std::panic::resume_unwind(__zr_tmp_55); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_55.as_ref()) }))
            },
        }
    };
    if !(outerErr).is_some() {
        println!("{}", (good).unwrap() + 1);
    }
}
