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
    let mut __zr_tmp_2 = crate::zr_rt::Defers(::std::vec::Vec::new());
    let (value, err) = {
        let __zr_origin_3 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_5 = crate::zr_rt::Origin::enter(Some(__zr_origin_3));
            '__zr_blk_6: {
                if n == 0 {
                    __zr_tmp_2.0.push(::std::boxed::Box::new(move || unsafe {
                        let __zr_origin_7 = crate::zr_rt::Origin::enter(Some(__zr_origin_3));
                        println!("{}", 1 / 0);
                    }));
                    break '__zr_blk_6 0;
                }
                break '__zr_blk_6 recursive(n - 1);
            }
        })) {
            Ok(__zr_tmp_8) => {
                (Some(__zr_tmp_8), None)
            },
            Err(__zr_tmp_9) => {
                if !crate::zr_rt::is_origin(__zr_tmp_9.as_ref(), __zr_origin_3) { ::std::panic::resume_unwind(__zr_tmp_9); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_9.as_ref()) }))
            },
        }
    };
    if (err).is_some() {
        println!("no: recursión capturada");
    }
    return 1;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_origin_10 = crate::zr_rt::Origin::enter(None);
    let (value, err) = {
        let __zr_origin_11 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_13 = crate::zr_rt::Origin::enter(Some(__zr_origin_11));
            '__zr_blk_14: {
                let mut __zr_tmp_15 = crate::zr_rt::Defers(::std::vec::Vec::new());
                __zr_tmp_15.0.push(::std::boxed::Box::new(move || unsafe {
                    let __zr_origin_16 = crate::zr_rt::Origin::enter(Some(__zr_origin_11));
                    {
                        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                            '__zr_blk_18: {
                                outside();
                            }
                        })) {
                            Ok(__zr_tmp_19) => {
                                __zr_tmp_19
                            },
                            Err(__zr_tmp_20) => {
                                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_20.as_ref()) };
                                '__zr_blk_18: {
                                    println!("rescate secundario");
                                }
                            },
                        }
                    };
                }));
                __zr_tmp_15.0.push(::std::boxed::Box::new(move || unsafe {
                    let __zr_origin_21 = crate::zr_rt::Origin::enter(Some(__zr_origin_11));
                    println!("{}", 1 / 0);
                }));
                break '__zr_blk_14 7;
            }
        })) {
            Ok(__zr_tmp_22) => {
                (Some(__zr_tmp_22), None)
            },
            Err(__zr_tmp_23) => {
                if !crate::zr_rt::is_origin(__zr_tmp_23.as_ref(), __zr_origin_11) { ::std::panic::resume_unwind(__zr_tmp_23); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_23.as_ref()) }))
            },
        }
    };
    println!("{}: {}", (value).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_25: {
                let (result, calledErr) = {
                    let __zr_origin_26 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_28 = crate::zr_rt::Origin::enter(Some(__zr_origin_26));
                        '__zr_blk_29: {
                            let mut __zr_tmp_30 = crate::zr_rt::Defers(::std::vec::Vec::new());
                            __zr_tmp_30.0.push(::std::boxed::Box::new(move || unsafe {
                                let __zr_origin_31 = crate::zr_rt::Origin::enter(Some(__zr_origin_26));
                                println!("{}", 1 / 0);
                            }));
                            outside();
                            break '__zr_blk_29 1;
                        }
                    })) {
                        Ok(__zr_tmp_32) => {
                            (Some(__zr_tmp_32), None)
                        },
                        Err(__zr_tmp_33) => {
                            if !crate::zr_rt::is_origin(__zr_tmp_33.as_ref(), __zr_origin_26) { ::std::panic::resume_unwind(__zr_tmp_33); }
                            (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_33.as_ref()) }))
                        },
                    }
                };
                println!("no: llamada capturada");
            }
        })) {
            Ok(__zr_tmp_34) => {
                __zr_tmp_34
            },
            Err(__zr_tmp_35) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_35.as_ref()) };
                '__zr_blk_25: {
                    println!("llamada: {}", e);
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_37: {
                println!("{}", recursive(1));
            }
        })) {
            Ok(__zr_tmp_38) => {
                __zr_tmp_38
            },
            Err(__zr_tmp_39) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_39.as_ref()) };
                '__zr_blk_37: {
                    println!("recursión: {}", e);
                }
            },
        }
    };
    let (good, outerErr) = {
        let __zr_origin_40 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_42 = crate::zr_rt::Origin::enter(Some(__zr_origin_40));
            '__zr_blk_43: {
                let (nested, innerErr) = {
                    let __zr_origin_44 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_46 = crate::zr_rt::Origin::enter(Some(__zr_origin_44));
                        '__zr_blk_47: {
                            println!("{}", 1 / 0);
                            break '__zr_blk_47 1;
                        }
                    })) {
                        Ok(__zr_tmp_48) => {
                            (Some(__zr_tmp_48), None)
                        },
                        Err(__zr_tmp_49) => {
                            if !crate::zr_rt::is_origin(__zr_tmp_49.as_ref(), __zr_origin_44) { ::std::panic::resume_unwind(__zr_tmp_49); }
                            (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_49.as_ref()) }))
                        },
                    }
                };
                if (innerErr).is_some() {
                    println!("interior: {}", (innerErr).as_ref().unwrap());
                }
                break '__zr_blk_43 9;
            }
        })) {
            Ok(__zr_tmp_50) => {
                (Some(__zr_tmp_50), None)
            },
            Err(__zr_tmp_51) => {
                if !crate::zr_rt::is_origin(__zr_tmp_51.as_ref(), __zr_origin_40) { ::std::panic::resume_unwind(__zr_tmp_51); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_51.as_ref()) }))
            },
        }
    };
    if !(outerErr).is_some() {
        println!("{}", (good).unwrap() + 1);
    }
}
