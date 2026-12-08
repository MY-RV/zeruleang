// Generado por zer desde checked_limits.zr. No editar.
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
}

fn wrapped() -> (Option<i64>, Option<ZrError>) {
    let __zr_origin_0 = crate::zr_rt::Origin::enter(None);
    return {
        let __zr_origin_1 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_3 = crate::zr_rt::Origin::enter(Some(__zr_origin_1));
            '__zr_blk_4: {
                break '__zr_blk_4 40i64 + 2i64;
            }
        })) {
            Ok(__zr_tmp_5) => {
                (Some(__zr_tmp_5), None)
            },
            Err(__zr_tmp_6) => {
                if !crate::zr_rt::is_origin(__zr_tmp_6.as_ref(), __zr_origin_1) { ::std::panic::resume_unwind(__zr_tmp_6); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_6.as_ref()) }))
            },
        }
    };
}

fn calledIndex(xs: &[i32]) -> i32 {
    let __zr_origin_7 = crate::zr_rt::Origin::enter(None);
    return (xs)[(5) as usize];
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_origin_8 = crate::zr_rt::Origin::enter(None);
    let xs: Vec<i32> = vec![1];
    let (missing, err) = {
        let __zr_origin_9 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_11 = crate::zr_rt::Origin::enter(Some(__zr_origin_9));
            '__zr_blk_12: {
                break '__zr_blk_12 (xs)[(3) as usize];
            }
        })) {
            Ok(__zr_tmp_13) => {
                (Some(__zr_tmp_13), None)
            },
            Err(__zr_tmp_14) => {
                if !crate::zr_rt::is_origin(__zr_tmp_14.as_ref(), __zr_origin_9) { ::std::panic::resume_unwind(__zr_tmp_14); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_14.as_ref()) }))
            },
        }
    };
    println!("{}: {}", (missing).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (zero, err2) = {
        let __zr_origin_15 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_17 = crate::zr_rt::Origin::enter(Some(__zr_origin_15));
            '__zr_blk_18: {
                break '__zr_blk_18 1 / 0;
            }
        })) {
            Ok(__zr_tmp_19) => {
                (Some(__zr_tmp_19), None)
            },
            Err(__zr_tmp_20) => {
                if !crate::zr_rt::is_origin(__zr_tmp_20.as_ref(), __zr_origin_15) { ::std::panic::resume_unwind(__zr_tmp_20); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_20.as_ref()) }))
            },
        }
    };
    println!("{}: {}", (zero).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err2).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (product, err3) = {
        let __zr_origin_21 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_23 = crate::zr_rt::Origin::enter(Some(__zr_origin_21));
            '__zr_blk_24: {
                let top: i8 = 127i8;
                break '__zr_blk_24 top * 2i8;
            }
        })) {
            Ok(__zr_tmp_25) => {
                (Some(__zr_tmp_25), None)
            },
            Err(__zr_tmp_26) => {
                if !crate::zr_rt::is_origin(__zr_tmp_26.as_ref(), __zr_origin_21) { ::std::panic::resume_unwind(__zr_tmp_26); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_26.as_ref()) }))
            },
        }
    };
    println!("{}: {}", (product).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err3).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (negative, err4) = {
        let __zr_origin_27 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_29 = crate::zr_rt::Origin::enter(Some(__zr_origin_27));
            '__zr_blk_30: {
                let low: i8 = -128i8;
                break '__zr_blk_30 -low;
            }
        })) {
            Ok(__zr_tmp_31) => {
                (Some(__zr_tmp_31), None)
            },
            Err(__zr_tmp_32) => {
                if !crate::zr_rt::is_origin(__zr_tmp_32.as_ref(), __zr_origin_27) { ::std::panic::resume_unwind(__zr_tmp_32); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_32.as_ref()) }))
            },
        }
    };
    println!("{}: {}", (negative).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err4).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (remainder, err5) = {
        let __zr_origin_33 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_35 = crate::zr_rt::Origin::enter(Some(__zr_origin_33));
            '__zr_blk_36: {
                break '__zr_blk_36 5 % 0;
            }
        })) {
            Ok(__zr_tmp_37) => {
                (Some(__zr_tmp_37), None)
            },
            Err(__zr_tmp_38) => {
                if !crate::zr_rt::is_origin(__zr_tmp_38.as_ref(), __zr_origin_33) { ::std::panic::resume_unwind(__zr_tmp_38); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_38.as_ref()) }))
            },
        }
    };
    println!("{}: {}", (remainder).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err5).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (changed, err6) = {
        let __zr_origin_39 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_41 = crate::zr_rt::Origin::enter(Some(__zr_origin_39));
            '__zr_blk_42: {
                let mut x: i8 = 127i8;
                x += 1i8;
                break '__zr_blk_42 x;
            }
        })) {
            Ok(__zr_tmp_43) => {
                (Some(__zr_tmp_43), None)
            },
            Err(__zr_tmp_44) => {
                if !crate::zr_rt::is_origin(__zr_tmp_44.as_ref(), __zr_origin_39) { ::std::panic::resume_unwind(__zr_tmp_44); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_44.as_ref()) }))
            },
        }
    };
    println!("{}: {}", (changed).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err6).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_46: {
                let (a, b) = {
                    let __zr_origin_47 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_49 = crate::zr_rt::Origin::enter(Some(__zr_origin_47));
                        '__zr_blk_50: {
                            break '__zr_blk_50 calledIndex(&(xs));
                        }
                    })) {
                        Ok(__zr_tmp_51) => {
                            (Some(__zr_tmp_51), None)
                        },
                        Err(__zr_tmp_52) => {
                            if !crate::zr_rt::is_origin(__zr_tmp_52.as_ref(), __zr_origin_47) { ::std::panic::resume_unwind(__zr_tmp_52); }
                            (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_52.as_ref()) }))
                        },
                    }
                };
                println!("no");
            }
        })) {
            Ok(__zr_tmp_53) => {
                __zr_tmp_53
            },
            Err(__zr_tmp_54) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_54.as_ref()) };
                '__zr_blk_46: {
                    println!("afuera: {}", e);
                }
            },
        }
    };
    let (wide, err7) = wrapped();
    if !(err7).is_some() {
        println!("{}", (wide).unwrap() + 1i64);
    }
    let (onlyRaise, err8) = {
        let __zr_origin_55 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_57 = crate::zr_rt::Origin::enter(Some(__zr_origin_55));
            '__zr_blk_58: {
                crate::zr_rt::fail(&("never").to_string(), Some(__zr_origin_55));
            }
        })) {
            Ok(__zr_tmp_59) => {
                (Some(__zr_tmp_59), None)
            },
            Err(__zr_tmp_60) => {
                if !crate::zr_rt::is_origin(__zr_tmp_60.as_ref(), __zr_origin_55) { ::std::panic::resume_unwind(__zr_tmp_60); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_60.as_ref()) }))
            },
        }
    };
    println!("{}", (err8).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let value: i32 = {
        '__zr_blk_61: {
            if true {
                enum __zr_flow_62<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_62<(), i32> {
                    __zr_flow_62::Value({
                        return __zr_flow_62::Exit0(5);
                    })
                })) {
                    Ok(__zr_flow_62::Value(__zr_tmp_63)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_62::Exit0(__zr_tmp_63)) => {
                        break '__zr_blk_61 __zr_tmp_63;
                    },
                    Err(__zr_tmp_64) => {
                        let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_64.as_ref()) };
                        break '__zr_blk_61 0;
                    },
                }
            } else {
                crate::zr_rt::fail(&("no").to_string(), None);
            }
        }
    };
    println!("{}", value);
    let last: i32 = ({
match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
    '__zr_blk_66: {
        match 1 {
            1 => {
                crate::zr_rt::fail(&("valor").to_string(), None);
            },
            _ => {
                break '__zr_blk_66 0;
            },
        }
    }
})) {
    Ok(__zr_tmp_67) => __zr_tmp_67,
    Err(__zr_tmp_68) => {
        let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_68.as_ref()) };
        '__zr_blk_66: {
            break '__zr_blk_66 6;
        }
    },
}
});
    println!("{}", last);
}
