#![forbid(unsafe_code)]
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
    let __zr_call_origin_0 = crate::zr_rt::arrow_origin();
    let __zr_origin_1 = crate::zr_rt::Origin::enter(__zr_call_origin_0);
    return {
        let __zr_origin_2 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_4 = crate::zr_rt::Origin::enter(Some(__zr_origin_2));
            '__zr_blk_5: {
                break '__zr_blk_5 40i64 + 2i64;
            }
        })) {
            Ok(__zr_tmp_6) => {
                (Some(__zr_tmp_6), None)
            },
            Err(__zr_tmp_7) => {
                if !crate::zr_rt::is_origin(__zr_tmp_7.as_ref(), __zr_origin_2) { ::std::panic::resume_unwind(__zr_tmp_7); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_7.as_ref()) }))
            },
        }
    };
}

fn calledIndex(xs: &[i32]) -> i32 {
    let __zr_call_origin_8 = crate::zr_rt::arrow_origin();
    let __zr_origin_9 = crate::zr_rt::Origin::enter(__zr_call_origin_8);
    return (xs)[(5) as usize];
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_call_origin_10 = crate::zr_rt::arrow_origin();
    let __zr_origin_11 = crate::zr_rt::Origin::enter(__zr_call_origin_10);
    let xs: Vec<i32> = vec![1];
    let (missing, err) = {
        let __zr_origin_12 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_14 = crate::zr_rt::Origin::enter(Some(__zr_origin_12));
            '__zr_blk_15: {
                break '__zr_blk_15 (xs)[(3) as usize];
            }
        })) {
            Ok(__zr_tmp_16) => {
                (Some(__zr_tmp_16), None)
            },
            Err(__zr_tmp_17) => {
                if !crate::zr_rt::is_origin(__zr_tmp_17.as_ref(), __zr_origin_12) { ::std::panic::resume_unwind(__zr_tmp_17); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_17.as_ref()) }))
            },
        }
    };
    println!("{}: {}", (missing).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (zero, err2) = {
        let __zr_origin_18 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_20 = crate::zr_rt::Origin::enter(Some(__zr_origin_18));
            '__zr_blk_21: {
                let divisor: i32 = 0;
                break '__zr_blk_21 1 / divisor;
            }
        })) {
            Ok(__zr_tmp_22) => {
                (Some(__zr_tmp_22), None)
            },
            Err(__zr_tmp_23) => {
                if !crate::zr_rt::is_origin(__zr_tmp_23.as_ref(), __zr_origin_18) { ::std::panic::resume_unwind(__zr_tmp_23); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_23.as_ref()) }))
            },
        }
    };
    println!("{}: {}", (zero).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err2).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (product, err3) = {
        let __zr_origin_24 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_26 = crate::zr_rt::Origin::enter(Some(__zr_origin_24));
            '__zr_blk_27: {
                let top: i8 = 127i8;
                break '__zr_blk_27 top * 2i8;
            }
        })) {
            Ok(__zr_tmp_28) => {
                (Some(__zr_tmp_28), None)
            },
            Err(__zr_tmp_29) => {
                if !crate::zr_rt::is_origin(__zr_tmp_29.as_ref(), __zr_origin_24) { ::std::panic::resume_unwind(__zr_tmp_29); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_29.as_ref()) }))
            },
        }
    };
    println!("{}: {}", (product).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err3).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (negative, err4) = {
        let __zr_origin_30 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_32 = crate::zr_rt::Origin::enter(Some(__zr_origin_30));
            '__zr_blk_33: {
                let low: i8 = -128i8;
                break '__zr_blk_33 -low;
            }
        })) {
            Ok(__zr_tmp_34) => {
                (Some(__zr_tmp_34), None)
            },
            Err(__zr_tmp_35) => {
                if !crate::zr_rt::is_origin(__zr_tmp_35.as_ref(), __zr_origin_30) { ::std::panic::resume_unwind(__zr_tmp_35); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_35.as_ref()) }))
            },
        }
    };
    println!("{}: {}", (negative).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err4).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (remainder, err5) = {
        let __zr_origin_36 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_38 = crate::zr_rt::Origin::enter(Some(__zr_origin_36));
            '__zr_blk_39: {
                break '__zr_blk_39 5 % 0;
            }
        })) {
            Ok(__zr_tmp_40) => {
                (Some(__zr_tmp_40), None)
            },
            Err(__zr_tmp_41) => {
                if !crate::zr_rt::is_origin(__zr_tmp_41.as_ref(), __zr_origin_36) { ::std::panic::resume_unwind(__zr_tmp_41); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_41.as_ref()) }))
            },
        }
    };
    println!("{}: {}", (remainder).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err5).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (changed, err6) = {
        let __zr_origin_42 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_44 = crate::zr_rt::Origin::enter(Some(__zr_origin_42));
            '__zr_blk_45: {
                let mut x: i8 = 127i8;
                x += 1i8;
                break '__zr_blk_45 x;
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
    println!("{}: {}", (changed).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err6).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_49: {
                let (a, b) = {
                    let __zr_origin_50 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_52 = crate::zr_rt::Origin::enter(Some(__zr_origin_50));
                        '__zr_blk_53: {
                            break '__zr_blk_53 calledIndex(&(xs));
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
                println!("no");
            }
        })) {
            Ok(__zr_tmp_56) => {
                __zr_tmp_56
            },
            Err(__zr_tmp_57) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_57.as_ref()) };
                '__zr_blk_49: {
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
        let __zr_origin_58 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_60 = crate::zr_rt::Origin::enter(Some(__zr_origin_58));
            '__zr_blk_61: {
                crate::zr_rt::fail(&("never").to_string(), Some(__zr_origin_58));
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
    println!("{}", (err8).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let value: i32 = {
        '__zr_blk_64: {
            if true {
                enum __zr_flow_65<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_65<(), i32> {
                    __zr_flow_65::Value({
                        return __zr_flow_65::Exit0(5);
                    })
                })) {
                    Ok(__zr_flow_65::Value(__zr_tmp_66)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_65::Exit0(__zr_tmp_66)) => {
                        break '__zr_blk_64 __zr_tmp_66;
                    },
                    Err(__zr_tmp_67) => {
                        let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_67.as_ref()) };
                        break '__zr_blk_64 0;
                    },
                }
            } else {
                match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    crate::zr_rt::fail(&("no").to_string(), __zr_call_origin_10);
                })) {
                    Ok(__zr_tmp_69) => {
                        unreachable!()
                    },
                    Err(__zr_tmp_70) => {
                        let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_70.as_ref()) };
                        break '__zr_blk_64 0;
                    },
                }
            }
        }
    };
    println!("{}", value);
    let last: i32 = ('__zr_blk_71: {
    match 1 {
        1 => {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                {
                    crate::zr_rt::fail(&("valor").to_string(), __zr_call_origin_10);
                }
            })) {
                Ok(__zr_tmp_73) => {
                    unreachable!()
                },
                Err(__zr_tmp_74) => {
                    let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_74.as_ref()) };
                    break '__zr_blk_71 6;
                },
            }
        },
        _ => {
            enum __zr_flow_75<Value, Exit0> {
                Value(Value),
                Exit0(Exit0),
            }
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_75<(), i32> {
                __zr_flow_75::Value({
                    {
                        return __zr_flow_75::Exit0(0);
                    }
                })
            })) {
                Ok(__zr_flow_75::Value(__zr_tmp_76)) => {
                    unreachable!()
                },
                Ok(__zr_flow_75::Exit0(__zr_tmp_76)) => {
                    break '__zr_blk_71 __zr_tmp_76;
                },
                Err(__zr_tmp_77) => {
                    let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_77.as_ref()) };
                    break '__zr_blk_71 6;
                },
            }
        },
    }
});
    println!("{}", last);
}
