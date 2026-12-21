#![forbid(unsafe_code)]
// Generado por zer desde v0_s12_rescue_checked.zr. No editar.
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
    pub(super) struct Failure { pub message: ::std::string::String }
    pub(super) fn fail(message: &str) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string() })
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
    let __zr_call_origin_2 = crate::zr_rt::arrow_origin();
    let __zr_origin_3 = crate::zr_rt::Origin::enter(__zr_call_origin_2);
    crate::zr_rt::fail(&("header").to_string());
}

fn argFail() -> i8 {
    let __zr_call_origin_4 = crate::zr_rt::arrow_origin();
    let __zr_origin_5 = crate::zr_rt::Origin::enter(__zr_call_origin_4);
    crate::zr_rt::fail(&("argument").to_string());
}

fn __zr_checked_0(__zr_origin_param_1: u64) -> i8 {
    let __zr_call_origin_6 = Some(__zr_origin_param_1);
    let __zr_origin_7 = crate::zr_rt::Origin::enter(__zr_call_origin_6);
    crate::zr_rt::fail(&("argument").to_string());
}

fn boom(n: i8) -> i8 {
    let __zr_call_origin_8 = crate::zr_rt::arrow_origin();
    let __zr_origin_9 = crate::zr_rt::Origin::enter(__zr_call_origin_8);
    return n * 2i8;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_call_origin_10 = crate::zr_rt::arrow_origin();
    let __zr_origin_11 = crate::zr_rt::Origin::enter(__zr_call_origin_10);
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_13: {
                if bad() {
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        println!("unreachable");
                    })) {
                        Ok(__zr_tmp_15) => {
                            __zr_tmp_15
                        },
                        Err(__zr_tmp_16) => {
                            let _ = crate::zr_rt::caught_error(__zr_tmp_16);
                            println!("wrong condition rescue");
                        },
                    }
                }
            }
        })) {
            Ok(__zr_tmp_17) => {
                __zr_tmp_17
            },
            Err(__zr_tmp_18) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_18);
                '__zr_blk_13: {
                    println!("outer condition");
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_20: {
                if false {
                } else if bad() {
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    })) {
                        Ok(__zr_tmp_22) => {
                            __zr_tmp_22
                        },
                        Err(__zr_tmp_23) => {
                            let _ = crate::zr_rt::caught_error(__zr_tmp_23);
                            println!("wrong elif rescue");
                        },
                    }
                } else {
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    })) {
                        Ok(__zr_tmp_25) => {
                            __zr_tmp_25
                        },
                        Err(__zr_tmp_26) => {
                            let _ = crate::zr_rt::caught_error(__zr_tmp_26);
                            println!("wrong elif rescue");
                        },
                    }
                }
            }
        })) {
            Ok(__zr_tmp_27) => {
                __zr_tmp_27
            },
            Err(__zr_tmp_28) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_28);
                '__zr_blk_20: {
                    println!("outer elif");
                }
            },
        }
    };
    if true {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            crate::zr_rt::fail(&("body").to_string());
        })) {
            Ok(__zr_tmp_30) => {
                __zr_tmp_30
            },
            Err(__zr_tmp_31) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_31);
                println!("inner body");
            },
        }
    }
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_33: {
                '__zr_blk_34: while bad() {
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    })) {
                        Ok(__zr_tmp_36) => {
                            __zr_tmp_36
                        },
                        Err(__zr_tmp_37) => {
                            let _ = crate::zr_rt::caught_error(__zr_tmp_37);
                            println!("wrong loop rescue");
                        },
                    }
                }
            }
        })) {
            Ok(__zr_tmp_38) => {
                __zr_tmp_38
            },
            Err(__zr_tmp_39) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_39);
                '__zr_blk_33: {
                    println!("outer loop");
                }
            },
        }
    };
    '__zr_blk_40: for i in 0..1 {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            crate::zr_rt::fail(&("iteration").to_string());
        })) {
            Ok(__zr_tmp_42) => {
                __zr_tmp_42
            },
            Err(__zr_tmp_43) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_43);
                println!("inner loop");
            },
        }
    }
    let f: ::std::boxed::Box<dyn Fn(i8) -> i8 + '_> = ::std::boxed::Box::new(|n: i8| { let __zr_arrow_origin_44 = crate::zr_rt::arrow_origin(); let __zr_origin_45 = crate::zr_rt::Origin::enter(__zr_arrow_origin_44); n * 2i8 });
    let arg: ::std::boxed::Box<dyn Fn(i8) -> i8 + '_> = ::std::boxed::Box::new(|n: i8| { let __zr_arrow_origin_46 = crate::zr_rt::arrow_origin(); let __zr_origin_47 = crate::zr_rt::Origin::enter(__zr_arrow_origin_46); n });
    let (v, e) = (match {
        let __zr_origin_48 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_50 = crate::zr_rt::Origin::enter(Some(__zr_origin_48));
            '__zr_blk_51: {
                break '__zr_blk_51 ({ let __zr_callable_52 = &(f); let __zr_tmp_55 = { let __zr_callable_53 = &(arg); let __zr_tmp_54 = 100i8; crate::zr_rt::checked_arrow(__zr_origin_48, || (__zr_callable_53)(__zr_tmp_54)) }; crate::zr_rt::checked_arrow(__zr_origin_48, || (__zr_callable_52)(__zr_tmp_55)) });
            }
        })) {
            Ok(__zr_tmp_56) => {
                ::std::result::Result::Ok(__zr_tmp_56)
            },
            Err(__zr_tmp_57) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_57.as_ref(), __zr_origin_48) { ::std::panic::resume_unwind(__zr_tmp_57); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_57))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_58) => (Some(__zr_value_58), None), ::std::result::Result::Err(__zr_error_59) => (None, Some(__zr_error_59)) });
    println!("{}", (v).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (e).is_some());
    let g: ::std::boxed::Box<dyn Fn(i8) -> i8 + '_> = ::std::boxed::Box::new(|n: i8| { let __zr_arrow_origin_60 = crate::zr_rt::arrow_origin(); let __zr_origin_61 = crate::zr_rt::Origin::enter(__zr_arrow_origin_60); boom(n) });
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_63: {
                let (_, err) = (match {
                    let __zr_origin_64 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_66 = crate::zr_rt::Origin::enter(Some(__zr_origin_64));
                        '__zr_blk_67: {
                            break '__zr_blk_67 ({ let __zr_callable_68 = &(g); let __zr_tmp_69 = 100i8; crate::zr_rt::checked_arrow(__zr_origin_64, || (__zr_callable_68)(__zr_tmp_69)) });
                        }
                    })) {
                        Ok(__zr_tmp_70) => {
                            ::std::result::Result::Ok(__zr_tmp_70)
                        },
                        Err(__zr_tmp_71) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_71.as_ref(), __zr_origin_64) { ::std::panic::resume_unwind(__zr_tmp_71); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_71))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_72) => (Some(__zr_value_72), None), ::std::result::Result::Err(__zr_error_73) => (None, Some(__zr_error_73)) });
                println!("wrong callee checked");
            }
        })) {
            Ok(__zr_tmp_74) => {
                __zr_tmp_74
            },
            Err(__zr_tmp_75) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_75);
                '__zr_blk_63: {
                    println!("outer callee");
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_77: {
                let (_, err) = (match {
                    let __zr_origin_78 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_80 = crate::zr_rt::Origin::enter(Some(__zr_origin_78));
                        '__zr_blk_81: {
                            break '__zr_blk_81 (f)(100i8);
                        }
                    })) {
                        Ok(__zr_tmp_82) => {
                            ::std::result::Result::Ok(__zr_tmp_82)
                        },
                        Err(__zr_tmp_83) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_83.as_ref(), __zr_origin_78) { ::std::panic::resume_unwind(__zr_tmp_83); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_83))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_84) => (Some(__zr_value_84), None), ::std::result::Result::Err(__zr_error_85) => (None, Some(__zr_error_85)) });
                println!("wrong block checked");
            }
        })) {
            Ok(__zr_tmp_86) => {
                __zr_tmp_86
            },
            Err(__zr_tmp_87) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_87);
                '__zr_blk_77: {
                    println!("outer block");
                }
            },
        }
    };
    let named: ::std::boxed::Box<dyn Fn(i8) -> i8 + '_> = ::std::boxed::Box::new(boom);
    let (_, namedErr) = (match {
        let __zr_origin_88 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_90 = crate::zr_rt::Origin::enter(Some(__zr_origin_88));
            '__zr_blk_91: {
                break '__zr_blk_91 ({ let __zr_callable_92 = &(named); let __zr_tmp_93 = 100i8; crate::zr_rt::checked_arrow(__zr_origin_88, || (__zr_callable_92)(__zr_tmp_93)) });
            }
        })) {
            Ok(__zr_tmp_94) => {
                ::std::result::Result::Ok(__zr_tmp_94)
            },
            Err(__zr_tmp_95) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_95.as_ref(), __zr_origin_88) { ::std::panic::resume_unwind(__zr_tmp_95); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_95))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_96) => (Some(__zr_value_96), None), ::std::result::Result::Err(__zr_error_97) => (None, Some(__zr_error_97)) });
    println!("{}", (namedErr).is_some());
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_99: {
                let (_, err) = (match {
                    let __zr_origin_100 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_102 = crate::zr_rt::Origin::enter(Some(__zr_origin_100));
                        '__zr_blk_103: {
                            break '__zr_blk_103 ({ let __zr_callable_104 = &(f); let __zr_tmp_105 = __zr_checked_0(__zr_origin_100); crate::zr_rt::checked_arrow(__zr_origin_100, || (__zr_callable_104)(__zr_tmp_105)) });
                        }
                    })) {
                        Ok(__zr_tmp_106) => {
                            ::std::result::Result::Ok(__zr_tmp_106)
                        },
                        Err(__zr_tmp_107) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_107.as_ref(), __zr_origin_100) { ::std::panic::resume_unwind(__zr_tmp_107); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_107))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_108) => (Some(__zr_value_108), None), ::std::result::Result::Err(__zr_error_109) => (None, Some(__zr_error_109)) });
            }
        })) {
            Ok(__zr_tmp_110) => {
                __zr_tmp_110
            },
            Err(__zr_tmp_111) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_111);
                '__zr_blk_99: {
                    println!("argument failure");
                }
            },
        }
    };
    let (_, again) = (match {
        let __zr_origin_112 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_114 = crate::zr_rt::Origin::enter(Some(__zr_origin_112));
            '__zr_blk_115: {
                break '__zr_blk_115 ({ let __zr_callable_116 = &(f); let __zr_tmp_117 = 100i8; crate::zr_rt::checked_arrow(__zr_origin_112, || (__zr_callable_116)(__zr_tmp_117)) });
            }
        })) {
            Ok(__zr_tmp_118) => {
                ::std::result::Result::Ok(__zr_tmp_118)
            },
            Err(__zr_tmp_119) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_119.as_ref(), __zr_origin_112) { ::std::panic::resume_unwind(__zr_tmp_119); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_119))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_120) => (Some(__zr_value_120), None), ::std::result::Result::Err(__zr_error_121) => (None, Some(__zr_error_121)) });
    println!("{}", (again).is_some());
    let divisor: i32 = 0;
    let value: Option<i32> = {
        '__zr_blk_122: {
            if true {
                enum __zr_flow_123<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_123<(), Option<i32>> {
                    __zr_flow_123::Value({
                        return __zr_flow_123::Exit0(Some(1 / divisor));
                    })
                })) {
                    Ok(__zr_flow_123::Value(__zr_tmp_124)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_123::Exit0(__zr_tmp_124)) => {
                        break '__zr_blk_122 __zr_tmp_124;
                    },
                    Err(__zr_tmp_125) => {
                        let _ = crate::zr_rt::caught_error(__zr_tmp_125);
                        break '__zr_blk_122 Some(12);
                    },
                }
            }
            break '__zr_blk_122 None;
        }
    };
    println!("{}", (value).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}
