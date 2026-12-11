#![forbid(unsafe_code)]
// Generado por zer desde checked_depth.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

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
    pub(super) fn is_arithmetic_origin(payload: &(dyn ::std::any::Any + Send), origin: u64) -> bool {
        let native = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied());
        PANIC_ORIGIN.with(|p| p.get()) == Some(origin) && native.is_some_and(|message| {
            message.starts_with("attempt to ") && (message.ends_with("with overflow") || message.ends_with("by zero") || message.ends_with("divisor of zero"))
        })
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
    pub(super) struct Once;
    type CleanupFailure = Box<dyn ::std::any::Any + Send>;
    // The future borrows state through this owner. Dropping a suspended future runs
    // its registered actions before destroying the locals, without self references.
    pub(super) struct Scope<S, F: FnMut(&mut S, bool) -> Option<CleanupFailure>> {
        pub state: S,
        action: Option<F>,
    }
    impl<S, F: FnMut(&mut S, bool) -> Option<CleanupFailure>> Scope<S, F> {
        pub(super) fn new(state: S, action: F) -> Self { Self { state, action: Some(action) } }
        pub(super) fn finish(&mut self, original_failure: bool) -> Option<CleanupFailure> {
            self.action.take().and_then(|mut action| action(&mut self.state, original_failure))
        }
    }
    impl<S, F: FnMut(&mut S, bool) -> Option<CleanupFailure>> Drop for Scope<S, F> {
        fn drop(&mut self) {
            if let Some(error) = self.finish(::std::thread::panicking()) { ::std::panic::resume_unwind(error); }
        }
    }
    // Locals outlive the protected body so cleanup observes their final values.
    pub(super) struct Live<T>(pub Option<T>);
    impl<T> ::std::ops::Deref for Live<T> {
        type Target = T;
        fn deref(&self) -> &T { self.0.as_ref().unwrap() }
    }
    impl<T> ::std::ops::DerefMut for Live<T> {
        fn deref_mut(&mut self) -> &mut T { self.0.as_mut().unwrap() }
    }
    pub(super) fn cleanup<T>(result: &mut Result<T, Box<dyn ::std::any::Any + Send>>, original_failure: bool, action: impl FnOnce()) {
        let origin = PANIC_ORIGIN.with(|p| p.get());
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(action)) {
            Err(error) if !original_failure => *result = Err(error),
            _ => { if original_failure || result.is_err() { PANIC_ORIGIN.with(|p| p.set(origin)); } }
        }
    }
}

pub(crate) trait Reader: 'static {
    fn __zr_tmp_6(&self) -> ::std::boxed::Box<dyn Reader>;
    fn __zr_tmp_7(&self) -> Self where Self: Sized;
    fn __zr_tmp_8(&self) -> &dyn Reader;
    fn __zr_tmp_9(&mut self) -> &mut dyn Reader;
    fn read(&self) -> i32;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Reader> {
    fn clone(&self) -> Self { self.__zr_tmp_6() }
}
impl Reader for ::std::boxed::Box<dyn Reader> {
    fn __zr_tmp_6(&self) -> ::std::boxed::Box<dyn Reader> { Reader::__zr_tmp_6(&**self) }
    fn __zr_tmp_7(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_8(&self) -> &dyn Reader { &**self }
    fn __zr_tmp_9(&mut self) -> &mut dyn Reader { &mut **self }
    fn read(&self) -> i32 { Reader::read(&**self) }
}

#[derive(Clone, Copy)]
struct Box {
    n: i32,
}

impl Box {
    fn read(&self) -> i32 {
        let __zr_call_origin_10 = crate::zr_rt::arrow_origin();
        let __zr_origin_11 = crate::zr_rt::Origin::enter(__zr_call_origin_10);
        return self.n * 2;
    }
}

impl Reader for Box {
    fn __zr_tmp_6(&self) -> ::std::boxed::Box<dyn Reader> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_7(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_8(&self) -> &dyn Reader { self }
    fn __zr_tmp_9(&mut self) -> &mut dyn Reader { self }
    fn read(&self) -> i32 { Box::read(self) }
}

fn double(n: i32) -> i32 {
    let __zr_call_origin_12 = crate::zr_rt::arrow_origin();
    let __zr_origin_13 = crate::zr_rt::Origin::enter(__zr_call_origin_12);
    return n * 2;
}

fn __zr_checked_0(n: i32, __zr_origin_param_1: u64) -> i32 {
    let __zr_call_origin_14 = Some(__zr_origin_param_1);
    let __zr_origin_15 = crate::zr_rt::Origin::enter(__zr_call_origin_14);
    return n * 2;
}

fn indirect(n: i32) -> i32 {
    let __zr_call_origin_16 = crate::zr_rt::arrow_origin();
    let __zr_origin_17 = crate::zr_rt::Origin::enter(__zr_call_origin_16);
    return double(n);
}

fn __zr_checked_2(n: i32, __zr_origin_param_3: u64) -> i32 {
    let __zr_call_origin_18 = Some(__zr_origin_param_3);
    let __zr_origin_19 = crate::zr_rt::Origin::enter(__zr_call_origin_18);
    return double(n);
}

fn identity(n: i32) -> i32 {
    let __zr_call_origin_20 = crate::zr_rt::arrow_origin();
    let __zr_origin_21 = crate::zr_rt::Origin::enter(__zr_call_origin_20);
    return n;
}

fn printDouble(n: i32) {
    let __zr_call_origin_22 = crate::zr_rt::arrow_origin();
    let __zr_origin_23 = crate::zr_rt::Origin::enter(__zr_call_origin_22);
    println!("{}", n * 2);
}

fn __zr_checked_4(n: i32, __zr_origin_param_5: u64) {
    let __zr_call_origin_24 = Some(__zr_origin_param_5);
    let __zr_origin_25 = crate::zr_rt::Origin::enter(__zr_call_origin_24);
    println!("{}", n * 2);
}

fn read<__zr_tmp_26: Reader + ?Sized>(r#box: &__zr_tmp_26) -> ::std::result::Result<i32, ZrError> {
    let __zr_call_origin_27 = crate::zr_rt::arrow_origin();
    let __zr_origin_28 = crate::zr_rt::Origin::enter(__zr_call_origin_27);
    return {
        let __zr_origin_29 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_31 = crate::zr_rt::Origin::enter(Some(__zr_origin_29));
            '__zr_blk_32: {
                break '__zr_blk_32 Reader::read(r#box);
            }
        })) {
            Ok(__zr_tmp_33) => {
                ::std::result::Result::Ok(__zr_tmp_33)
            },
            Err(__zr_tmp_34) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_34.as_ref(), __zr_origin_29) { ::std::panic::resume_unwind(__zr_tmp_34); }
                ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_34.as_ref()) })
            },
        }
    };
}

fn readDeep<__zr_tmp_35: Reader + ?Sized>(r#box: &__zr_tmp_35) -> ::std::result::Result<i32, ZrError> {
    let __zr_call_origin_36 = crate::zr_rt::arrow_origin();
    let __zr_origin_37 = crate::zr_rt::Origin::enter(__zr_call_origin_36);
    return {
        let __zr_origin_38 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_40 = crate::zr_rt::Origin::enter(Some(__zr_origin_38));
            '__zr_blk_41: {
                break '__zr_blk_41 ({ let __zr_receiver_42 = r#box; crate::zr_rt::checked_arrow(__zr_origin_38, || Reader::read(__zr_receiver_42)) });
            }
        })) {
            Ok(__zr_tmp_43) => {
                ::std::result::Result::Ok(__zr_tmp_43)
            },
            Err(__zr_tmp_44) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_44.as_ref(), __zr_origin_38) { ::std::panic::resume_unwind(__zr_tmp_44); }
                ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_44.as_ref()) })
            },
        }
    };
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_call_origin_45 = crate::zr_rt::arrow_origin();
    let __zr_origin_46 = crate::zr_rt::Origin::enter(__zr_call_origin_45);
    let (_, overflow) = (match {
        let __zr_origin_47 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_49 = crate::zr_rt::Origin::enter(Some(__zr_origin_47));
            '__zr_blk_50: {
                break '__zr_blk_50 __zr_checked_0(2000000000, __zr_origin_47);
            }
        })) {
            Ok(__zr_tmp_51) => {
                ::std::result::Result::Ok(__zr_tmp_51)
            },
            Err(__zr_tmp_52) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_52.as_ref(), __zr_origin_47) { ::std::panic::resume_unwind(__zr_tmp_52); }
                ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_52.as_ref()) })
            },
        }
    } { ::std::result::Result::Ok(__zr_value_53) => (Some(__zr_value_53), None), ::std::result::Result::Err(__zr_error_54) => (None, Some(__zr_error_54)) });
    println!("{}", (overflow).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (_, blockOverflow) = (match {
        let __zr_origin_55 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_57 = crate::zr_rt::Origin::enter(Some(__zr_origin_55));
            '__zr_blk_58: {
                break '__zr_blk_58 __zr_checked_0(2000000000, __zr_origin_55);
            }
        })) {
            Ok(__zr_tmp_59) => {
                ::std::result::Result::Ok(__zr_tmp_59)
            },
            Err(__zr_tmp_60) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_60.as_ref(), __zr_origin_55) { ::std::panic::resume_unwind(__zr_tmp_60); }
                ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_60.as_ref()) })
            },
        }
    } { ::std::result::Result::Ok(__zr_value_61) => (Some(__zr_value_61), None), ::std::result::Result::Err(__zr_error_62) => (None, Some(__zr_error_62)) });
    println!("{}", (blockOverflow).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_64: {
                let (_, e) = (match {
                    let __zr_origin_65 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_67 = crate::zr_rt::Origin::enter(Some(__zr_origin_65));
                        '__zr_blk_68: {
                            break '__zr_blk_68 double(2000000000);
                        }
                    })) {
                        Ok(__zr_tmp_69) => {
                            ::std::result::Result::Ok(__zr_tmp_69)
                        },
                        Err(__zr_tmp_70) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_70.as_ref(), __zr_origin_65) { ::std::panic::resume_unwind(__zr_tmp_70); }
                            ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_70.as_ref()) })
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_71) => (Some(__zr_value_71), None), ::std::result::Result::Err(__zr_error_72) => (None, Some(__zr_error_72)) });
            }
        })) {
            Ok(__zr_tmp_73) => {
                __zr_tmp_73
            },
            Err(__zr_tmp_74) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_74.as_ref()) };
                '__zr_blk_64: {
                    println!("llamada: {}", e);
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_76: {
                let (_, e) = (match {
                    let __zr_origin_77 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_79 = crate::zr_rt::Origin::enter(Some(__zr_origin_77));
                        '__zr_blk_80: {
                            break '__zr_blk_80 double(2000000000);
                        }
                    })) {
                        Ok(__zr_tmp_81) => {
                            ::std::result::Result::Ok(__zr_tmp_81)
                        },
                        Err(__zr_tmp_82) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_82.as_ref(), __zr_origin_77) { ::std::panic::resume_unwind(__zr_tmp_82); }
                            ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_82.as_ref()) })
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_83) => (Some(__zr_value_83), None), ::std::result::Result::Err(__zr_error_84) => (None, Some(__zr_error_84)) });
            }
        })) {
            Ok(__zr_tmp_85) => {
                __zr_tmp_85
            },
            Err(__zr_tmp_86) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_86.as_ref()) };
                '__zr_blk_76: {
                    println!("bloque: {}", e);
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_88: {
                let (_, e) = (match {
                    let __zr_origin_89 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_91 = crate::zr_rt::Origin::enter(Some(__zr_origin_89));
                        '__zr_blk_92: {
                            break '__zr_blk_92 __zr_checked_2(2000000000, __zr_origin_89);
                        }
                    })) {
                        Ok(__zr_tmp_93) => {
                            ::std::result::Result::Ok(__zr_tmp_93)
                        },
                        Err(__zr_tmp_94) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_94.as_ref(), __zr_origin_89) { ::std::panic::resume_unwind(__zr_tmp_94); }
                            ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_94.as_ref()) })
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_95) => (Some(__zr_value_95), None), ::std::result::Result::Err(__zr_error_96) => (None, Some(__zr_error_96)) });
            }
        })) {
            Ok(__zr_tmp_97) => {
                __zr_tmp_97
            },
            Err(__zr_tmp_98) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_98.as_ref()) };
                '__zr_blk_88: {
                    println!("profundidad: {}", e);
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_100: {
                let (_, innerError) = (match {
                    let __zr_origin_101 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_103 = crate::zr_rt::Origin::enter(Some(__zr_origin_101));
                        '__zr_blk_104: {
                            {
                                '__zr_blk_105: {
                                    break '__zr_blk_104 double(2000000000);
                                }
                            };
                        }
                    })) {
                        Ok(__zr_tmp_106) => {
                            ::std::result::Result::Ok(__zr_tmp_106)
                        },
                        Err(__zr_tmp_107) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_107.as_ref(), __zr_origin_101) { ::std::panic::resume_unwind(__zr_tmp_107); }
                            ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_107.as_ref()) })
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_108) => (Some(__zr_value_108), None), ::std::result::Result::Err(__zr_error_109) => (None, Some(__zr_error_109)) });
            }
        })) {
            Ok(__zr_tmp_110) => {
                __zr_tmp_110
            },
            Err(__zr_tmp_111) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_111.as_ref()) };
                '__zr_blk_100: {
                    println!("checked anidado: {}", e);
                }
            },
        }
    };
    let mut max: i32 = 2147483647;
    let (_, argOverflow) = (match {
        let __zr_origin_112 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_114 = crate::zr_rt::Origin::enter(Some(__zr_origin_112));
            '__zr_blk_115: {
                break '__zr_blk_115 identity(max + 1);
            }
        })) {
            Ok(__zr_tmp_116) => {
                ::std::result::Result::Ok(__zr_tmp_116)
            },
            Err(__zr_tmp_117) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_117.as_ref(), __zr_origin_112) { ::std::panic::resume_unwind(__zr_tmp_117); }
                ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_117.as_ref()) })
            },
        }
    } { ::std::result::Result::Ok(__zr_value_118) => (Some(__zr_value_118), None), ::std::result::Result::Err(__zr_error_119) => (None, Some(__zr_error_119)) });
    println!("{}", (argOverflow).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let nums: Vec<i32> = vec![1, 2];
    let (length, e) = (match {
        let __zr_origin_120 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_122 = crate::zr_rt::Origin::enter(Some(__zr_origin_120));
            '__zr_blk_123: {
                break '__zr_blk_123 ((nums).len());
            }
        })) {
            Ok(__zr_tmp_124) => {
                ::std::result::Result::Ok(__zr_tmp_124)
            },
            Err(__zr_tmp_125) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_125.as_ref(), __zr_origin_120) { ::std::panic::resume_unwind(__zr_tmp_125); }
                ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_125.as_ref()) })
            },
        }
    } { ::std::result::Result::Ok(__zr_value_126) => (Some(__zr_value_126), None), ::std::result::Result::Err(__zr_error_127) => (None, Some(__zr_error_127)) });
    if !(e).is_some() {
        println!("{}", (length).unwrap() + 1usize);
    }
    let (blockLength, blockError) = (match {
        let __zr_origin_128 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_130 = crate::zr_rt::Origin::enter(Some(__zr_origin_128));
            '__zr_blk_131: {
                break '__zr_blk_131 ((nums).len());
            }
        })) {
            Ok(__zr_tmp_132) => {
                ::std::result::Result::Ok(__zr_tmp_132)
            },
            Err(__zr_tmp_133) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_133.as_ref(), __zr_origin_128) { ::std::panic::resume_unwind(__zr_tmp_133); }
                ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_133.as_ref()) })
            },
        }
    } { ::std::result::Result::Ok(__zr_value_134) => (Some(__zr_value_134), None), ::std::result::Result::Err(__zr_error_135) => (None, Some(__zr_error_135)) });
    if !(blockError).is_some() {
        println!("{}", (blockLength).unwrap() + 1usize);
    }
    let (value, readError) = (match read(&(Box { n: 7 })) { ::std::result::Result::Ok(__zr_value_136) => (Some(__zr_value_136), None), ::std::result::Result::Err(__zr_error_137) => (None, Some(__zr_error_137)) });
    if !(readError).is_some() {
        println!("{}", (value).unwrap() + 1);
    }
    let (_, deepError) = (match readDeep(&(Box { n: 2000000000 })) { ::std::result::Result::Ok(__zr_value_138) => (Some(__zr_value_138), None), ::std::result::Result::Err(__zr_error_139) => (None, Some(__zr_error_139)) });
    println!("{}", (deepError).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (_, deferError) = (match {
        let __zr_origin_140 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_142 = crate::zr_rt::Origin::enter(Some(__zr_origin_140));
            '__zr_blk_143: {
                let mut __zr_pending_149: ::std::option::Option<(Option<u64>, i32)> = ::std::option::Option::None;
                enum __zr_flow_150<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                let __zr_once_153 = crate::zr_rt::Once;
                let mut __zr_result_154 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_150<(), i32> {
                    ::std::mem::drop(__zr_once_153);
                    __zr_flow_150::Value({
                        let __zr_defer_origin_144 = Some(__zr_origin_140);
                        let mut __zr_task_arg_49 = 2000000000;
                        __zr_pending_149 = ::std::option::Option::Some((__zr_defer_origin_144, __zr_task_arg_49));
                        return __zr_flow_150::Exit0(1);
                    })
                }));
                let __zr_failed_155 = __zr_result_154.is_err();
                let mut __zr_cleanup_result_156: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some((mut __zr_deferred_145, mut __zr_deferred_146)) = __zr_pending_149.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_156, __zr_failed_155, || {
                        let mut __zr_deferred_145 = __zr_deferred_145;
                        let mut __zr_deferred_146 = __zr_deferred_146;
                        let __zr_origin_157 = crate::zr_rt::Origin::enter(__zr_deferred_145);
                        __zr_checked_4(__zr_deferred_146, (__zr_deferred_145).unwrap());
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_158) = __zr_cleanup_result_156 { __zr_result_154 = ::std::result::Result::Err(__zr_cleanup_failure_158); }
                match __zr_result_154 {
                    Ok(__zr_flow_150::Value(__zr_tmp_151)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_150::Exit0(__zr_tmp_151)) => {
                        break '__zr_blk_143 __zr_tmp_151;
                    },
                    Err(__zr_tmp_152) => {
                        ::std::panic::resume_unwind(__zr_tmp_152)
                    },
                }
            }
        })) {
            Ok(__zr_tmp_159) => {
                ::std::result::Result::Ok(__zr_tmp_159)
            },
            Err(__zr_tmp_160) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_160.as_ref(), __zr_origin_140) { ::std::panic::resume_unwind(__zr_tmp_160); }
                ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_160.as_ref()) })
            },
        }
    } { ::std::result::Result::Ok(__zr_value_161) => (Some(__zr_value_161), None), ::std::result::Result::Err(__zr_error_162) => (None, Some(__zr_error_162)) });
    println!("{}", (deferError).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let _ = {
        let __zr_origin_163 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_165 = crate::zr_rt::Origin::enter(Some(__zr_origin_163));
            '__zr_blk_166: {
                max += 1;
                println!("no llega");
            }
        })) {
            Ok(__zr_tmp_167) => {
                ::std::result::Result::Ok(__zr_tmp_167)
            },
            Err(__zr_tmp_168) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_168.as_ref(), __zr_origin_163) { ::std::panic::resume_unwind(__zr_tmp_168); }
                ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_168.as_ref()) })
            },
        }
    };
    println!("siguió");
    let printed: ::std::result::Result<(), ZrError> = {
        let __zr_origin_169 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_171 = crate::zr_rt::Origin::enter(Some(__zr_origin_169));
            '__zr_blk_172: {
                println!("void");
                break '__zr_blk_172;
            }
        })) {
            Ok(__zr_tmp_173) => {
                ::std::result::Result::Ok(__zr_tmp_173)
            },
            Err(__zr_tmp_174) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_174.as_ref(), __zr_origin_169) { ::std::panic::resume_unwind(__zr_tmp_174); }
                ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_174.as_ref()) })
            },
        }
    };
    let (_, printError) = (match printed { ::std::result::Result::Ok(__zr_value_175) => ((), None), ::std::result::Result::Err(__zr_error_176) => ((), Some(__zr_error_176)) });
    println!("{}", (printError).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", 1.0 / 0.0);
}
