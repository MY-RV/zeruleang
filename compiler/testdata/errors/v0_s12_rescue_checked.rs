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
                {
                    let mut __zr_selected_7 = false;
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        if bad() {
                            __zr_selected_7 = true;
                            println!("unreachable");
                        }
                    })) {
                        Ok(__zr_tmp_19) => {
                            __zr_tmp_19
                        },
                        Err(__zr_tmp_20) => {
                            if !__zr_selected_7 { ::std::panic::resume_unwind(__zr_tmp_20); }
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
                {
                    let mut __zr_selected_14 = false;
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        if false {
                            __zr_selected_14 = true;
                        } else if bad() {
                            __zr_selected_14 = true;
                        } else {
                            __zr_selected_14 = true;
                        }
                    })) {
                        Ok(__zr_tmp_26) => {
                            __zr_tmp_26
                        },
                        Err(__zr_tmp_27) => {
                            if !__zr_selected_14 { ::std::panic::resume_unwind(__zr_tmp_27); }
                            let _ = crate::zr_rt::caught_error(__zr_tmp_27);
                            println!("wrong elif rescue");
                        },
                    }
                }
            }
        })) {
            Ok(__zr_tmp_28) => {
                __zr_tmp_28
            },
            Err(__zr_tmp_29) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_29);
                '__zr_blk_24: {
                    println!("outer elif");
                }
            },
        }
    };
    {
        let mut __zr_selected_21 = false;
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            if true {
                __zr_selected_21 = true;
                crate::zr_rt::fail(&("body").to_string());
            }
        })) {
            Ok(__zr_tmp_31) => {
                __zr_tmp_31
            },
            Err(__zr_tmp_32) => {
                if !__zr_selected_21 { ::std::panic::resume_unwind(__zr_tmp_32); }
                let _ = crate::zr_rt::caught_error(__zr_tmp_32);
                println!("inner body");
            },
        }
    }
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_34: {
                '__zr_blk_35: while bad() {
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    })) {
                        Ok(__zr_tmp_37) => {
                            __zr_tmp_37
                        },
                        Err(__zr_tmp_38) => {
                            let _ = crate::zr_rt::caught_error(__zr_tmp_38);
                            println!("wrong loop rescue");
                        },
                    }
                }
            }
        })) {
            Ok(__zr_tmp_39) => {
                __zr_tmp_39
            },
            Err(__zr_tmp_40) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_40);
                '__zr_blk_34: {
                    println!("outer loop");
                }
            },
        }
    };
    '__zr_blk_41: for i in 0..1 {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            crate::zr_rt::fail(&("iteration").to_string());
        })) {
            Ok(__zr_tmp_43) => {
                __zr_tmp_43
            },
            Err(__zr_tmp_44) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_44);
                println!("inner loop");
            },
        }
    }
    let f: ::std::boxed::Box<dyn Fn(i8) -> i8 + '_> = ::std::boxed::Box::new(|n: i8| { let __zr_arrow_origin_45 = crate::zr_rt::arrow_origin(); let __zr_origin_47 = crate::zr_rt::Origin::enter(__zr_arrow_origin_45); match __zr_arrow_origin_45 { ::std::option::Option::Some(__zr_origin_46) => i8::checked_mul(n, 2i8).expect("attempt to calculate with overflow"), _ => n * 2i8 } });
    let arg: ::std::boxed::Box<dyn Fn(i8) -> i8 + '_> = ::std::boxed::Box::new(|n: i8| { let __zr_arrow_origin_48 = crate::zr_rt::arrow_origin(); let __zr_origin_49 = crate::zr_rt::Origin::enter(__zr_arrow_origin_48); n });
    let (v, e) = (match {
        let __zr_origin_50 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_52 = crate::zr_rt::Origin::enter(Some(__zr_origin_50));
            '__zr_blk_53: {
                break '__zr_blk_53 ({ let __zr_callable_54 = &(f); let __zr_tmp_57 = { let __zr_callable_55 = &(arg); let __zr_tmp_56 = 100i8; crate::zr_rt::checked_arrow(__zr_origin_50, || (__zr_callable_55)(__zr_tmp_56)) }; crate::zr_rt::checked_arrow(__zr_origin_50, || (__zr_callable_54)(__zr_tmp_57)) });
            }
        })) {
            Ok(__zr_tmp_58) => {
                ::std::result::Result::Ok(__zr_tmp_58)
            },
            Err(__zr_tmp_59) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_59.as_ref(), __zr_origin_50) { ::std::panic::resume_unwind(__zr_tmp_59); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_59))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_60) => (Some(__zr_value_60), None), ::std::result::Result::Err(__zr_error_61) => (None, Some(__zr_error_61)) });
    println!("{}", (v).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (e).is_some());
    let g: ::std::boxed::Box<dyn Fn(i8) -> i8 + '_> = ::std::boxed::Box::new(|n: i8| { let __zr_arrow_origin_62 = crate::zr_rt::arrow_origin(); let __zr_origin_63 = crate::zr_rt::Origin::enter(__zr_arrow_origin_62); boom(n) });
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_65: {
                let (_, err) = (match {
                    let __zr_origin_66 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_68 = crate::zr_rt::Origin::enter(Some(__zr_origin_66));
                        '__zr_blk_69: {
                            break '__zr_blk_69 ({ let __zr_callable_70 = &(g); let __zr_tmp_71 = 100i8; crate::zr_rt::checked_arrow(__zr_origin_66, || (__zr_callable_70)(__zr_tmp_71)) });
                        }
                    })) {
                        Ok(__zr_tmp_72) => {
                            ::std::result::Result::Ok(__zr_tmp_72)
                        },
                        Err(__zr_tmp_73) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_73.as_ref(), __zr_origin_66) { ::std::panic::resume_unwind(__zr_tmp_73); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_73))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_74) => (Some(__zr_value_74), None), ::std::result::Result::Err(__zr_error_75) => (None, Some(__zr_error_75)) });
                println!("wrong callee checked");
            }
        })) {
            Ok(__zr_tmp_76) => {
                __zr_tmp_76
            },
            Err(__zr_tmp_77) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_77);
                '__zr_blk_65: {
                    println!("outer callee");
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_79: {
                let (_, err) = (match {
                    let __zr_origin_80 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_82 = crate::zr_rt::Origin::enter(Some(__zr_origin_80));
                        '__zr_blk_83: {
                            break '__zr_blk_83 (f)(100i8);
                        }
                    })) {
                        Ok(__zr_tmp_84) => {
                            ::std::result::Result::Ok(__zr_tmp_84)
                        },
                        Err(__zr_tmp_85) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_85.as_ref(), __zr_origin_80) { ::std::panic::resume_unwind(__zr_tmp_85); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_85))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_86) => (Some(__zr_value_86), None), ::std::result::Result::Err(__zr_error_87) => (None, Some(__zr_error_87)) });
                println!("wrong block checked");
            }
        })) {
            Ok(__zr_tmp_88) => {
                __zr_tmp_88
            },
            Err(__zr_tmp_89) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_89);
                '__zr_blk_79: {
                    println!("outer block");
                }
            },
        }
    };
    let named: ::std::boxed::Box<dyn Fn(i8) -> i8 + '_> = ::std::boxed::Box::new(|__zr_arg_90: i8| match crate::zr_rt::arrow_origin() { ::std::option::Option::Some(__zr_origin_91) => __zr_checked_2(__zr_arg_90, __zr_origin_91), _ => boom(__zr_arg_90) });
    let (_, namedErr) = (match {
        let __zr_origin_92 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_94 = crate::zr_rt::Origin::enter(Some(__zr_origin_92));
            '__zr_blk_95: {
                break '__zr_blk_95 ({ let __zr_callable_96 = &(named); let __zr_tmp_97 = 100i8; crate::zr_rt::checked_arrow(__zr_origin_92, || (__zr_callable_96)(__zr_tmp_97)) });
            }
        })) {
            Ok(__zr_tmp_98) => {
                ::std::result::Result::Ok(__zr_tmp_98)
            },
            Err(__zr_tmp_99) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_99.as_ref(), __zr_origin_92) { ::std::panic::resume_unwind(__zr_tmp_99); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_99))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_100) => (Some(__zr_value_100), None), ::std::result::Result::Err(__zr_error_101) => (None, Some(__zr_error_101)) });
    println!("{}", (namedErr).is_some());
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_103: {
                let (_, err) = (match {
                    let __zr_origin_104 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_106 = crate::zr_rt::Origin::enter(Some(__zr_origin_104));
                        '__zr_blk_107: {
                            break '__zr_blk_107 ({ let __zr_callable_108 = &(f); let __zr_tmp_109 = __zr_checked_0(__zr_origin_104); crate::zr_rt::checked_arrow(__zr_origin_104, || (__zr_callable_108)(__zr_tmp_109)) });
                        }
                    })) {
                        Ok(__zr_tmp_110) => {
                            ::std::result::Result::Ok(__zr_tmp_110)
                        },
                        Err(__zr_tmp_111) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_111.as_ref(), __zr_origin_104) { ::std::panic::resume_unwind(__zr_tmp_111); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_111))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_112) => (Some(__zr_value_112), None), ::std::result::Result::Err(__zr_error_113) => (None, Some(__zr_error_113)) });
            }
        })) {
            Ok(__zr_tmp_114) => {
                __zr_tmp_114
            },
            Err(__zr_tmp_115) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_115);
                '__zr_blk_103: {
                    println!("argument failure");
                }
            },
        }
    };
    let (_, again) = (match {
        let __zr_origin_116 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_118 = crate::zr_rt::Origin::enter(Some(__zr_origin_116));
            '__zr_blk_119: {
                break '__zr_blk_119 ({ let __zr_callable_120 = &(f); let __zr_tmp_121 = 100i8; crate::zr_rt::checked_arrow(__zr_origin_116, || (__zr_callable_120)(__zr_tmp_121)) });
            }
        })) {
            Ok(__zr_tmp_122) => {
                ::std::result::Result::Ok(__zr_tmp_122)
            },
            Err(__zr_tmp_123) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_123.as_ref(), __zr_origin_116) { ::std::panic::resume_unwind(__zr_tmp_123); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_123))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_124) => (Some(__zr_value_124), None), ::std::result::Result::Err(__zr_error_125) => (None, Some(__zr_error_125)) });
    println!("{}", (again).is_some());
    let divisor: i32 = 0;
    let value: Option<i32> = {
        let mut __zr_selected_54 = false;
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_127: {
                if true {
                    __zr_selected_54 = true;
                    break '__zr_blk_127 Some(1 / divisor);
                }
                break '__zr_blk_127 None;
            }
        })) {
            Ok(__zr_tmp_128) => {
                __zr_tmp_128
            },
            Err(__zr_tmp_129) => {
                if !__zr_selected_54 { ::std::panic::resume_unwind(__zr_tmp_129); }
                let _ = crate::zr_rt::caught_error(__zr_tmp_129);
                '__zr_blk_127: {
                    break '__zr_blk_127 Some(12);
                }
            },
        }
    };
    println!("{}", (value).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}
