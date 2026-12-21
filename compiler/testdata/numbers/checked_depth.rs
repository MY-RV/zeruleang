#![forbid(unsafe_code)]
// Generado por zer desde checked_depth.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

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
    fn __zr_tmp_7(&self) -> &dyn Reader;
    fn __zr_tmp_8(&mut self) -> &mut dyn Reader;
    fn read(&self) -> i32;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Reader> {
    fn clone(&self) -> Self { self.__zr_tmp_6() }
}
impl Reader for ::std::boxed::Box<dyn Reader> {
    fn __zr_tmp_6(&self) -> ::std::boxed::Box<dyn Reader> { Reader::__zr_tmp_6(&**self) }
    fn __zr_tmp_7(&self) -> &dyn Reader { &**self }
    fn __zr_tmp_8(&mut self) -> &mut dyn Reader { &mut **self }
    fn read(&self) -> i32 { Reader::read(&**self) }
}

#[derive(Clone, Copy)]
struct Caja {
    n: i32,
}

impl Caja {
    fn read(&self) -> i32 {
        let __zr_call_origin_9 = crate::zr_rt::arrow_origin();
        let __zr_origin_10 = crate::zr_rt::Origin::enter(__zr_call_origin_9);
        return self.n * 2;
    }
}

impl Reader for Caja {
    fn __zr_tmp_6(&self) -> ::std::boxed::Box<dyn Reader> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_7(&self) -> &dyn Reader { self }
    fn __zr_tmp_8(&mut self) -> &mut dyn Reader { self }
    fn read(&self) -> i32 { Caja::read(self) }
}

fn double(n: i32) -> i32 {
    let __zr_call_origin_11 = crate::zr_rt::arrow_origin();
    let __zr_origin_12 = crate::zr_rt::Origin::enter(__zr_call_origin_11);
    return n * 2;
}

fn __zr_checked_0(n: i32, __zr_origin_param_1: u64) -> i32 {
    let __zr_call_origin_13 = Some(__zr_origin_param_1);
    let __zr_origin_14 = crate::zr_rt::Origin::enter(__zr_call_origin_13);
    return n * 2;
}

fn indirect(n: i32) -> i32 {
    let __zr_call_origin_15 = crate::zr_rt::arrow_origin();
    let __zr_origin_16 = crate::zr_rt::Origin::enter(__zr_call_origin_15);
    return double(n);
}

fn __zr_checked_2(n: i32, __zr_origin_param_3: u64) -> i32 {
    let __zr_call_origin_17 = Some(__zr_origin_param_3);
    let __zr_origin_18 = crate::zr_rt::Origin::enter(__zr_call_origin_17);
    return double(n);
}

fn identity(n: i32) -> i32 {
    let __zr_call_origin_19 = crate::zr_rt::arrow_origin();
    let __zr_origin_20 = crate::zr_rt::Origin::enter(__zr_call_origin_19);
    return n;
}

fn printDouble(n: i32) {
    let __zr_call_origin_21 = crate::zr_rt::arrow_origin();
    let __zr_origin_22 = crate::zr_rt::Origin::enter(__zr_call_origin_21);
    println!("{}", n * 2);
}

fn __zr_checked_4(n: i32, __zr_origin_param_5: u64) {
    let __zr_call_origin_23 = Some(__zr_origin_param_5);
    let __zr_origin_24 = crate::zr_rt::Origin::enter(__zr_call_origin_23);
    println!("{}", n * 2);
}

fn read<__zr_tmp_25: Reader + ?Sized>(r#box: &__zr_tmp_25) -> ::std::result::Result<i32, ZrError> {
    let __zr_call_origin_26 = crate::zr_rt::arrow_origin();
    let __zr_origin_27 = crate::zr_rt::Origin::enter(__zr_call_origin_26);
    return {
        let __zr_origin_28 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_30 = crate::zr_rt::Origin::enter(Some(__zr_origin_28));
            '__zr_blk_31: {
                break '__zr_blk_31 Reader::read(r#box);
            }
        })) {
            Ok(__zr_tmp_32) => {
                ::std::result::Result::Ok(__zr_tmp_32)
            },
            Err(__zr_tmp_33) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_33.as_ref(), __zr_origin_28) { ::std::panic::resume_unwind(__zr_tmp_33); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_33))
            },
        }
    };
}

fn readDeep<__zr_tmp_34: Reader + ?Sized>(r#box: &__zr_tmp_34) -> ::std::result::Result<i32, ZrError> {
    let __zr_call_origin_35 = crate::zr_rt::arrow_origin();
    let __zr_origin_36 = crate::zr_rt::Origin::enter(__zr_call_origin_35);
    return {
        let __zr_origin_37 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_39 = crate::zr_rt::Origin::enter(Some(__zr_origin_37));
            '__zr_blk_40: {
                break '__zr_blk_40 ({ let __zr_receiver_41 = r#box; crate::zr_rt::checked_arrow(__zr_origin_37, || Reader::read(__zr_receiver_41)) });
            }
        })) {
            Ok(__zr_tmp_42) => {
                ::std::result::Result::Ok(__zr_tmp_42)
            },
            Err(__zr_tmp_43) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_43.as_ref(), __zr_origin_37) { ::std::panic::resume_unwind(__zr_tmp_43); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_43))
            },
        }
    };
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_call_origin_44 = crate::zr_rt::arrow_origin();
    let __zr_origin_45 = crate::zr_rt::Origin::enter(__zr_call_origin_44);
    let (_, overflow) = (match {
        let __zr_origin_46 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_48 = crate::zr_rt::Origin::enter(Some(__zr_origin_46));
            '__zr_blk_49: {
                break '__zr_blk_49 __zr_checked_0(2000000000, __zr_origin_46);
            }
        })) {
            Ok(__zr_tmp_50) => {
                ::std::result::Result::Ok(__zr_tmp_50)
            },
            Err(__zr_tmp_51) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_51.as_ref(), __zr_origin_46) { ::std::panic::resume_unwind(__zr_tmp_51); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_51))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_52) => (Some(__zr_value_52), None), ::std::result::Result::Err(__zr_error_53) => (None, Some(__zr_error_53)) });
    println!("{}", (overflow).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (_, blockOverflow) = (match {
        let __zr_origin_54 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_56 = crate::zr_rt::Origin::enter(Some(__zr_origin_54));
            '__zr_blk_57: {
                break '__zr_blk_57 __zr_checked_0(2000000000, __zr_origin_54);
            }
        })) {
            Ok(__zr_tmp_58) => {
                ::std::result::Result::Ok(__zr_tmp_58)
            },
            Err(__zr_tmp_59) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_59.as_ref(), __zr_origin_54) { ::std::panic::resume_unwind(__zr_tmp_59); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_59))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_60) => (Some(__zr_value_60), None), ::std::result::Result::Err(__zr_error_61) => (None, Some(__zr_error_61)) });
    println!("{}", (blockOverflow).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_63: {
                let (_, e) = (match {
                    let __zr_origin_64 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_66 = crate::zr_rt::Origin::enter(Some(__zr_origin_64));
                        '__zr_blk_67: {
                            break '__zr_blk_67 double(2000000000);
                        }
                    })) {
                        Ok(__zr_tmp_68) => {
                            ::std::result::Result::Ok(__zr_tmp_68)
                        },
                        Err(__zr_tmp_69) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_69.as_ref(), __zr_origin_64) { ::std::panic::resume_unwind(__zr_tmp_69); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_69))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_70) => (Some(__zr_value_70), None), ::std::result::Result::Err(__zr_error_71) => (None, Some(__zr_error_71)) });
            }
        })) {
            Ok(__zr_tmp_72) => {
                __zr_tmp_72
            },
            Err(__zr_tmp_73) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_73);
                '__zr_blk_63: {
                    println!("llamada: {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_75: {
                let (_, e) = (match {
                    let __zr_origin_76 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_78 = crate::zr_rt::Origin::enter(Some(__zr_origin_76));
                        '__zr_blk_79: {
                            break '__zr_blk_79 double(2000000000);
                        }
                    })) {
                        Ok(__zr_tmp_80) => {
                            ::std::result::Result::Ok(__zr_tmp_80)
                        },
                        Err(__zr_tmp_81) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_81.as_ref(), __zr_origin_76) { ::std::panic::resume_unwind(__zr_tmp_81); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_81))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_82) => (Some(__zr_value_82), None), ::std::result::Result::Err(__zr_error_83) => (None, Some(__zr_error_83)) });
            }
        })) {
            Ok(__zr_tmp_84) => {
                __zr_tmp_84
            },
            Err(__zr_tmp_85) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_85);
                '__zr_blk_75: {
                    println!("bloque: {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_87: {
                let (_, e) = (match {
                    let __zr_origin_88 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_90 = crate::zr_rt::Origin::enter(Some(__zr_origin_88));
                        '__zr_blk_91: {
                            break '__zr_blk_91 __zr_checked_2(2000000000, __zr_origin_88);
                        }
                    })) {
                        Ok(__zr_tmp_92) => {
                            ::std::result::Result::Ok(__zr_tmp_92)
                        },
                        Err(__zr_tmp_93) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_93.as_ref(), __zr_origin_88) { ::std::panic::resume_unwind(__zr_tmp_93); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_93))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_94) => (Some(__zr_value_94), None), ::std::result::Result::Err(__zr_error_95) => (None, Some(__zr_error_95)) });
            }
        })) {
            Ok(__zr_tmp_96) => {
                __zr_tmp_96
            },
            Err(__zr_tmp_97) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_97);
                '__zr_blk_87: {
                    println!("profundidad: {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_99: {
                let (_, innerError) = (match {
                    let __zr_origin_100 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_102 = crate::zr_rt::Origin::enter(Some(__zr_origin_100));
                        '__zr_blk_103: {
                            {
                                '__zr_blk_104: {
                                    break '__zr_blk_103 double(2000000000);
                                }
                            };
                        }
                    })) {
                        Ok(__zr_tmp_105) => {
                            ::std::result::Result::Ok(__zr_tmp_105)
                        },
                        Err(__zr_tmp_106) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_106.as_ref(), __zr_origin_100) { ::std::panic::resume_unwind(__zr_tmp_106); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_106))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_107) => (Some(__zr_value_107), None), ::std::result::Result::Err(__zr_error_108) => (None, Some(__zr_error_108)) });
            }
        })) {
            Ok(__zr_tmp_109) => {
                __zr_tmp_109
            },
            Err(__zr_tmp_110) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_110);
                '__zr_blk_99: {
                    println!("checked anidado: {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
    let mut max: i32 = 2147483647;
    let (_, argOverflow) = (match {
        let __zr_origin_111 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_113 = crate::zr_rt::Origin::enter(Some(__zr_origin_111));
            '__zr_blk_114: {
                break '__zr_blk_114 identity(max + 1);
            }
        })) {
            Ok(__zr_tmp_115) => {
                ::std::result::Result::Ok(__zr_tmp_115)
            },
            Err(__zr_tmp_116) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_116.as_ref(), __zr_origin_111) { ::std::panic::resume_unwind(__zr_tmp_116); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_116))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_117) => (Some(__zr_value_117), None), ::std::result::Result::Err(__zr_error_118) => (None, Some(__zr_error_118)) });
    println!("{}", (argOverflow).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let nums: Vec<i32> = vec![1, 2];
    let (length, e) = (match {
        let __zr_origin_119 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_121 = crate::zr_rt::Origin::enter(Some(__zr_origin_119));
            '__zr_blk_122: {
                break '__zr_blk_122 ((nums).len());
            }
        })) {
            Ok(__zr_tmp_123) => {
                ::std::result::Result::Ok(__zr_tmp_123)
            },
            Err(__zr_tmp_124) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_124.as_ref(), __zr_origin_119) { ::std::panic::resume_unwind(__zr_tmp_124); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_124))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_125) => (Some(__zr_value_125), None), ::std::result::Result::Err(__zr_error_126) => (None, Some(__zr_error_126)) });
    if !(e).is_some() {
        println!("{}", (length).unwrap() + 1usize);
    }
    let (blockLength, blockError) = (match {
        let __zr_origin_127 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_129 = crate::zr_rt::Origin::enter(Some(__zr_origin_127));
            '__zr_blk_130: {
                break '__zr_blk_130 ((nums).len());
            }
        })) {
            Ok(__zr_tmp_131) => {
                ::std::result::Result::Ok(__zr_tmp_131)
            },
            Err(__zr_tmp_132) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_132.as_ref(), __zr_origin_127) { ::std::panic::resume_unwind(__zr_tmp_132); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_132))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_133) => (Some(__zr_value_133), None), ::std::result::Result::Err(__zr_error_134) => (None, Some(__zr_error_134)) });
    if !(blockError).is_some() {
        println!("{}", (blockLength).unwrap() + 1usize);
    }
    let (value, readError) = (match read(&(Caja { n: 7 })) { ::std::result::Result::Ok(__zr_value_135) => (Some(__zr_value_135), None), ::std::result::Result::Err(__zr_error_136) => (None, Some(__zr_error_136)) });
    if !(readError).is_some() {
        println!("{}", (value).unwrap() + 1);
    }
    let (_, deepError) = (match readDeep(&(Caja { n: 2000000000 })) { ::std::result::Result::Ok(__zr_value_137) => (Some(__zr_value_137), None), ::std::result::Result::Err(__zr_error_138) => (None, Some(__zr_error_138)) });
    println!("{}", (deepError).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (_, deferError) = (match {
        let __zr_origin_139 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_141 = crate::zr_rt::Origin::enter(Some(__zr_origin_139));
            '__zr_blk_142: {
                let mut __zr_pending_148: ::std::option::Option<(Option<u64>, i32)> = ::std::option::Option::None;
                enum __zr_flow_149<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                let __zr_once_152 = crate::zr_rt::Once;
                let mut __zr_result_153 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_149<(), i32> {
                    ::std::mem::drop(__zr_once_152);
                    __zr_flow_149::Value({
                        let __zr_defer_origin_143 = Some(__zr_origin_139);
                        let mut __zr_task_arg_49 = 2000000000;
                        __zr_pending_148 = ::std::option::Option::Some((__zr_defer_origin_143, __zr_task_arg_49));
                        return __zr_flow_149::Exit0(1);
                    })
                }));
                let __zr_failed_154 = __zr_result_153.is_err();
                let mut __zr_cleanup_result_155: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some((mut __zr_deferred_144, mut __zr_deferred_145)) = __zr_pending_148.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_155, __zr_failed_154, || {
                        let mut __zr_deferred_144 = __zr_deferred_144;
                        let mut __zr_deferred_145 = __zr_deferred_145;
                        let __zr_origin_156 = crate::zr_rt::Origin::enter(__zr_deferred_144);
                        __zr_checked_4(__zr_deferred_145, (__zr_deferred_144).unwrap());
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_157) = __zr_cleanup_result_155 { __zr_result_153 = ::std::result::Result::Err(__zr_cleanup_failure_157); }
                match __zr_result_153 {
                    Ok(__zr_flow_149::Value(__zr_tmp_150)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_149::Exit0(__zr_tmp_150)) => {
                        break '__zr_blk_142 __zr_tmp_150;
                    },
                    Err(__zr_tmp_151) => {
                        ::std::panic::resume_unwind(__zr_tmp_151)
                    },
                }
            }
        })) {
            Ok(__zr_tmp_158) => {
                ::std::result::Result::Ok(__zr_tmp_158)
            },
            Err(__zr_tmp_159) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_159.as_ref(), __zr_origin_139) { ::std::panic::resume_unwind(__zr_tmp_159); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_159))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_160) => (Some(__zr_value_160), None), ::std::result::Result::Err(__zr_error_161) => (None, Some(__zr_error_161)) });
    println!("{}", (deferError).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let _ = {
        let __zr_origin_162 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_164 = crate::zr_rt::Origin::enter(Some(__zr_origin_162));
            '__zr_blk_165: {
                max += 1;
                println!("no llega");
            }
        })) {
            Ok(__zr_tmp_166) => {
                ::std::result::Result::Ok(__zr_tmp_166)
            },
            Err(__zr_tmp_167) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_167.as_ref(), __zr_origin_162) { ::std::panic::resume_unwind(__zr_tmp_167); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_167))
            },
        }
    };
    println!("siguió");
    let printed: ::std::result::Result<(), ZrError> = {
        let __zr_origin_168 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_170 = crate::zr_rt::Origin::enter(Some(__zr_origin_168));
            '__zr_blk_171: {
                println!("void");
                break '__zr_blk_171;
            }
        })) {
            Ok(__zr_tmp_172) => {
                ::std::result::Result::Ok(__zr_tmp_172)
            },
            Err(__zr_tmp_173) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_173.as_ref(), __zr_origin_168) { ::std::panic::resume_unwind(__zr_tmp_173); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_173))
            },
        }
    };
    let (_, printError) = (match printed { ::std::result::Result::Ok(__zr_value_174) => ((), None), ::std::result::Result::Err(__zr_error_175) => ((), Some(__zr_error_175)) });
    println!("{}", (printError).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", 1.0 / 0.0);
}
