#![forbid(unsafe_code)]
// Generado por zer desde checked_limits.zr. No editar.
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

fn wrapped() -> (Option<i64>, Option<ZrError>) {
    let __zr_call_origin_0 = crate::zr_rt::arrow_origin();
    let __zr_origin_1 = crate::zr_rt::Origin::enter(__zr_call_origin_0);
    return (match {
        let __zr_origin_2 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_4 = crate::zr_rt::Origin::enter(Some(__zr_origin_2));
            '__zr_blk_5: {
                break '__zr_blk_5 i64::checked_add(40i64, 2i64).expect("attempt to calculate with overflow");
            }
        })) {
            Ok(__zr_tmp_6) => {
                ::std::result::Result::Ok(__zr_tmp_6)
            },
            Err(__zr_tmp_7) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_7.as_ref(), __zr_origin_2) { ::std::panic::resume_unwind(__zr_tmp_7); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_7))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_8) => (Some(__zr_value_8), None), ::std::result::Result::Err(__zr_error_9) => (None, Some(__zr_error_9)) });
}

fn calledIndex(xs: &[i32]) -> i32 {
    let __zr_call_origin_10 = crate::zr_rt::arrow_origin();
    let __zr_origin_11 = crate::zr_rt::Origin::enter(__zr_call_origin_10);
    return (xs)[(5) as usize];
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_call_origin_12 = crate::zr_rt::arrow_origin();
    let __zr_origin_13 = crate::zr_rt::Origin::enter(__zr_call_origin_12);
    let xs: Vec<i32> = vec![1];
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_15: {
                let (missing, err) = (match {
                    let __zr_origin_16 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_18 = crate::zr_rt::Origin::enter(Some(__zr_origin_16));
                        '__zr_blk_19: {
                            break '__zr_blk_19 (xs)[(3) as usize];
                        }
                    })) {
                        Ok(__zr_tmp_20) => {
                            ::std::result::Result::Ok(__zr_tmp_20)
                        },
                        Err(__zr_tmp_21) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_21.as_ref(), __zr_origin_16) { ::std::panic::resume_unwind(__zr_tmp_21); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_21))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_22) => (Some(__zr_value_22), None), ::std::result::Result::Err(__zr_error_23) => (None, Some(__zr_error_23)) });
            }
        })) {
            Ok(__zr_tmp_24) => {
                __zr_tmp_24
            },
            Err(__zr_tmp_25) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_25);
                '__zr_blk_15: {
                    println!("índice: {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
    let (zero, err2) = (match {
        let __zr_origin_26 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_28 = crate::zr_rt::Origin::enter(Some(__zr_origin_26));
            '__zr_blk_29: {
                let divisor: i32 = 0;
                break '__zr_blk_29 1 / divisor;
            }
        })) {
            Ok(__zr_tmp_30) => {
                ::std::result::Result::Ok(__zr_tmp_30)
            },
            Err(__zr_tmp_31) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_31.as_ref(), __zr_origin_26) { ::std::panic::resume_unwind(__zr_tmp_31); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_31))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_32) => (Some(__zr_value_32), None), ::std::result::Result::Err(__zr_error_33) => (None, Some(__zr_error_33)) });
    println!("{}: {}", (zero).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err2).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (product, err3) = (match {
        let __zr_origin_34 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_36 = crate::zr_rt::Origin::enter(Some(__zr_origin_34));
            '__zr_blk_37: {
                let top: i8 = 127i8;
                break '__zr_blk_37 i8::checked_mul(top, 2i8).expect("attempt to calculate with overflow");
            }
        })) {
            Ok(__zr_tmp_38) => {
                ::std::result::Result::Ok(__zr_tmp_38)
            },
            Err(__zr_tmp_39) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_39.as_ref(), __zr_origin_34) { ::std::panic::resume_unwind(__zr_tmp_39); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_39))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_40) => (Some(__zr_value_40), None), ::std::result::Result::Err(__zr_error_41) => (None, Some(__zr_error_41)) });
    println!("{}: {}", (product).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err3).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (negative, err4) = (match {
        let __zr_origin_42 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_44 = crate::zr_rt::Origin::enter(Some(__zr_origin_42));
            '__zr_blk_45: {
                let low: i8 = -128i8;
                break '__zr_blk_45 i8::checked_neg(low).expect("attempt to calculate with overflow");
            }
        })) {
            Ok(__zr_tmp_46) => {
                ::std::result::Result::Ok(__zr_tmp_46)
            },
            Err(__zr_tmp_47) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_47.as_ref(), __zr_origin_42) { ::std::panic::resume_unwind(__zr_tmp_47); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_47))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_48) => (Some(__zr_value_48), None), ::std::result::Result::Err(__zr_error_49) => (None, Some(__zr_error_49)) });
    println!("{}: {}", (negative).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err4).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (remainder, err5) = (match {
        let __zr_origin_50 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_52 = crate::zr_rt::Origin::enter(Some(__zr_origin_50));
            '__zr_blk_53: {
                break '__zr_blk_53 5 % 0;
            }
        })) {
            Ok(__zr_tmp_54) => {
                ::std::result::Result::Ok(__zr_tmp_54)
            },
            Err(__zr_tmp_55) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_55.as_ref(), __zr_origin_50) { ::std::panic::resume_unwind(__zr_tmp_55); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_55))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_56) => (Some(__zr_value_56), None), ::std::result::Result::Err(__zr_error_57) => (None, Some(__zr_error_57)) });
    println!("{}: {}", (remainder).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err5).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (changed, err6) = (match {
        let __zr_origin_58 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_60 = crate::zr_rt::Origin::enter(Some(__zr_origin_58));
            '__zr_blk_61: {
                let mut x: i8 = 127i8;
                x = i8::checked_add(x, 1i8).expect("attempt to calculate with overflow");
                break '__zr_blk_61 x;
            }
        })) {
            Ok(__zr_tmp_62) => {
                ::std::result::Result::Ok(__zr_tmp_62)
            },
            Err(__zr_tmp_63) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_63.as_ref(), __zr_origin_58) { ::std::panic::resume_unwind(__zr_tmp_63); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_63))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_64) => (Some(__zr_value_64), None), ::std::result::Result::Err(__zr_error_65) => (None, Some(__zr_error_65)) });
    println!("{}: {}", (changed).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (err6).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_67: {
                let (a, b) = (match {
                    let __zr_origin_68 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_70 = crate::zr_rt::Origin::enter(Some(__zr_origin_68));
                        '__zr_blk_71: {
                            break '__zr_blk_71 calledIndex(&(xs));
                        }
                    })) {
                        Ok(__zr_tmp_72) => {
                            ::std::result::Result::Ok(__zr_tmp_72)
                        },
                        Err(__zr_tmp_73) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_73.as_ref(), __zr_origin_68) { ::std::panic::resume_unwind(__zr_tmp_73); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_73))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_74) => (Some(__zr_value_74), None), ::std::result::Result::Err(__zr_error_75) => (None, Some(__zr_error_75)) });
                println!("no");
            }
        })) {
            Ok(__zr_tmp_76) => {
                __zr_tmp_76
            },
            Err(__zr_tmp_77) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_77);
                '__zr_blk_67: {
                    println!("afuera: {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
    let (wide, err7) = wrapped();
    if !(err7).is_some() {
        println!("{}", (wide).unwrap() + 1i64);
    }
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_79: {
                let (onlyRaise, err8) = (match {
                    let __zr_origin_80 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_82 = crate::zr_rt::Origin::enter(Some(__zr_origin_80));
                        '__zr_blk_83: {
                            crate::zr_rt::fail(&("never").to_string());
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
            }
        })) {
            Ok(__zr_tmp_88) => {
                __zr_tmp_88
            },
            Err(__zr_tmp_89) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_89);
                '__zr_blk_79: {
                    println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
    let value: i32 = {
        '__zr_blk_90: {
            if true {
                enum __zr_flow_91<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_91<(), i32> {
                    __zr_flow_91::Value({
                        return __zr_flow_91::Exit0(5);
                    })
                })) {
                    Ok(__zr_flow_91::Value(__zr_tmp_92)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_91::Exit0(__zr_tmp_92)) => {
                        break '__zr_blk_90 __zr_tmp_92;
                    },
                    Err(__zr_tmp_93) => {
                        let mut e = crate::zr_rt::caught_error(__zr_tmp_93);
                        break '__zr_blk_90 0;
                    },
                }
            } else {
                crate::zr_rt::fail(&("no").to_string());
            }
        }
    };
    println!("{}", value);
    let last: i32 = ('__zr_blk_94: {
    match 1 {
        1 => {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                {
                    crate::zr_rt::fail(&("valor").to_string());
                }
            })) {
                Ok(__zr_tmp_96) => {
                    unreachable!()
                },
                Err(__zr_tmp_97) => {
                    let mut e = crate::zr_rt::caught_error(__zr_tmp_97);
                    break '__zr_blk_94 6;
                },
            }
        },
        _ => {
            enum __zr_flow_98<Value, Exit0> {
                Value(Value),
                Exit0(Exit0),
            }
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_98<(), i32> {
                __zr_flow_98::Value({
                    {
                        return __zr_flow_98::Exit0(0);
                    }
                })
            })) {
                Ok(__zr_flow_98::Value(__zr_tmp_99)) => {
                    unreachable!()
                },
                Ok(__zr_flow_98::Exit0(__zr_tmp_99)) => {
                    break '__zr_blk_94 __zr_tmp_99;
                },
                Err(__zr_tmp_100) => {
                    let mut e = crate::zr_rt::caught_error(__zr_tmp_100);
                    break '__zr_blk_94 6;
                },
            }
        },
    }
});
    println!("{}", last);
}
