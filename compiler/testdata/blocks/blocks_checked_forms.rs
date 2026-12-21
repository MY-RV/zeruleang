#![forbid(unsafe_code)]
// Generado por zer desde blocks_checked_forms.zr. No editar.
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

#[derive(Clone, Copy)]
struct Counter {
    n: i8,
}

#[derive(Clone, Copy)]
struct Caja<T: ::std::clone::Clone + 'static> {
    v: T,
}

impl Counter {
    fn bump(&mut self) -> i8 {
        let __zr_call_origin_8 = crate::zr_rt::arrow_origin();
        let __zr_origin_9 = crate::zr_rt::Origin::enter(__zr_call_origin_8);
        self.n += 100i8;
        return self.n;
    }

    fn __zr_checked_4(&mut self, __zr_origin_param_5: u64) -> i8 {
        let __zr_call_origin_10 = Some(__zr_origin_param_5);
        let __zr_origin_11 = crate::zr_rt::Origin::enter(__zr_call_origin_10);
        self.n += 100i8;
        return self.n;
    }
}

impl<T: ::std::clone::Clone + 'static> Caja<T> {
    fn get<'zr>(&'zr self, ok: bool) -> &'zr T {
        let __zr_call_origin_12 = crate::zr_rt::arrow_origin();
        let __zr_origin_13 = crate::zr_rt::Origin::enter(__zr_call_origin_12);
        if !ok {
            crate::zr_rt::fail(&("get").to_string());
        }
        return &(self.v);
    }
}

fn pick<'zr, T: ::std::clone::Clone + 'static>(x: &'zr T, ok: bool) -> &'zr T {
    let __zr_call_origin_14 = crate::zr_rt::arrow_origin();
    let __zr_origin_15 = crate::zr_rt::Origin::enter(__zr_call_origin_14);
    if !ok {
        crate::zr_rt::fail(&("pick").to_string());
    }
    return x;
}

fn __zr_checked_0<'zr, T: ::std::clone::Clone + 'static>(x: &'zr T, ok: bool, __zr_origin_param_1: u64) -> &'zr T {
    let __zr_call_origin_16 = Some(__zr_origin_param_1);
    let __zr_origin_17 = crate::zr_rt::Origin::enter(__zr_call_origin_16);
    if !ok {
        crate::zr_rt::fail(&("pick").to_string());
    }
    return x;
}

fn cleanup() -> i32 {
    let __zr_call_origin_18 = crate::zr_rt::arrow_origin();
    let __zr_origin_19 = crate::zr_rt::Origin::enter(__zr_call_origin_18);
    let mut __zr_pending_24: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
    enum __zr_flow_25<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    let __zr_once_28 = crate::zr_rt::Once;
    let mut __zr_result_29 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_25<(), i32> {
        ::std::mem::drop(__zr_once_28);
        __zr_flow_25::Value({
            let __zr_defer_origin_20 = __zr_call_origin_18;
            __zr_pending_24 = ::std::option::Option::Some((__zr_defer_origin_20,));
            return __zr_flow_25::Exit0(2);
        })
    }));
    let __zr_failed_30 = __zr_result_29.is_err();
    let mut __zr_cleanup_result_31: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some((mut __zr_deferred_21,)) = __zr_pending_24.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_31, __zr_failed_30, || {
            let mut __zr_deferred_21 = __zr_deferred_21;
            let __zr_origin_32 = crate::zr_rt::Origin::enter(__zr_deferred_21);
            crate::zr_rt::fail(&("cleanup").to_string());
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_33) = __zr_cleanup_result_31 { __zr_result_29 = ::std::result::Result::Err(__zr_cleanup_failure_33); }
    match __zr_result_29 {
        Ok(__zr_flow_25::Value(__zr_tmp_26)) => {
            unreachable!()
        },
        Ok(__zr_flow_25::Exit0(__zr_tmp_26)) => {
            return __zr_tmp_26;
        },
        Err(__zr_tmp_27) => {
            ::std::panic::resume_unwind(__zr_tmp_27)
        },
    }
}

fn __zr_checked_2(__zr_origin_param_3: u64) -> i32 {
    let __zr_call_origin_34 = Some(__zr_origin_param_3);
    let __zr_origin_35 = crate::zr_rt::Origin::enter(__zr_call_origin_34);
    let mut __zr_pending_40: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
    enum __zr_flow_41<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    let __zr_once_44 = crate::zr_rt::Once;
    let mut __zr_result_45 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_41<(), i32> {
        ::std::mem::drop(__zr_once_44);
        __zr_flow_41::Value({
            let __zr_defer_origin_36 = Some(__zr_origin_param_3);
            __zr_pending_40 = ::std::option::Option::Some((__zr_defer_origin_36,));
            return __zr_flow_41::Exit0(2);
        })
    }));
    let __zr_failed_46 = __zr_result_45.is_err();
    let mut __zr_cleanup_result_47: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some((mut __zr_deferred_37,)) = __zr_pending_40.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_47, __zr_failed_46, || {
            let mut __zr_deferred_37 = __zr_deferred_37;
            let __zr_origin_48 = crate::zr_rt::Origin::enter(__zr_deferred_37);
            crate::zr_rt::fail(&("cleanup").to_string());
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_49) = __zr_cleanup_result_47 { __zr_result_45 = ::std::result::Result::Err(__zr_cleanup_failure_49); }
    match __zr_result_45 {
        Ok(__zr_flow_41::Value(__zr_tmp_42)) => {
            unreachable!()
        },
        Ok(__zr_flow_41::Exit0(__zr_tmp_42)) => {
            return __zr_tmp_42;
        },
        Err(__zr_tmp_43) => {
            ::std::panic::resume_unwind(__zr_tmp_43)
        },
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_call_origin_50 = crate::zr_rt::arrow_origin();
    let __zr_origin_51 = crate::zr_rt::Origin::enter(__zr_call_origin_50);
    let mut c: Counter = Counter { n: 100i8 };
    let (n, overflow) = (match {
        let __zr_origin_52 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_54 = crate::zr_rt::Origin::enter(Some(__zr_origin_52));
            '__zr_blk_55: {
                break '__zr_blk_55 c.__zr_checked_4(__zr_origin_52);
            }
        })) {
            Ok(__zr_tmp_56) => {
                ::std::result::Result::Ok(__zr_tmp_56)
            },
            Err(__zr_tmp_57) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_57.as_ref(), __zr_origin_52) { ::std::panic::resume_unwind(__zr_tmp_57); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_57))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_58) => (Some(__zr_value_58), None), ::std::result::Result::Err(__zr_error_59) => (None, Some(__zr_error_59)) });
    println!("{}", (overflow).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let b: Caja<i32> = Caja::<i32> { v: 4 };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_61: {
                let (v, err) = (match {
                    let __zr_origin_62 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_64 = crate::zr_rt::Origin::enter(Some(__zr_origin_62));
                        '__zr_blk_65: {
                            break '__zr_blk_65 (b.get(false)).to_owned();
                        }
                    })) {
                        Ok(__zr_tmp_66) => {
                            ::std::result::Result::Ok(__zr_tmp_66)
                        },
                        Err(__zr_tmp_67) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_67.as_ref(), __zr_origin_62) { ::std::panic::resume_unwind(__zr_tmp_67); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_67))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_68) => (Some(__zr_value_68), None), ::std::result::Result::Err(__zr_error_69) => (None, Some(__zr_error_69)) });
            }
        })) {
            Ok(__zr_tmp_70) => {
                __zr_tmp_70
            },
            Err(__zr_tmp_71) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_71);
                '__zr_blk_61: {
                    println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
    let (good, ge) = (match {
        let __zr_origin_72 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_74 = crate::zr_rt::Origin::enter(Some(__zr_origin_72));
            '__zr_blk_75: {
                break '__zr_blk_75 (__zr_checked_0::<i32>(&(7), true, __zr_origin_72)).to_owned();
            }
        })) {
            Ok(__zr_tmp_76) => {
                ::std::result::Result::Ok(__zr_tmp_76)
            },
            Err(__zr_tmp_77) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_77.as_ref(), __zr_origin_72) { ::std::panic::resume_unwind(__zr_tmp_77); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_77))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_78) => (Some(__zr_value_78), None), ::std::result::Result::Err(__zr_error_79) => (None, Some(__zr_error_79)) });
    if !(ge).is_some() {
        println!("{}", (good).unwrap() + 1);
    }
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_81: {
                let (bad, be) = (match {
                    let __zr_origin_82 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_84 = crate::zr_rt::Origin::enter(Some(__zr_origin_82));
                        '__zr_blk_85: {
                            break '__zr_blk_85 (__zr_checked_6("x", false, __zr_origin_82)).to_owned();
                        }
                    })) {
                        Ok(__zr_tmp_86) => {
                            ::std::result::Result::Ok(__zr_tmp_86)
                        },
                        Err(__zr_tmp_87) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_87.as_ref(), __zr_origin_82) { ::std::panic::resume_unwind(__zr_tmp_87); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_87))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_88) => (Some(__zr_value_88), None), ::std::result::Result::Err(__zr_error_89) => (None, Some(__zr_error_89)) });
            }
        })) {
            Ok(__zr_tmp_90) => {
                __zr_tmp_90
            },
            Err(__zr_tmp_91) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_91);
                '__zr_blk_81: {
                    println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_93: {
                let (cleaned, ce) = (match {
                    let __zr_origin_94 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_96 = crate::zr_rt::Origin::enter(Some(__zr_origin_94));
                        '__zr_blk_97: {
                            break '__zr_blk_97 __zr_checked_2(__zr_origin_94);
                        }
                    })) {
                        Ok(__zr_tmp_98) => {
                            ::std::result::Result::Ok(__zr_tmp_98)
                        },
                        Err(__zr_tmp_99) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_99.as_ref(), __zr_origin_94) { ::std::panic::resume_unwind(__zr_tmp_99); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_99))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_100) => (Some(__zr_value_100), None), ::std::result::Result::Err(__zr_error_101) => (None, Some(__zr_error_101)) });
            }
        })) {
            Ok(__zr_tmp_102) => {
                __zr_tmp_102
            },
            Err(__zr_tmp_103) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_103);
                '__zr_blk_93: {
                    println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
}

pub(crate) fn __zr_concrete_21<'zr>(x: &'zr str, ok: bool) -> &'zr str {
    let __zr_call_origin_104 = crate::zr_rt::arrow_origin();
    let __zr_origin_105 = crate::zr_rt::Origin::enter(__zr_call_origin_104);
    if !ok {
        crate::zr_rt::fail(&("pick").to_string());
    }
    return x;
}

pub(crate) fn __zr_checked_6<'zr>(x: &'zr str, ok: bool, __zr_origin_param_7: u64) -> &'zr str {
    let __zr_call_origin_106 = Some(__zr_origin_param_7);
    let __zr_origin_107 = crate::zr_rt::Origin::enter(__zr_call_origin_106);
    if !ok {
        crate::zr_rt::fail(&("pick").to_string());
    }
    return x;
}
