#![forbid(unsafe_code)]
// Generado por zer desde v0_s12_rescue_checked.zr. No editar.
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

fn bad() -> bool {
    let __zr_call_origin_0 = crate::zr_rt::arrow_origin();
    let __zr_origin_1 = crate::zr_rt::Origin::enter(__zr_call_origin_0);
    crate::zr_rt::fail(&("header").to_string(), __zr_call_origin_0);
}

fn argFail() -> i8 {
    let __zr_call_origin_2 = crate::zr_rt::arrow_origin();
    let __zr_origin_3 = crate::zr_rt::Origin::enter(__zr_call_origin_2);
    crate::zr_rt::fail(&("argument").to_string(), __zr_call_origin_2);
}

fn boom(n: i8) -> i8 {
    let __zr_call_origin_4 = crate::zr_rt::arrow_origin();
    let __zr_origin_5 = crate::zr_rt::Origin::enter(__zr_call_origin_4);
    return n * 2i8;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_call_origin_6 = crate::zr_rt::arrow_origin();
    let __zr_origin_7 = crate::zr_rt::Origin::enter(__zr_call_origin_6);
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_9: {
                if bad() {
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        println!("unreachable");
                    })) {
                        Ok(__zr_tmp_11) => {
                            __zr_tmp_11
                        },
                        Err(__zr_tmp_12) => {
                            let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_12.as_ref()) };
                            println!("wrong condition rescue");
                        },
                    }
                }
            }
        })) {
            Ok(__zr_tmp_13) => {
                __zr_tmp_13
            },
            Err(__zr_tmp_14) => {
                let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_14.as_ref()) };
                '__zr_blk_9: {
                    println!("outer condition");
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_16: {
                if false {
                } else if bad() {
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    })) {
                        Ok(__zr_tmp_18) => {
                            __zr_tmp_18
                        },
                        Err(__zr_tmp_19) => {
                            let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_19.as_ref()) };
                            println!("wrong elif rescue");
                        },
                    }
                } else {
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    })) {
                        Ok(__zr_tmp_21) => {
                            __zr_tmp_21
                        },
                        Err(__zr_tmp_22) => {
                            let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_22.as_ref()) };
                            println!("wrong elif rescue");
                        },
                    }
                }
            }
        })) {
            Ok(__zr_tmp_23) => {
                __zr_tmp_23
            },
            Err(__zr_tmp_24) => {
                let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_24.as_ref()) };
                '__zr_blk_16: {
                    println!("outer elif");
                }
            },
        }
    };
    if true {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            crate::zr_rt::fail(&("body").to_string(), __zr_call_origin_6);
        })) {
            Ok(__zr_tmp_26) => {
                __zr_tmp_26
            },
            Err(__zr_tmp_27) => {
                let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_27.as_ref()) };
                println!("inner body");
            },
        }
    }
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_29: {
                '__zr_blk_30: while bad() {
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    })) {
                        Ok(__zr_tmp_32) => {
                            __zr_tmp_32
                        },
                        Err(__zr_tmp_33) => {
                            let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_33.as_ref()) };
                            println!("wrong loop rescue");
                        },
                    }
                }
            }
        })) {
            Ok(__zr_tmp_34) => {
                __zr_tmp_34
            },
            Err(__zr_tmp_35) => {
                let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_35.as_ref()) };
                '__zr_blk_29: {
                    println!("outer loop");
                }
            },
        }
    };
    '__zr_blk_36: for i in 0..1 {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            crate::zr_rt::fail(&("iteration").to_string(), __zr_call_origin_6);
        })) {
            Ok(__zr_tmp_38) => {
                __zr_tmp_38
            },
            Err(__zr_tmp_39) => {
                let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_39.as_ref()) };
                println!("inner loop");
            },
        }
    }
    let f: ::std::boxed::Box<dyn Fn(i8) -> i8 + '_> = ::std::boxed::Box::new(|n: i8| { let __zr_arrow_origin_40 = crate::zr_rt::arrow_origin(); let __zr_origin_41 = crate::zr_rt::Origin::enter(__zr_arrow_origin_40); n * 2i8 });
    let arg: ::std::boxed::Box<dyn Fn(i8) -> i8 + '_> = ::std::boxed::Box::new(|n: i8| { let __zr_arrow_origin_42 = crate::zr_rt::arrow_origin(); let __zr_origin_43 = crate::zr_rt::Origin::enter(__zr_arrow_origin_42); n });
    let (v, e) = {
        let __zr_origin_44 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_46 = crate::zr_rt::Origin::enter(Some(__zr_origin_44));
            '__zr_blk_47: {
                break '__zr_blk_47 ({ let __zr_callable_48 = &(f); let __zr_tmp_49 = (arg)(100i8); crate::zr_rt::checked_arrow(__zr_origin_44, || (__zr_callable_48)(__zr_tmp_49)) });
            }
        })) {
            Ok(__zr_tmp_50) => {
                (Some(__zr_tmp_50), None)
            },
            Err(__zr_tmp_51) => {
                if !crate::zr_rt::is_origin(__zr_tmp_51.as_ref(), __zr_origin_44) { ::std::panic::resume_unwind(__zr_tmp_51); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_51.as_ref()) }))
            },
        }
    };
    println!("{}", (v).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (e).is_some());
    let g: ::std::boxed::Box<dyn Fn(i8) -> i8 + '_> = ::std::boxed::Box::new(|n: i8| { let __zr_arrow_origin_52 = crate::zr_rt::arrow_origin(); let __zr_origin_53 = crate::zr_rt::Origin::enter(__zr_arrow_origin_52); boom(n) });
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_55: {
                let (_, err) = {
                    let __zr_origin_56 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_58 = crate::zr_rt::Origin::enter(Some(__zr_origin_56));
                        '__zr_blk_59: {
                            break '__zr_blk_59 ({ let __zr_callable_60 = &(g); let __zr_tmp_61 = 100i8; crate::zr_rt::checked_arrow(__zr_origin_56, || (__zr_callable_60)(__zr_tmp_61)) });
                        }
                    })) {
                        Ok(__zr_tmp_62) => {
                            (Some(__zr_tmp_62), None)
                        },
                        Err(__zr_tmp_63) => {
                            if !crate::zr_rt::is_origin(__zr_tmp_63.as_ref(), __zr_origin_56) { ::std::panic::resume_unwind(__zr_tmp_63); }
                            (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_63.as_ref()) }))
                        },
                    }
                };
                println!("wrong callee checked");
            }
        })) {
            Ok(__zr_tmp_64) => {
                __zr_tmp_64
            },
            Err(__zr_tmp_65) => {
                let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_65.as_ref()) };
                '__zr_blk_55: {
                    println!("outer callee");
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_67: {
                let (_, err) = {
                    let __zr_origin_68 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_70 = crate::zr_rt::Origin::enter(Some(__zr_origin_68));
                        '__zr_blk_71: {
                            break '__zr_blk_71 (f)(100i8);
                        }
                    })) {
                        Ok(__zr_tmp_72) => {
                            (Some(__zr_tmp_72), None)
                        },
                        Err(__zr_tmp_73) => {
                            if !crate::zr_rt::is_origin(__zr_tmp_73.as_ref(), __zr_origin_68) { ::std::panic::resume_unwind(__zr_tmp_73); }
                            (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_73.as_ref()) }))
                        },
                    }
                };
                println!("wrong block checked");
            }
        })) {
            Ok(__zr_tmp_74) => {
                __zr_tmp_74
            },
            Err(__zr_tmp_75) => {
                let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_75.as_ref()) };
                '__zr_blk_67: {
                    println!("outer block");
                }
            },
        }
    };
    let named: ::std::boxed::Box<dyn Fn(i8) -> i8 + '_> = ::std::boxed::Box::new(boom);
    let (_, namedErr) = {
        let __zr_origin_76 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_78 = crate::zr_rt::Origin::enter(Some(__zr_origin_76));
            '__zr_blk_79: {
                break '__zr_blk_79 ({ let __zr_callable_80 = &(named); let __zr_tmp_81 = 100i8; crate::zr_rt::checked_arrow(__zr_origin_76, || (__zr_callable_80)(__zr_tmp_81)) });
            }
        })) {
            Ok(__zr_tmp_82) => {
                (Some(__zr_tmp_82), None)
            },
            Err(__zr_tmp_83) => {
                if !crate::zr_rt::is_origin(__zr_tmp_83.as_ref(), __zr_origin_76) { ::std::panic::resume_unwind(__zr_tmp_83); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_83.as_ref()) }))
            },
        }
    };
    println!("{}", (namedErr).is_some());
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_85: {
                let (_, err) = {
                    let __zr_origin_86 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_88 = crate::zr_rt::Origin::enter(Some(__zr_origin_86));
                        '__zr_blk_89: {
                            break '__zr_blk_89 ({ let __zr_callable_90 = &(f); let __zr_tmp_91 = argFail(); crate::zr_rt::checked_arrow(__zr_origin_86, || (__zr_callable_90)(__zr_tmp_91)) });
                        }
                    })) {
                        Ok(__zr_tmp_92) => {
                            (Some(__zr_tmp_92), None)
                        },
                        Err(__zr_tmp_93) => {
                            if !crate::zr_rt::is_origin(__zr_tmp_93.as_ref(), __zr_origin_86) { ::std::panic::resume_unwind(__zr_tmp_93); }
                            (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_93.as_ref()) }))
                        },
                    }
                };
            }
        })) {
            Ok(__zr_tmp_94) => {
                __zr_tmp_94
            },
            Err(__zr_tmp_95) => {
                let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_95.as_ref()) };
                '__zr_blk_85: {
                    println!("argument failure");
                }
            },
        }
    };
    let (_, again) = {
        let __zr_origin_96 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_98 = crate::zr_rt::Origin::enter(Some(__zr_origin_96));
            '__zr_blk_99: {
                break '__zr_blk_99 ({ let __zr_callable_100 = &(f); let __zr_tmp_101 = 100i8; crate::zr_rt::checked_arrow(__zr_origin_96, || (__zr_callable_100)(__zr_tmp_101)) });
            }
        })) {
            Ok(__zr_tmp_102) => {
                (Some(__zr_tmp_102), None)
            },
            Err(__zr_tmp_103) => {
                if !crate::zr_rt::is_origin(__zr_tmp_103.as_ref(), __zr_origin_96) { ::std::panic::resume_unwind(__zr_tmp_103); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_103.as_ref()) }))
            },
        }
    };
    println!("{}", (again).is_some());
    let value: Option<i32> = {
        '__zr_blk_104: {
            if true {
                enum __zr_flow_105<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_105<(), Option<i32>> {
                    __zr_flow_105::Value({
                        return __zr_flow_105::Exit0(Some(1 / 0));
                    })
                })) {
                    Ok(__zr_flow_105::Value(__zr_tmp_106)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_105::Exit0(__zr_tmp_106)) => {
                        break '__zr_blk_104 __zr_tmp_106;
                    },
                    Err(__zr_tmp_107) => {
                        let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_107.as_ref()) };
                        break '__zr_blk_104 Some(12);
                    },
                }
            }
            break '__zr_blk_104 None;
        }
    };
    println!("{}", (value).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}
