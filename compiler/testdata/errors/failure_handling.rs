#![forbid(unsafe_code)]
// Generado por zer desde failure_handling.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

pub(crate) trait ZrErrorTrait: 'static + Send {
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
    pub(super) fn raise(error: super::ZrError) -> ! { ::std::panic::panic_any(error) }
    pub(super) fn caught_error(payload: ::std::boxed::Box<dyn ::std::any::Any + Send>) -> super::ZrError {
        let payload = match payload.downcast::<super::ZrError>() { Ok(error) => return *error, Err(payload) => payload };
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
        if let Some(e) = payload.downcast_ref::<super::ZrError>() { return e.to_string(); }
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

fn risky() -> i32 {
    let __zr_call_origin_0 = crate::zr_rt::arrow_origin();
    let __zr_origin_1 = crate::zr_rt::Origin::enter(__zr_call_origin_0);
    crate::zr_rt::raise(ZrError::from(("falló").to_string()));
}

fn calleeOverflow() -> i32 {
    let __zr_call_origin_2 = crate::zr_rt::arrow_origin();
    let __zr_origin_3 = crate::zr_rt::Origin::enter(__zr_call_origin_2);
    let n: i32 = 2147483647;
    return n + 1;
}

fn rescued() -> i32 {
    let __zr_call_origin_4 = crate::zr_rt::arrow_origin();
    let __zr_origin_5 = crate::zr_rt::Origin::enter(__zr_call_origin_4);
    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
        let mut __zr_pending_11: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
        let __zr_once_15 = crate::zr_rt::Once;
        let mut __zr_result_16 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            ::std::mem::drop(__zr_once_15);
            let __zr_defer_origin_7 = __zr_call_origin_4;
            __zr_pending_11 = ::std::option::Option::Some((__zr_defer_origin_7,));
            crate::zr_rt::fail(&("función").to_string());
        }));
        let __zr_failed_17 = __zr_result_16.is_err();
        let mut __zr_cleanup_result_18: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
        if let ::std::option::Option::Some((mut __zr_deferred_8,)) = __zr_pending_11.take() {
            crate::zr_rt::cleanup(&mut __zr_cleanup_result_18, __zr_failed_17, || {
                let mut __zr_deferred_8 = __zr_deferred_8;
                let __zr_origin_19 = crate::zr_rt::Origin::enter(__zr_deferred_8);
                println!("limpieza función");
            });
        }
        if let ::std::result::Result::Err(__zr_cleanup_failure_20) = __zr_cleanup_result_18 { __zr_result_16 = ::std::result::Result::Err(__zr_cleanup_failure_20); }
        match __zr_result_16 {
            Ok(__zr_tmp_13) => {
                unreachable!()
            },
            Err(__zr_tmp_14) => {
                ::std::panic::resume_unwind(__zr_tmp_14)
            },
        }
    })) {
        Ok(__zr_tmp_21) => {
            unreachable!()
        },
        Err(__zr_tmp_22) => {
            let mut e = crate::zr_rt::caught_error(__zr_tmp_22);
            let mut __zr_pending_27: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
            enum __zr_flow_28<Value, Exit0> {
                Value(Value),
                Exit0(Exit0),
            }
            let __zr_once_31 = crate::zr_rt::Once;
            let mut __zr_result_32 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_28<(), i32> {
                ::std::mem::drop(__zr_once_31);
                __zr_flow_28::Value({
                    let __zr_defer_origin_23 = __zr_call_origin_4;
                    __zr_pending_27 = ::std::option::Option::Some((__zr_defer_origin_23,));
                    return __zr_flow_28::Exit0(6);
                })
            }));
            let __zr_failed_33 = __zr_result_32.is_err();
            let mut __zr_cleanup_result_34: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some((mut __zr_deferred_24,)) = __zr_pending_27.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_34, __zr_failed_33, || {
                    let mut __zr_deferred_24 = __zr_deferred_24;
                    let __zr_origin_35 = crate::zr_rt::Origin::enter(__zr_deferred_24);
                    println!("limpieza handler: {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_36) = __zr_cleanup_result_34 { __zr_result_32 = ::std::result::Result::Err(__zr_cleanup_failure_36); }
            match __zr_result_32 {
                Ok(__zr_flow_28::Value(__zr_tmp_29)) => {
                    unreachable!()
                },
                Ok(__zr_flow_28::Exit0(__zr_tmp_29)) => {
                    return __zr_tmp_29;
                },
                Err(__zr_tmp_30) => {
                    ::std::panic::resume_unwind(__zr_tmp_30)
                },
            }
        },
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_call_origin_37 = crate::zr_rt::arrow_origin();
    let __zr_origin_38 = crate::zr_rt::Origin::enter(__zr_call_origin_37);
    let mut __zr_live_41: crate::zr_rt::Live<i32> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_42: crate::zr_rt::Live<i32> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_43: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_44: crate::zr_rt::Live<Option<ZrError>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_45: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_46: crate::zr_rt::Live<Option<ZrError>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_47: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_48: crate::zr_rt::Live<Option<ZrError>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_pending_51: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
    let __zr_once_238 = crate::zr_rt::Once;
    let mut __zr_result_239 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
        ::std::mem::drop(__zr_once_238);
        println!("{}", rescued());
        __zr_live_41.0 = ::std::option::Option::Some(1);
        let __zr_defer_origin_39 = __zr_call_origin_37;
        __zr_pending_51 = ::std::option::Option::Some((__zr_defer_origin_39,));
        __zr_live_41.0 = ::std::option::Option::Some(2);
        __zr_live_42.0 = ::std::option::Option::Some({
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_54: {
                    let mut __zr_pending_59: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                    enum __zr_flow_60<Value, Exit0> {
                        Value(Value),
                        Exit0(Exit0),
                    }
                    let __zr_once_63 = crate::zr_rt::Once;
                    let mut __zr_result_64 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_60<(), i32> {
                        ::std::mem::drop(__zr_once_63);
                        __zr_flow_60::Value({
                            let __zr_defer_origin_55 = __zr_call_origin_37;
                            __zr_pending_59 = ::std::option::Option::Some((__zr_defer_origin_55,));
                            return __zr_flow_60::Exit0(risky());
                        })
                    }));
                    let __zr_failed_65 = __zr_result_64.is_err();
                    let mut __zr_cleanup_result_66: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                    if let ::std::option::Option::Some((mut __zr_deferred_56,)) = __zr_pending_59.take() {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_66, __zr_failed_65, || {
                            let mut __zr_deferred_56 = __zr_deferred_56;
                            let __zr_origin_67 = crate::zr_rt::Origin::enter(__zr_deferred_56);
                            println!("limpiar");
                        });
                    }
                    if let ::std::result::Result::Err(__zr_cleanup_failure_68) = __zr_cleanup_result_66 { __zr_result_64 = ::std::result::Result::Err(__zr_cleanup_failure_68); }
                    match __zr_result_64 {
                        Ok(__zr_flow_60::Value(__zr_tmp_61)) => {
                            unreachable!()
                        },
                        Ok(__zr_flow_60::Exit0(__zr_tmp_61)) => {
                            break '__zr_blk_54 __zr_tmp_61;
                        },
                        Err(__zr_tmp_62) => {
                            ::std::panic::resume_unwind(__zr_tmp_62)
                        },
                    }
                }
            })) {
                Ok(__zr_tmp_69) => {
                    __zr_tmp_69
                },
                Err(__zr_tmp_70) => {
                    let mut e = crate::zr_rt::caught_error(__zr_tmp_70);
                    '__zr_blk_54: {
                        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                        break '__zr_blk_54 5;
                    }
                },
            }
        });
        println!("{}", (*__zr_live_42));
        let (__zr_tmp_71, __zr_tmp_72) = (match {
            let __zr_origin_73 = crate::zr_rt::origin();
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                let __zr_origin_75 = crate::zr_rt::Origin::enter(Some(__zr_origin_73));
                '__zr_blk_76: {
                    break '__zr_blk_76 i32::checked_mul(3, 4).expect("attempt to calculate with overflow");
                }
            })) {
                Ok(__zr_tmp_77) => {
                    ::std::result::Result::Ok(__zr_tmp_77)
                },
                Err(__zr_tmp_78) => {
                    if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_78.as_ref(), __zr_origin_73) { ::std::panic::resume_unwind(__zr_tmp_78); }
                    ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_78))
                },
            }
        } { ::std::result::Result::Ok(__zr_value_79) => (Some(__zr_value_79), None), ::std::result::Result::Err(__zr_error_80) => (None, Some(__zr_error_80)) });
        __zr_live_43.0 = ::std::option::Option::Some(__zr_tmp_71);
        __zr_live_44.0 = ::std::option::Option::Some(__zr_tmp_72);
        if !((*__zr_live_44)).is_some() {
            println!("{}", ((*__zr_live_43)).unwrap() + 1);
        }
        let (__zr_tmp_81, __zr_tmp_82) = (match {
            let __zr_origin_83 = crate::zr_rt::origin();
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                let __zr_origin_85 = crate::zr_rt::Origin::enter(Some(__zr_origin_83));
                '__zr_blk_86: {
                    let max: i32 = 2147483647;
                    break '__zr_blk_86 i32::checked_add(max, 1).expect("attempt to calculate with overflow");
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
        __zr_live_45.0 = ::std::option::Option::Some(__zr_tmp_81);
        __zr_live_46.0 = ::std::option::Option::Some(__zr_tmp_82);
        println!("{}: {}", ((*__zr_live_45)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), ((*__zr_live_46)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        let (__zr_tmp_91, __zr_tmp_92) = (match {
            let __zr_origin_93 = crate::zr_rt::origin();
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                let __zr_origin_95 = crate::zr_rt::Origin::enter(Some(__zr_origin_93));
                '__zr_blk_96: {
                    let zero: i32 = 0;
                    break '__zr_blk_96 10 / zero;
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
        __zr_live_47.0 = ::std::option::Option::Some(__zr_tmp_91);
        __zr_live_48.0 = ::std::option::Option::Some(__zr_tmp_92);
        println!("{}: {}", ((*__zr_live_47)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), ((*__zr_live_48)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_102: {
                    let (d, err4) = (match {
                        let __zr_origin_103 = crate::zr_rt::origin();
                        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                            let __zr_origin_105 = crate::zr_rt::Origin::enter(Some(__zr_origin_103));
                            '__zr_blk_106: {
                                crate::zr_rt::fail(&("explícito").to_string());
                                break '__zr_blk_106 1;
                            }
                        })) {
                            Ok(__zr_tmp_107) => {
                                ::std::result::Result::Ok(__zr_tmp_107)
                            },
                            Err(__zr_tmp_108) => {
                                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_108.as_ref(), __zr_origin_103) { ::std::panic::resume_unwind(__zr_tmp_108); }
                                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_108))
                            },
                        }
                    } { ::std::result::Result::Ok(__zr_value_109) => (Some(__zr_value_109), None), ::std::result::Result::Err(__zr_error_110) => (None, Some(__zr_error_110)) });
                }
            })) {
                Ok(__zr_tmp_111) => {
                    __zr_tmp_111
                },
                Err(__zr_tmp_112) => {
                    let mut e = crate::zr_rt::caught_error(__zr_tmp_112);
                    '__zr_blk_102: {
                        println!("raise: {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                    }
                },
            }
        };
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_114: {
                    let (ignored, err5) = (match {
                        let __zr_origin_115 = crate::zr_rt::origin();
                        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                            let __zr_origin_117 = crate::zr_rt::Origin::enter(Some(__zr_origin_115));
                            '__zr_blk_118: {
                                break '__zr_blk_118 calleeOverflow();
                            }
                        })) {
                            Ok(__zr_tmp_119) => {
                                ::std::result::Result::Ok(__zr_tmp_119)
                            },
                            Err(__zr_tmp_120) => {
                                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_120.as_ref(), __zr_origin_115) { ::std::panic::resume_unwind(__zr_tmp_120); }
                                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_120))
                            },
                        }
                    } { ::std::result::Result::Ok(__zr_value_121) => (Some(__zr_value_121), None), ::std::result::Result::Err(__zr_error_122) => (None, Some(__zr_error_122)) });
                    println!("no");
                }
            })) {
                Ok(__zr_tmp_123) => {
                    __zr_tmp_123
                },
                Err(__zr_tmp_124) => {
                    let mut e = crate::zr_rt::caught_error(__zr_tmp_124);
                    '__zr_blk_114: {
                        println!("afuera: {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                    }
                },
            }
        };
        '__zr_blk_125: for i in 0..2 {
            let mut __zr_pending_130: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
            let __zr_once_134 = crate::zr_rt::Once;
            let mut __zr_result_135 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_134);
                let __zr_defer_origin_126 = __zr_call_origin_37;
                __zr_pending_130 = ::std::option::Option::Some((__zr_defer_origin_126,));
                println!("cuerpo {}", i);
            }));
            let __zr_failed_136 = __zr_result_135.is_err();
            let mut __zr_cleanup_result_137: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some((mut __zr_deferred_127,)) = __zr_pending_130.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_137, __zr_failed_136, || {
                    let mut __zr_deferred_127 = __zr_deferred_127;
                    let __zr_origin_138 = crate::zr_rt::Origin::enter(__zr_deferred_127);
                    println!("vuelta {}", i);
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_139) = __zr_cleanup_result_137 { __zr_result_135 = ::std::result::Result::Err(__zr_cleanup_failure_139); }
            match __zr_result_135 {
                Ok(__zr_tmp_132) => {
                    __zr_tmp_132
                },
                Err(__zr_tmp_133) => {
                    ::std::panic::resume_unwind(__zr_tmp_133)
                },
            }
        }
        {
            enum __zr_actions_143<P0> {
                Action0(P0),
            }
            let mut __zr_pending_144: ::std::vec::Vec<__zr_actions_143<(Option<u64>, String)>> = ::std::vec::Vec::new();
            let __zr_once_149 = crate::zr_rt::Once;
            let mut __zr_result_150 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_149);
                'files: for i in 0..2 {
                    '__zr_blk_146: for j in 0..2 {
                        let name: String = format!("{}{}", i, j);
                        let __zr_defer_origin_140 = __zr_call_origin_37;
                        __zr_pending_144.push(__zr_actions_143::Action0((__zr_defer_origin_140, name)));
                    }
                }
            }));
            let __zr_failed_151 = __zr_result_150.is_err();
            let mut __zr_cleanup_result_152: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            while let ::std::option::Option::Some(__zr_action_153) = __zr_pending_144.pop() {
                match __zr_action_153 {
                    __zr_actions_143::Action0((mut __zr_deferred_141, mut __zr_deferred_142)) => {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_152, __zr_failed_151, || {
                            let mut __zr_deferred_141 = __zr_deferred_141;
                            let mut __zr_deferred_142 = __zr_deferred_142;
                            let __zr_origin_154 = crate::zr_rt::Origin::enter(__zr_deferred_141);
                            println!("{}", __zr_deferred_142);
                        });
                    }
                }
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_155) = __zr_cleanup_result_152 { __zr_result_150 = ::std::result::Result::Err(__zr_cleanup_failure_155); }
            match __zr_result_150 {
                Ok(__zr_tmp_147) => {
                    __zr_tmp_147
                },
                Err(__zr_tmp_148) => {
                    ::std::panic::resume_unwind(__zr_tmp_148)
                },
            }
        }
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_157: {
                    crate::zr_rt::fail(&("primero").to_string());
                }
            })) {
                Ok(__zr_tmp_158) => {
                    __zr_tmp_158
                },
                Err(__zr_tmp_159) => {
                    let mut e = crate::zr_rt::caught_error(__zr_tmp_159);
                    '__zr_blk_157: {
                        {
                            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                                '__zr_blk_161: {
                                    crate::zr_rt::raise((*(&e)).clone());
                                }
                            })) {
                                Ok(__zr_tmp_162) => {
                                    __zr_tmp_162
                                },
                                Err(__zr_tmp_163) => {
                                    let mut other = crate::zr_rt::caught_error(__zr_tmp_163);
                                    '__zr_blk_161: {
                                        println!("redisparo: {}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&other)));
                                    }
                                },
                            }
                        };
                    }
                },
            }
        };
        '__zr_blk_164: for i in 0..2 {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                if i == 0 {
                    crate::zr_rt::fail(&("vuelta fallida").to_string());
                }
                println!("sigue {}", i);
            })) {
                Ok(__zr_tmp_166) => {
                    __zr_tmp_166
                },
                Err(__zr_tmp_167) => {
                    let mut e = crate::zr_rt::caught_error(__zr_tmp_167);
                    println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                },
            }
        }
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_169: {
                    let mut __zr_live_172: crate::zr_rt::Live<String> = crate::zr_rt::Live(::std::option::Option::None);
                    let mut __zr_pending_175: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                    let __zr_once_179 = crate::zr_rt::Once;
                    let mut __zr_result_180 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        ::std::mem::drop(__zr_once_179);
                        __zr_live_172.0 = ::std::option::Option::Some(String::from("recurso"));
                        let __zr_defer_origin_170 = __zr_call_origin_37;
                        __zr_pending_175 = ::std::option::Option::Some((__zr_defer_origin_170,));
                        crate::zr_rt::fail(&("local").to_string());
                    }));
                    let __zr_failed_181 = __zr_result_180.is_err();
                    let mut __zr_cleanup_result_182: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                    if let ::std::option::Option::Some((mut __zr_deferred_171,)) = __zr_pending_175.take() {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_182, __zr_failed_181, || {
                            let mut __zr_deferred_171 = __zr_deferred_171;
                            let __zr_origin_183 = crate::zr_rt::Origin::enter(__zr_deferred_171);
                            println!("{}", (*__zr_live_172));
                        });
                    }
                    if let ::std::result::Result::Err(__zr_cleanup_failure_184) = __zr_cleanup_result_182 { __zr_result_180 = ::std::result::Result::Err(__zr_cleanup_failure_184); }
                    match __zr_result_180 {
                        Ok(__zr_tmp_177) => {
                            __zr_tmp_177
                        },
                        Err(__zr_tmp_178) => {
                            ::std::panic::resume_unwind(__zr_tmp_178)
                        },
                    }
                }
            })) {
                Ok(__zr_tmp_185) => {
                    __zr_tmp_185
                },
                Err(__zr_tmp_186) => {
                    let mut e = crate::zr_rt::caught_error(__zr_tmp_186);
                    '__zr_blk_169: {
                        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                    }
                },
            }
        };
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_188: {
                    let mut __zr_pending_195: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                    let mut __zr_pending_196: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                    let __zr_once_200 = crate::zr_rt::Once;
                    let mut __zr_result_201 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        ::std::mem::drop(__zr_once_200);
                        let __zr_defer_origin_189 = __zr_call_origin_37;
                        __zr_pending_195 = ::std::option::Option::Some((__zr_defer_origin_189,));
                        let __zr_defer_origin_191 = __zr_call_origin_37;
                        __zr_pending_196 = ::std::option::Option::Some((__zr_defer_origin_191,));
                    }));
                    let __zr_failed_202 = __zr_result_201.is_err();
                    let mut __zr_cleanup_result_203: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                    if let ::std::option::Option::Some((mut __zr_deferred_192,)) = __zr_pending_196.take() {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_203, __zr_failed_202, || {
                            let mut __zr_deferred_192 = __zr_deferred_192;
                            let __zr_origin_204 = crate::zr_rt::Origin::enter(__zr_deferred_192);
                            println!("segundo defer");
                            crate::zr_rt::fail(&("primero").to_string());
                        });
                    }
                    if let ::std::option::Option::Some((mut __zr_deferred_190,)) = __zr_pending_195.take() {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_203, __zr_failed_202, || {
                            let mut __zr_deferred_190 = __zr_deferred_190;
                            let __zr_origin_205 = crate::zr_rt::Origin::enter(__zr_deferred_190);
                            crate::zr_rt::fail(&("último").to_string());
                        });
                    }
                    if let ::std::result::Result::Err(__zr_cleanup_failure_206) = __zr_cleanup_result_203 { __zr_result_201 = ::std::result::Result::Err(__zr_cleanup_failure_206); }
                    match __zr_result_201 {
                        Ok(__zr_tmp_198) => {
                            __zr_tmp_198
                        },
                        Err(__zr_tmp_199) => {
                            ::std::panic::resume_unwind(__zr_tmp_199)
                        },
                    }
                }
            })) {
                Ok(__zr_tmp_207) => {
                    __zr_tmp_207
                },
                Err(__zr_tmp_208) => {
                    let mut e = crate::zr_rt::caught_error(__zr_tmp_208);
                    '__zr_blk_188: {
                        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                    }
                },
            }
        };
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                '__zr_blk_210: {
                    let mut __zr_pending_215: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                    let __zr_once_219 = crate::zr_rt::Once;
                    let mut __zr_result_220 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        ::std::mem::drop(__zr_once_219);
                        let __zr_defer_origin_211 = __zr_call_origin_37;
                        __zr_pending_215 = ::std::option::Option::Some((__zr_defer_origin_211,));
                        crate::zr_rt::fail(&("original").to_string());
                    }));
                    let __zr_failed_221 = __zr_result_220.is_err();
                    let mut __zr_cleanup_result_222: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                    if let ::std::option::Option::Some((mut __zr_deferred_212,)) = __zr_pending_215.take() {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_222, __zr_failed_221, || {
                            let mut __zr_deferred_212 = __zr_deferred_212;
                            let __zr_origin_223 = crate::zr_rt::Origin::enter(__zr_deferred_212);
                            crate::zr_rt::fail(&("secundario").to_string());
                        });
                    }
                    if let ::std::result::Result::Err(__zr_cleanup_failure_224) = __zr_cleanup_result_222 { __zr_result_220 = ::std::result::Result::Err(__zr_cleanup_failure_224); }
                    match __zr_result_220 {
                        Ok(__zr_tmp_217) => {
                            __zr_tmp_217
                        },
                        Err(__zr_tmp_218) => {
                            ::std::panic::resume_unwind(__zr_tmp_218)
                        },
                    }
                }
            })) {
                Ok(__zr_tmp_225) => {
                    __zr_tmp_225
                },
                Err(__zr_tmp_226) => {
                    let mut e = crate::zr_rt::caught_error(__zr_tmp_226);
                    '__zr_blk_210: {
                        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                    }
                },
            }
        };
        if true {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                crate::zr_rt::fail(&("rama").to_string());
            })) {
                Ok(__zr_tmp_228) => {
                    __zr_tmp_228
                },
                Err(__zr_tmp_229) => {
                    let mut e = crate::zr_rt::caught_error(__zr_tmp_229);
                    println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                },
            }
        }
        match 1 {
            1 => {
                match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    {
                        crate::zr_rt::fail(&("switch").to_string());
                    }
                })) {
                    Ok(__zr_tmp_231) => {
                        __zr_tmp_231
                    },
                    Err(__zr_tmp_232) => {
                        let mut e = crate::zr_rt::caught_error(__zr_tmp_232);
                        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                    },
                }
            },
            _ => {
                match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    {
                        println!("no");
                    }
                })) {
                    Ok(__zr_tmp_234) => {
                        __zr_tmp_234
                    },
                    Err(__zr_tmp_235) => {
                        let mut e = crate::zr_rt::caught_error(__zr_tmp_235);
                        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                    },
                }
            },
        }
    }));
    let __zr_failed_240 = __zr_result_239.is_err();
    let mut __zr_cleanup_result_241: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some((mut __zr_deferred_40,)) = __zr_pending_51.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_241, __zr_failed_240, || {
            let mut __zr_deferred_40 = __zr_deferred_40;
            let __zr_origin_242 = crate::zr_rt::Origin::enter(__zr_deferred_40);
            println!("final {}", (*__zr_live_41));
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_243) = __zr_cleanup_result_241 { __zr_result_239 = ::std::result::Result::Err(__zr_cleanup_failure_243); }
    match __zr_result_239 {
        Ok(__zr_tmp_236) => {
            __zr_tmp_236
        },
        Err(__zr_tmp_237) => {
            ::std::panic::resume_unwind(__zr_tmp_237)
        },
    }
}
