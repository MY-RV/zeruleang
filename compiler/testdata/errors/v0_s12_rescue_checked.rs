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
    let __zr_call_origin_4 = crate::zr_rt::arrow_origin();
    let __zr_origin_5 = crate::zr_rt::Origin::enter(__zr_call_origin_4);
    crate::zr_rt::fail(&("header").to_string());
}

fn argFail() -> i8 {
    let __zr_call_origin_6 = crate::zr_rt::arrow_origin();
    let __zr_origin_7 = crate::zr_rt::Origin::enter(__zr_call_origin_6);
    crate::zr_rt::fail(&("argument").to_string());
}

fn __zr_checked_0(__zr_origin_param_1: u64) -> i8 {
    let __zr_call_origin_8 = Some(__zr_origin_param_1);
    let __zr_origin_9 = crate::zr_rt::Origin::enter(__zr_call_origin_8);
    crate::zr_rt::fail(&("argument").to_string());
}

fn boom(n: i8) -> i8 {
    let __zr_call_origin_10 = crate::zr_rt::arrow_origin();
    let __zr_origin_11 = crate::zr_rt::Origin::enter(__zr_call_origin_10);
    return n * 2i8;
}

fn __zr_checked_2(n: i8, __zr_origin_param_3: u64) -> i8 {
    let __zr_call_origin_12 = Some(__zr_origin_param_3);
    let __zr_origin_13 = crate::zr_rt::Origin::enter(__zr_call_origin_12);
    return i8::checked_mul(n, 2i8).expect("attempt to calculate with overflow");
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_call_origin_14 = crate::zr_rt::arrow_origin();
    let __zr_origin_15 = crate::zr_rt::Origin::enter(__zr_call_origin_14);
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_17: {
                if bad() {
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        println!("unreachable");
                    })) {
                        Ok(__zr_tmp_19) => {
                            __zr_tmp_19
                        },
                        Err(__zr_tmp_20) => {
                            let _ = crate::zr_rt::caught_error(__zr_tmp_20);
                            println!("wrong condition rescue");
                        },
                    }
                }
            }
        })) {
            Ok(__zr_tmp_21) => {
                __zr_tmp_21
            },
            Err(__zr_tmp_22) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_22);
                '__zr_blk_17: {
                    println!("outer condition");
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_24: {
                if false {
                } else if bad() {
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    })) {
                        Ok(__zr_tmp_26) => {
                            __zr_tmp_26
                        },
                        Err(__zr_tmp_27) => {
                            let _ = crate::zr_rt::caught_error(__zr_tmp_27);
                            println!("wrong elif rescue");
                        },
                    }
                } else {
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    })) {
                        Ok(__zr_tmp_29) => {
                            __zr_tmp_29
                        },
                        Err(__zr_tmp_30) => {
                            let _ = crate::zr_rt::caught_error(__zr_tmp_30);
                            println!("wrong elif rescue");
                        },
                    }
                }
            }
        })) {
            Ok(__zr_tmp_31) => {
                __zr_tmp_31
            },
            Err(__zr_tmp_32) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_32);
                '__zr_blk_24: {
                    println!("outer elif");
                }
            },
        }
    };
    if true {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            crate::zr_rt::fail(&("body").to_string());
        })) {
            Ok(__zr_tmp_34) => {
                __zr_tmp_34
            },
            Err(__zr_tmp_35) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_35);
                println!("inner body");
            },
        }
    }
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_37: {
                '__zr_blk_38: while bad() {
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    })) {
                        Ok(__zr_tmp_40) => {
                            __zr_tmp_40
                        },
                        Err(__zr_tmp_41) => {
                            let _ = crate::zr_rt::caught_error(__zr_tmp_41);
                            println!("wrong loop rescue");
                        },
                    }
                }
            }
        })) {
            Ok(__zr_tmp_42) => {
                __zr_tmp_42
            },
            Err(__zr_tmp_43) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_43);
                '__zr_blk_37: {
                    println!("outer loop");
                }
            },
        }
    };
    '__zr_blk_44: for i in 0..1 {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            crate::zr_rt::fail(&("iteration").to_string());
        })) {
            Ok(__zr_tmp_46) => {
                __zr_tmp_46
            },
            Err(__zr_tmp_47) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_47);
                println!("inner loop");
            },
        }
    }
    let f: ::std::boxed::Box<dyn Fn(i8) -> i8 + '_> = ::std::boxed::Box::new(|n: i8| { let __zr_arrow_origin_48 = crate::zr_rt::arrow_origin(); let __zr_origin_50 = crate::zr_rt::Origin::enter(__zr_arrow_origin_48); match __zr_arrow_origin_48 { ::std::option::Option::Some(__zr_origin_49) => i8::checked_mul(n, 2i8).expect("attempt to calculate with overflow"), _ => n * 2i8 } });
    let arg: ::std::boxed::Box<dyn Fn(i8) -> i8 + '_> = ::std::boxed::Box::new(|n: i8| { let __zr_arrow_origin_51 = crate::zr_rt::arrow_origin(); let __zr_origin_52 = crate::zr_rt::Origin::enter(__zr_arrow_origin_51); n });
    let (v, e) = (match {
        let __zr_origin_53 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_55 = crate::zr_rt::Origin::enter(Some(__zr_origin_53));
            '__zr_blk_56: {
                break '__zr_blk_56 ({ let __zr_callable_57 = &(f); let __zr_tmp_60 = { let __zr_callable_58 = &(arg); let __zr_tmp_59 = 100i8; crate::zr_rt::checked_arrow(__zr_origin_53, || (__zr_callable_58)(__zr_tmp_59)) }; crate::zr_rt::checked_arrow(__zr_origin_53, || (__zr_callable_57)(__zr_tmp_60)) });
            }
        })) {
            Ok(__zr_tmp_61) => {
                ::std::result::Result::Ok(__zr_tmp_61)
            },
            Err(__zr_tmp_62) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_62.as_ref(), __zr_origin_53) { ::std::panic::resume_unwind(__zr_tmp_62); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_62))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_63) => (Some(__zr_value_63), None), ::std::result::Result::Err(__zr_error_64) => (None, Some(__zr_error_64)) });
    println!("{}", (v).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (e).is_some());
    let g: ::std::boxed::Box<dyn Fn(i8) -> i8 + '_> = ::std::boxed::Box::new(|n: i8| { let __zr_arrow_origin_65 = crate::zr_rt::arrow_origin(); let __zr_origin_66 = crate::zr_rt::Origin::enter(__zr_arrow_origin_65); boom(n) });
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_68: {
                let (_, err) = (match {
                    let __zr_origin_69 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_71 = crate::zr_rt::Origin::enter(Some(__zr_origin_69));
                        '__zr_blk_72: {
                            break '__zr_blk_72 ({ let __zr_callable_73 = &(g); let __zr_tmp_74 = 100i8; crate::zr_rt::checked_arrow(__zr_origin_69, || (__zr_callable_73)(__zr_tmp_74)) });
                        }
                    })) {
                        Ok(__zr_tmp_75) => {
                            ::std::result::Result::Ok(__zr_tmp_75)
                        },
                        Err(__zr_tmp_76) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_76.as_ref(), __zr_origin_69) { ::std::panic::resume_unwind(__zr_tmp_76); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_76))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_77) => (Some(__zr_value_77), None), ::std::result::Result::Err(__zr_error_78) => (None, Some(__zr_error_78)) });
                println!("wrong callee checked");
            }
        })) {
            Ok(__zr_tmp_79) => {
                __zr_tmp_79
            },
            Err(__zr_tmp_80) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_80);
                '__zr_blk_68: {
                    println!("outer callee");
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_82: {
                let (_, err) = (match {
                    let __zr_origin_83 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_85 = crate::zr_rt::Origin::enter(Some(__zr_origin_83));
                        '__zr_blk_86: {
                            break '__zr_blk_86 (f)(100i8);
                        }
                    })) {
                        Ok(__zr_tmp_87) => {
                            ::std::result::Result::Ok(__zr_tmp_87)
                        },
                        Err(__zr_tmp_88) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_88.as_ref(), __zr_origin_83) { ::std::panic::resume_unwind(__zr_tmp_88); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_88))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_89) => (Some(__zr_value_89), None), ::std::result::Result::Err(__zr_error_90) => (None, Some(__zr_error_90)) });
                println!("wrong block checked");
            }
        })) {
            Ok(__zr_tmp_91) => {
                __zr_tmp_91
            },
            Err(__zr_tmp_92) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_92);
                '__zr_blk_82: {
                    println!("outer block");
                }
            },
        }
    };
    let named: ::std::boxed::Box<dyn Fn(i8) -> i8 + '_> = ::std::boxed::Box::new(|__zr_arg_93: i8| match crate::zr_rt::arrow_origin() { ::std::option::Option::Some(__zr_origin_94) => __zr_checked_2(__zr_arg_93, __zr_origin_94), _ => boom(__zr_arg_93) });
    let (_, namedErr) = (match {
        let __zr_origin_95 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_97 = crate::zr_rt::Origin::enter(Some(__zr_origin_95));
            '__zr_blk_98: {
                break '__zr_blk_98 ({ let __zr_callable_99 = &(named); let __zr_tmp_100 = 100i8; crate::zr_rt::checked_arrow(__zr_origin_95, || (__zr_callable_99)(__zr_tmp_100)) });
            }
        })) {
            Ok(__zr_tmp_101) => {
                ::std::result::Result::Ok(__zr_tmp_101)
            },
            Err(__zr_tmp_102) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_102.as_ref(), __zr_origin_95) { ::std::panic::resume_unwind(__zr_tmp_102); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_102))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_103) => (Some(__zr_value_103), None), ::std::result::Result::Err(__zr_error_104) => (None, Some(__zr_error_104)) });
    println!("{}", (namedErr).is_some());
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_106: {
                let (_, err) = (match {
                    let __zr_origin_107 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_109 = crate::zr_rt::Origin::enter(Some(__zr_origin_107));
                        '__zr_blk_110: {
                            break '__zr_blk_110 ({ let __zr_callable_111 = &(f); let __zr_tmp_112 = __zr_checked_0(__zr_origin_107); crate::zr_rt::checked_arrow(__zr_origin_107, || (__zr_callable_111)(__zr_tmp_112)) });
                        }
                    })) {
                        Ok(__zr_tmp_113) => {
                            ::std::result::Result::Ok(__zr_tmp_113)
                        },
                        Err(__zr_tmp_114) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_114.as_ref(), __zr_origin_107) { ::std::panic::resume_unwind(__zr_tmp_114); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_114))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_115) => (Some(__zr_value_115), None), ::std::result::Result::Err(__zr_error_116) => (None, Some(__zr_error_116)) });
            }
        })) {
            Ok(__zr_tmp_117) => {
                __zr_tmp_117
            },
            Err(__zr_tmp_118) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_118);
                '__zr_blk_106: {
                    println!("argument failure");
                }
            },
        }
    };
    let (_, again) = (match {
        let __zr_origin_119 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_121 = crate::zr_rt::Origin::enter(Some(__zr_origin_119));
            '__zr_blk_122: {
                break '__zr_blk_122 ({ let __zr_callable_123 = &(f); let __zr_tmp_124 = 100i8; crate::zr_rt::checked_arrow(__zr_origin_119, || (__zr_callable_123)(__zr_tmp_124)) });
            }
        })) {
            Ok(__zr_tmp_125) => {
                ::std::result::Result::Ok(__zr_tmp_125)
            },
            Err(__zr_tmp_126) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_126.as_ref(), __zr_origin_119) { ::std::panic::resume_unwind(__zr_tmp_126); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_126))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_127) => (Some(__zr_value_127), None), ::std::result::Result::Err(__zr_error_128) => (None, Some(__zr_error_128)) });
    println!("{}", (again).is_some());
    let divisor: i32 = 0;
    let value: Option<i32> = {
        '__zr_blk_129: {
            if true {
                enum __zr_flow_130<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_130<(), Option<i32>> {
                    __zr_flow_130::Value({
                        return __zr_flow_130::Exit0(Some(1 / divisor));
                    })
                })) {
                    Ok(__zr_flow_130::Value(__zr_tmp_131)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_130::Exit0(__zr_tmp_131)) => {
                        break '__zr_blk_129 __zr_tmp_131;
                    },
                    Err(__zr_tmp_132) => {
                        let _ = crate::zr_rt::caught_error(__zr_tmp_132);
                        break '__zr_blk_129 Some(12);
                    },
                }
            }
            break '__zr_blk_129 None;
        }
    };
    println!("{}", (value).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}
