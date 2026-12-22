#![forbid(unsafe_code)]
// Generado por zer desde checked_depth.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

pub(crate) trait ZrErrorTrait: 'static {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait>;
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait;
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait;
    fn __zr_report(&self) -> ::std::string::String { self.errmsg() }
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
        if let Some(chain) = payload.downcast_ref::<FailureChain>() { return is_arithmetic_origin(chain.latest.as_ref(), origin); }
        let native = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied());
        PANIC_ORIGIN.with(|p| p.get()) == Some(origin) && native.is_some_and(|message| {
            message.starts_with("attempt to ") && (message.ends_with("with overflow") || message.ends_with("by zero") || message.ends_with("divisor of zero"))
        })
    }
    #[derive(Clone)]
    struct ChainedError(super::ZrError, super::ZrError);
    impl super::ZrErrorTrait for ChainedError {
        fn __zr_clone_error(&self) -> super::ZrError { Box::new(self.clone()) }
        fn __zr_error_view(&self) -> &dyn super::ZrErrorTrait { self }
        fn __zr_error_view_mut(&mut self) -> &mut dyn super::ZrErrorTrait { self }
        fn errmsg(&self) -> String { self.0.errmsg() }
        fn __zr_report(&self) -> String { format!("{}\nfallo anterior: {}", self.0.as_ref().__zr_report(), self.1.as_ref().__zr_report()) }
    }
    pub(super) fn caught_error(payload: ::std::boxed::Box<dyn ::std::any::Any + Send>) -> super::ZrError {
        let payload = match payload.downcast::<FailureChain>() {
            Ok(chain) => return Box::new(ChainedError(caught_error(chain.latest), caught_error(chain.previous))),
            Err(payload) => payload,
        };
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
        if let Some(chain) = payload.downcast_ref::<FailureChain>() { return format!("{}\nfallo anterior: {}", message(chain.latest.as_ref()), message(chain.previous.as_ref())); }
        let message = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap_or("fallo de la máquina");
        if message.contains("overflow") { "overflow entero".to_string() }
        else if message.contains("divide by zero") || message.contains("divisor of zero") { "división entera por cero".to_string() }
        else if message.contains("index out of bounds") { "índice fuera de rango".to_string() }
        else if message.contains("Option::unwrap()") { "valor vacío: revisa si es nil".to_string() }
        else { message.to_string() }
    }
    struct FailureChain { latest: CleanupFailure, previous: CleanupFailure }
    pub(super) fn cleanup_failed<T>(result: &mut Result<T, CleanupFailure>, error: CleanupFailure) {
        match result {
            Ok(_) => *result = Err(error),
            Err(current) => {
                let previous = ::std::mem::replace(current, Box::new(()));
                *current = Box::new(FailureChain { latest: error, previous });
            }
        }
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
            let unwinding = ::std::thread::panicking();
            if let Some(error) = self.finish(unwinding) { if !unwinding { ::std::panic::resume_unwind(error); } }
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
            Err(error) => cleanup_failed(result, error),
            _ => { if original_failure || result.is_err() { PANIC_ORIGIN.with(|p| p.set(origin)); } }
        }
    }
}

pub(crate) trait Reader: 'static {
    fn __zr_tmp_8(&self) -> ::std::boxed::Box<dyn Reader>;
    fn __zr_tmp_9(&self) -> &dyn Reader;
    fn __zr_tmp_10(&mut self) -> &mut dyn Reader;
    fn read(&self) -> i32;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Reader> {
    fn clone(&self) -> Self { self.__zr_tmp_8() }
}
impl Reader for ::std::boxed::Box<dyn Reader> {
    fn __zr_tmp_8(&self) -> ::std::boxed::Box<dyn Reader> { Reader::__zr_tmp_8(&**self) }
    fn __zr_tmp_9(&self) -> &dyn Reader { &**self }
    fn __zr_tmp_10(&mut self) -> &mut dyn Reader { &mut **self }
    fn read(&self) -> i32 { Reader::read(&**self) }
}

#[derive(Clone, Copy)]
struct Caja {
    n: i32,
}

impl Caja {
    fn read(&self) -> i32 {
        let __zr_call_origin_11 = crate::zr_rt::arrow_origin();
        let __zr_origin_12 = crate::zr_rt::Origin::enter(__zr_call_origin_11);
        return self.n * 2;
    }

    fn __zr_checked_6(&self, __zr_origin_param_7: u64) -> i32 {
        let __zr_call_origin_13 = Some(__zr_origin_param_7);
        let __zr_origin_14 = crate::zr_rt::Origin::enter(__zr_call_origin_13);
        return i32::checked_mul(self.n, 2).expect("attempt to calculate with overflow");
    }
}

impl Reader for Caja {
    fn __zr_tmp_8(&self) -> ::std::boxed::Box<dyn Reader> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_9(&self) -> &dyn Reader { self }
    fn __zr_tmp_10(&mut self) -> &mut dyn Reader { self }
    fn read(&self) -> i32 { match crate::zr_rt::arrow_origin() { ::std::option::Option::Some(__zr_origin_15) => Caja::__zr_checked_6(self, __zr_origin_15), _ => Caja::read(self) } }
}

fn double(n: i32) -> i32 {
    let __zr_call_origin_16 = crate::zr_rt::arrow_origin();
    let __zr_origin_17 = crate::zr_rt::Origin::enter(__zr_call_origin_16);
    return n * 2;
}

fn __zr_checked_0(n: i32, __zr_origin_param_1: u64) -> i32 {
    let __zr_call_origin_18 = Some(__zr_origin_param_1);
    let __zr_origin_19 = crate::zr_rt::Origin::enter(__zr_call_origin_18);
    return i32::checked_mul(n, 2).expect("attempt to calculate with overflow");
}

fn indirect(n: i32) -> i32 {
    let __zr_call_origin_20 = crate::zr_rt::arrow_origin();
    let __zr_origin_21 = crate::zr_rt::Origin::enter(__zr_call_origin_20);
    return double(n);
}

fn __zr_checked_2(n: i32, __zr_origin_param_3: u64) -> i32 {
    let __zr_call_origin_22 = Some(__zr_origin_param_3);
    let __zr_origin_23 = crate::zr_rt::Origin::enter(__zr_call_origin_22);
    return double(n);
}

fn identity(n: i32) -> i32 {
    let __zr_call_origin_24 = crate::zr_rt::arrow_origin();
    let __zr_origin_25 = crate::zr_rt::Origin::enter(__zr_call_origin_24);
    return n;
}

fn printDouble(n: i32) {
    let __zr_call_origin_26 = crate::zr_rt::arrow_origin();
    let __zr_origin_27 = crate::zr_rt::Origin::enter(__zr_call_origin_26);
    println!("{}", n * 2);
}

fn __zr_checked_4(n: i32, __zr_origin_param_5: u64) {
    let __zr_call_origin_28 = Some(__zr_origin_param_5);
    let __zr_origin_29 = crate::zr_rt::Origin::enter(__zr_call_origin_28);
    println!("{}", i32::checked_mul(n, 2).expect("attempt to calculate with overflow"));
}

fn read<__zr_tmp_30: Reader + ?Sized>(r#box: &__zr_tmp_30) -> ::std::result::Result<i32, ZrError> {
    let __zr_call_origin_31 = crate::zr_rt::arrow_origin();
    let __zr_origin_32 = crate::zr_rt::Origin::enter(__zr_call_origin_31);
    return {
        let __zr_origin_33 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_35 = crate::zr_rt::Origin::enter(Some(__zr_origin_33));
            '__zr_blk_36: {
                break '__zr_blk_36 Reader::read(r#box);
            }
        })) {
            Ok(__zr_tmp_37) => {
                ::std::result::Result::Ok(__zr_tmp_37)
            },
            Err(__zr_tmp_38) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_38.as_ref(), __zr_origin_33) { ::std::panic::resume_unwind(__zr_tmp_38); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_38))
            },
        }
    };
}

fn readDeep<__zr_tmp_39: Reader + ?Sized>(r#box: &__zr_tmp_39) -> ::std::result::Result<i32, ZrError> {
    let __zr_call_origin_40 = crate::zr_rt::arrow_origin();
    let __zr_origin_41 = crate::zr_rt::Origin::enter(__zr_call_origin_40);
    return {
        let __zr_origin_42 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_44 = crate::zr_rt::Origin::enter(Some(__zr_origin_42));
            '__zr_blk_45: {
                break '__zr_blk_45 ({ let __zr_receiver_46 = r#box; crate::zr_rt::checked_arrow(__zr_origin_42, || Reader::read(__zr_receiver_46)) });
            }
        })) {
            Ok(__zr_tmp_47) => {
                ::std::result::Result::Ok(__zr_tmp_47)
            },
            Err(__zr_tmp_48) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_48.as_ref(), __zr_origin_42) { ::std::panic::resume_unwind(__zr_tmp_48); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_48))
            },
        }
    };
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_call_origin_49 = crate::zr_rt::arrow_origin();
    let __zr_origin_50 = crate::zr_rt::Origin::enter(__zr_call_origin_49);
    let (_, overflow) = (match {
        let __zr_origin_51 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_53 = crate::zr_rt::Origin::enter(Some(__zr_origin_51));
            '__zr_blk_54: {
                break '__zr_blk_54 __zr_checked_0(2000000000, __zr_origin_51);
            }
        })) {
            Ok(__zr_tmp_55) => {
                ::std::result::Result::Ok(__zr_tmp_55)
            },
            Err(__zr_tmp_56) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_56.as_ref(), __zr_origin_51) { ::std::panic::resume_unwind(__zr_tmp_56); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_56))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_57) => (Some(__zr_value_57), None), ::std::result::Result::Err(__zr_error_58) => (None, Some(__zr_error_58)) });
    println!("{}", (overflow).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (_, blockOverflow) = (match {
        let __zr_origin_59 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_61 = crate::zr_rt::Origin::enter(Some(__zr_origin_59));
            '__zr_blk_62: {
                break '__zr_blk_62 __zr_checked_0(2000000000, __zr_origin_59);
            }
        })) {
            Ok(__zr_tmp_63) => {
                ::std::result::Result::Ok(__zr_tmp_63)
            },
            Err(__zr_tmp_64) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_64.as_ref(), __zr_origin_59) { ::std::panic::resume_unwind(__zr_tmp_64); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_64))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_65) => (Some(__zr_value_65), None), ::std::result::Result::Err(__zr_error_66) => (None, Some(__zr_error_66)) });
    println!("{}", (blockOverflow).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_68: {
                let (_, e) = (match {
                    let __zr_origin_69 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_71 = crate::zr_rt::Origin::enter(Some(__zr_origin_69));
                        '__zr_blk_72: {
                            break '__zr_blk_72 double(2000000000);
                        }
                    })) {
                        Ok(__zr_tmp_73) => {
                            ::std::result::Result::Ok(__zr_tmp_73)
                        },
                        Err(__zr_tmp_74) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_74.as_ref(), __zr_origin_69) { ::std::panic::resume_unwind(__zr_tmp_74); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_74))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_75) => (Some(__zr_value_75), None), ::std::result::Result::Err(__zr_error_76) => (None, Some(__zr_error_76)) });
            }
        })) {
            Ok(__zr_tmp_77) => {
                __zr_tmp_77
            },
            Err(__zr_tmp_78) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_78);
                '__zr_blk_68: {
                    println!("llamada: {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_80: {
                let (_, e) = (match {
                    let __zr_origin_81 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_83 = crate::zr_rt::Origin::enter(Some(__zr_origin_81));
                        '__zr_blk_84: {
                            break '__zr_blk_84 double(2000000000);
                        }
                    })) {
                        Ok(__zr_tmp_85) => {
                            ::std::result::Result::Ok(__zr_tmp_85)
                        },
                        Err(__zr_tmp_86) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_86.as_ref(), __zr_origin_81) { ::std::panic::resume_unwind(__zr_tmp_86); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_86))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_87) => (Some(__zr_value_87), None), ::std::result::Result::Err(__zr_error_88) => (None, Some(__zr_error_88)) });
            }
        })) {
            Ok(__zr_tmp_89) => {
                __zr_tmp_89
            },
            Err(__zr_tmp_90) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_90);
                '__zr_blk_80: {
                    println!("bloque: {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_92: {
                let (_, e) = (match {
                    let __zr_origin_93 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_95 = crate::zr_rt::Origin::enter(Some(__zr_origin_93));
                        '__zr_blk_96: {
                            break '__zr_blk_96 __zr_checked_2(2000000000, __zr_origin_93);
                        }
                    })) {
                        Ok(__zr_tmp_97) => {
                            ::std::result::Result::Ok(__zr_tmp_97)
                        },
                        Err(__zr_tmp_98) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_98.as_ref(), __zr_origin_93) { ::std::panic::resume_unwind(__zr_tmp_98); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_98))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_99) => (Some(__zr_value_99), None), ::std::result::Result::Err(__zr_error_100) => (None, Some(__zr_error_100)) });
            }
        })) {
            Ok(__zr_tmp_101) => {
                __zr_tmp_101
            },
            Err(__zr_tmp_102) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_102);
                '__zr_blk_92: {
                    println!("profundidad: {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_104: {
                let (_, innerError) = (match {
                    let __zr_origin_105 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_107 = crate::zr_rt::Origin::enter(Some(__zr_origin_105));
                        '__zr_blk_108: {
                            {
                                '__zr_blk_109: {
                                    break '__zr_blk_108 double(2000000000);
                                }
                            };
                        }
                    })) {
                        Ok(__zr_tmp_110) => {
                            ::std::result::Result::Ok(__zr_tmp_110)
                        },
                        Err(__zr_tmp_111) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_111.as_ref(), __zr_origin_105) { ::std::panic::resume_unwind(__zr_tmp_111); }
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
                let mut e = crate::zr_rt::caught_error(__zr_tmp_115);
                '__zr_blk_104: {
                    println!("checked anidado: {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
    let mut max: i32 = 2147483647;
    let (_, argOverflow) = (match {
        let __zr_origin_116 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_118 = crate::zr_rt::Origin::enter(Some(__zr_origin_116));
            '__zr_blk_119: {
                break '__zr_blk_119 identity(i32::checked_add(max, 1).expect("attempt to calculate with overflow"));
            }
        })) {
            Ok(__zr_tmp_120) => {
                ::std::result::Result::Ok(__zr_tmp_120)
            },
            Err(__zr_tmp_121) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_121.as_ref(), __zr_origin_116) { ::std::panic::resume_unwind(__zr_tmp_121); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_121))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_122) => (Some(__zr_value_122), None), ::std::result::Result::Err(__zr_error_123) => (None, Some(__zr_error_123)) });
    println!("{}", (argOverflow).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let nums: Vec<i32> = vec![1, 2];
    let (length, e) = (match {
        let __zr_origin_124 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_126 = crate::zr_rt::Origin::enter(Some(__zr_origin_124));
            '__zr_blk_127: {
                break '__zr_blk_127 ((nums).len());
            }
        })) {
            Ok(__zr_tmp_128) => {
                ::std::result::Result::Ok(__zr_tmp_128)
            },
            Err(__zr_tmp_129) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_129.as_ref(), __zr_origin_124) { ::std::panic::resume_unwind(__zr_tmp_129); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_129))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_130) => (Some(__zr_value_130), None), ::std::result::Result::Err(__zr_error_131) => (None, Some(__zr_error_131)) });
    if !(e).is_some() {
        println!("{}", (length).unwrap() + 1usize);
    }
    let (blockLength, blockError) = (match {
        let __zr_origin_132 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_134 = crate::zr_rt::Origin::enter(Some(__zr_origin_132));
            '__zr_blk_135: {
                break '__zr_blk_135 ((nums).len());
            }
        })) {
            Ok(__zr_tmp_136) => {
                ::std::result::Result::Ok(__zr_tmp_136)
            },
            Err(__zr_tmp_137) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_137.as_ref(), __zr_origin_132) { ::std::panic::resume_unwind(__zr_tmp_137); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_137))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_138) => (Some(__zr_value_138), None), ::std::result::Result::Err(__zr_error_139) => (None, Some(__zr_error_139)) });
    if !(blockError).is_some() {
        println!("{}", (blockLength).unwrap() + 1usize);
    }
    let (value, readError) = (match read(&(Caja { n: 7 })) { ::std::result::Result::Ok(__zr_value_140) => (Some(__zr_value_140), None), ::std::result::Result::Err(__zr_error_141) => (None, Some(__zr_error_141)) });
    if !(readError).is_some() {
        println!("{}", (value).unwrap() + 1);
    }
    let (_, deepError) = (match readDeep(&(Caja { n: 2000000000 })) { ::std::result::Result::Ok(__zr_value_142) => (Some(__zr_value_142), None), ::std::result::Result::Err(__zr_error_143) => (None, Some(__zr_error_143)) });
    println!("{}", (deepError).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (_, deferError) = (match {
        let __zr_origin_144 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_146 = crate::zr_rt::Origin::enter(Some(__zr_origin_144));
            '__zr_blk_147: {
                let mut __zr_pending_152: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                enum __zr_flow_153<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                let __zr_once_156 = crate::zr_rt::Once;
                let mut __zr_result_157 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_153<(), i32> {
                    ::std::mem::drop(__zr_once_156);
                    __zr_flow_153::Value({
                        let __zr_defer_origin_148 = Some(__zr_origin_144);
                        __zr_pending_152 = ::std::option::Option::Some((__zr_defer_origin_148,));
                        return __zr_flow_153::Exit0(1);
                    })
                }));
                let __zr_failed_158 = __zr_result_157.is_err();
                let mut __zr_cleanup_result_159: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some((mut __zr_deferred_149,)) = __zr_pending_152.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_159, __zr_failed_158, || {
                        let mut __zr_deferred_149 = __zr_deferred_149;
                        let __zr_origin_160 = crate::zr_rt::Origin::enter(__zr_deferred_149);
                        let __zr_origin_161 = __zr_deferred_149.unwrap();
                        __zr_checked_4(2000000000, __zr_origin_161);
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_162) = __zr_cleanup_result_159 { crate::zr_rt::cleanup_failed(&mut __zr_result_157, __zr_cleanup_failure_162); }
                match __zr_result_157 {
                    Ok(__zr_flow_153::Value(__zr_tmp_154)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_153::Exit0(__zr_tmp_154)) => {
                        break '__zr_blk_147 __zr_tmp_154;
                    },
                    Err(__zr_tmp_155) => {
                        ::std::panic::resume_unwind(__zr_tmp_155)
                    },
                }
            }
        })) {
            Ok(__zr_tmp_163) => {
                ::std::result::Result::Ok(__zr_tmp_163)
            },
            Err(__zr_tmp_164) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_164.as_ref(), __zr_origin_144) { ::std::panic::resume_unwind(__zr_tmp_164); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_164))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_165) => (Some(__zr_value_165), None), ::std::result::Result::Err(__zr_error_166) => (None, Some(__zr_error_166)) });
    println!("{}", (deferError).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let _ = {
        let __zr_origin_167 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_169 = crate::zr_rt::Origin::enter(Some(__zr_origin_167));
            '__zr_blk_170: {
                max = i32::checked_add(max, 1).expect("attempt to calculate with overflow");
                println!("no llega");
            }
        })) {
            Ok(__zr_tmp_171) => {
                ::std::result::Result::Ok(__zr_tmp_171)
            },
            Err(__zr_tmp_172) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_172.as_ref(), __zr_origin_167) { ::std::panic::resume_unwind(__zr_tmp_172); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_172))
            },
        }
    };
    println!("siguió");
    let printed: ::std::result::Result<(), ZrError> = {
        let __zr_origin_173 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_175 = crate::zr_rt::Origin::enter(Some(__zr_origin_173));
            '__zr_blk_176: {
                println!("void");
                break '__zr_blk_176;
            }
        })) {
            Ok(__zr_tmp_177) => {
                ::std::result::Result::Ok(__zr_tmp_177)
            },
            Err(__zr_tmp_178) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_178.as_ref(), __zr_origin_173) { ::std::panic::resume_unwind(__zr_tmp_178); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_178))
            },
        }
    };
    let (_, printError) = (match printed { ::std::result::Result::Ok(__zr_value_179) => ((), None), ::std::result::Result::Err(__zr_error_180) => ((), Some(__zr_error_180)) });
    println!("{}", (printError).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", 1.0 / 0.0);
}
