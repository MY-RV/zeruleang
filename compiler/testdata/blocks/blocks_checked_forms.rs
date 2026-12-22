#![forbid(unsafe_code)]
// Generado por zer desde blocks_checked_forms.zr. No editar.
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
    pub(super) struct Failure { pub message: ::std::string::String }
    pub(super) fn fail(message: &str) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string() })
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
        if let Some(e) = payload.downcast_ref::<Failure>() { return e.message.clone(); }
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
        let __zr_tmp_12 = 100i8;
        let __zr_tmp_13 = &mut self.n;
        *__zr_tmp_13 = i8::checked_add(*__zr_tmp_13, __zr_tmp_12).expect("attempt to calculate with overflow");
        return self.n;
    }
}

impl<T: ::std::clone::Clone + 'static> Caja<T> {
    fn get<'zr>(&'zr self, ok: bool) -> &'zr T {
        let __zr_call_origin_14 = crate::zr_rt::arrow_origin();
        let __zr_origin_15 = crate::zr_rt::Origin::enter(__zr_call_origin_14);
        if !ok {
            crate::zr_rt::fail(&("get").to_string());
        }
        return &(self.v);
    }
}

fn pick<'zr, T: ::std::clone::Clone + 'static>(x: &'zr T, ok: bool) -> &'zr T {
    let __zr_call_origin_16 = crate::zr_rt::arrow_origin();
    let __zr_origin_17 = crate::zr_rt::Origin::enter(__zr_call_origin_16);
    if !ok {
        crate::zr_rt::fail(&("pick").to_string());
    }
    return x;
}

fn __zr_checked_0<'zr, T: ::std::clone::Clone + 'static>(x: &'zr T, ok: bool, __zr_origin_param_1: u64) -> &'zr T {
    let __zr_call_origin_18 = Some(__zr_origin_param_1);
    let __zr_origin_19 = crate::zr_rt::Origin::enter(__zr_call_origin_18);
    if !ok {
        crate::zr_rt::fail(&("pick").to_string());
    }
    return x;
}

fn cleanup() -> i32 {
    let __zr_call_origin_20 = crate::zr_rt::arrow_origin();
    let __zr_origin_21 = crate::zr_rt::Origin::enter(__zr_call_origin_20);
    let mut __zr_pending_26: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
    enum __zr_flow_27<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    let __zr_once_30 = crate::zr_rt::Once;
    let mut __zr_result_31 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_27<(), i32> {
        ::std::mem::drop(__zr_once_30);
        __zr_flow_27::Value({
            let __zr_defer_origin_22 = __zr_call_origin_20;
            __zr_pending_26 = ::std::option::Option::Some((__zr_defer_origin_22,));
            return __zr_flow_27::Exit0(2);
        })
    }));
    let __zr_failed_32 = __zr_result_31.is_err();
    let mut __zr_cleanup_result_33: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some((mut __zr_deferred_23,)) = __zr_pending_26.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_33, __zr_failed_32, || {
            let mut __zr_deferred_23 = __zr_deferred_23;
            let __zr_origin_34 = crate::zr_rt::Origin::enter(__zr_deferred_23);
            crate::zr_rt::fail(&("cleanup").to_string());
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_35) = __zr_cleanup_result_33 { crate::zr_rt::cleanup_failed(&mut __zr_result_31, __zr_cleanup_failure_35); }
    match __zr_result_31 {
        Ok(__zr_flow_27::Value(__zr_tmp_28)) => {
            unreachable!()
        },
        Ok(__zr_flow_27::Exit0(__zr_tmp_28)) => {
            return __zr_tmp_28;
        },
        Err(__zr_tmp_29) => {
            ::std::panic::resume_unwind(__zr_tmp_29)
        },
    }
}

fn __zr_checked_2(__zr_origin_param_3: u64) -> i32 {
    let __zr_call_origin_36 = Some(__zr_origin_param_3);
    let __zr_origin_37 = crate::zr_rt::Origin::enter(__zr_call_origin_36);
    let mut __zr_pending_42: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
    enum __zr_flow_43<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    let __zr_once_46 = crate::zr_rt::Once;
    let mut __zr_result_47 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_43<(), i32> {
        ::std::mem::drop(__zr_once_46);
        __zr_flow_43::Value({
            let __zr_defer_origin_38 = Some(__zr_origin_param_3);
            __zr_pending_42 = ::std::option::Option::Some((__zr_defer_origin_38,));
            return __zr_flow_43::Exit0(2);
        })
    }));
    let __zr_failed_48 = __zr_result_47.is_err();
    let mut __zr_cleanup_result_49: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some((mut __zr_deferred_39,)) = __zr_pending_42.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_49, __zr_failed_48, || {
            let mut __zr_deferred_39 = __zr_deferred_39;
            let __zr_origin_50 = crate::zr_rt::Origin::enter(__zr_deferred_39);
            let __zr_origin_51 = __zr_deferred_39.unwrap();
            crate::zr_rt::fail(&("cleanup").to_string());
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_52) = __zr_cleanup_result_49 { crate::zr_rt::cleanup_failed(&mut __zr_result_47, __zr_cleanup_failure_52); }
    match __zr_result_47 {
        Ok(__zr_flow_43::Value(__zr_tmp_44)) => {
            unreachable!()
        },
        Ok(__zr_flow_43::Exit0(__zr_tmp_44)) => {
            return __zr_tmp_44;
        },
        Err(__zr_tmp_45) => {
            ::std::panic::resume_unwind(__zr_tmp_45)
        },
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_call_origin_53 = crate::zr_rt::arrow_origin();
    let __zr_origin_54 = crate::zr_rt::Origin::enter(__zr_call_origin_53);
    let mut c: Counter = Counter { n: 100i8 };
    let (n, overflow) = (match {
        let __zr_origin_55 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_57 = crate::zr_rt::Origin::enter(Some(__zr_origin_55));
            '__zr_blk_58: {
                break '__zr_blk_58 c.__zr_checked_4(__zr_origin_55);
            }
        })) {
            Ok(__zr_tmp_59) => {
                ::std::result::Result::Ok(__zr_tmp_59)
            },
            Err(__zr_tmp_60) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_60.as_ref(), __zr_origin_55) { ::std::panic::resume_unwind(__zr_tmp_60); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_60))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_61) => (Some(__zr_value_61), None), ::std::result::Result::Err(__zr_error_62) => (None, Some(__zr_error_62)) });
    println!("{}", (overflow).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let b: Caja<i32> = Caja::<i32> { v: 4 };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_64: {
                let (v, err) = (match {
                    let __zr_origin_65 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_67 = crate::zr_rt::Origin::enter(Some(__zr_origin_65));
                        '__zr_blk_68: {
                            break '__zr_blk_68 (b.get(false)).to_owned();
                        }
                    })) {
                        Ok(__zr_tmp_69) => {
                            ::std::result::Result::Ok(__zr_tmp_69)
                        },
                        Err(__zr_tmp_70) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_70.as_ref(), __zr_origin_65) { ::std::panic::resume_unwind(__zr_tmp_70); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_70))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_71) => (Some(__zr_value_71), None), ::std::result::Result::Err(__zr_error_72) => (None, Some(__zr_error_72)) });
            }
        })) {
            Ok(__zr_tmp_73) => {
                __zr_tmp_73
            },
            Err(__zr_tmp_74) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_74);
                '__zr_blk_64: {
                    println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
    let (good, ge) = (match {
        let __zr_origin_75 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_77 = crate::zr_rt::Origin::enter(Some(__zr_origin_75));
            '__zr_blk_78: {
                break '__zr_blk_78 (__zr_checked_0::<i32>(&(7), true, __zr_origin_75)).to_owned();
            }
        })) {
            Ok(__zr_tmp_79) => {
                ::std::result::Result::Ok(__zr_tmp_79)
            },
            Err(__zr_tmp_80) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_80.as_ref(), __zr_origin_75) { ::std::panic::resume_unwind(__zr_tmp_80); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_80))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_81) => (Some(__zr_value_81), None), ::std::result::Result::Err(__zr_error_82) => (None, Some(__zr_error_82)) });
    if !(ge).is_some() {
        println!("{}", (good).unwrap() + 1);
    }
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_84: {
                let (bad, be) = (match {
                    let __zr_origin_85 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_87 = crate::zr_rt::Origin::enter(Some(__zr_origin_85));
                        '__zr_blk_88: {
                            break '__zr_blk_88 (__zr_checked_6("x", false, __zr_origin_85)).to_owned();
                        }
                    })) {
                        Ok(__zr_tmp_89) => {
                            ::std::result::Result::Ok(__zr_tmp_89)
                        },
                        Err(__zr_tmp_90) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_90.as_ref(), __zr_origin_85) { ::std::panic::resume_unwind(__zr_tmp_90); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_90))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_91) => (Some(__zr_value_91), None), ::std::result::Result::Err(__zr_error_92) => (None, Some(__zr_error_92)) });
            }
        })) {
            Ok(__zr_tmp_93) => {
                __zr_tmp_93
            },
            Err(__zr_tmp_94) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_94);
                '__zr_blk_84: {
                    println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_96: {
                let (cleaned, ce) = (match {
                    let __zr_origin_97 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_99 = crate::zr_rt::Origin::enter(Some(__zr_origin_97));
                        '__zr_blk_100: {
                            break '__zr_blk_100 __zr_checked_2(__zr_origin_97);
                        }
                    })) {
                        Ok(__zr_tmp_101) => {
                            ::std::result::Result::Ok(__zr_tmp_101)
                        },
                        Err(__zr_tmp_102) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_102.as_ref(), __zr_origin_97) { ::std::panic::resume_unwind(__zr_tmp_102); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_102))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_103) => (Some(__zr_value_103), None), ::std::result::Result::Err(__zr_error_104) => (None, Some(__zr_error_104)) });
            }
        })) {
            Ok(__zr_tmp_105) => {
                __zr_tmp_105
            },
            Err(__zr_tmp_106) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_106);
                '__zr_blk_96: {
                    println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
}

pub(crate) fn __zr_concrete_21<'zr>(x: &'zr str, ok: bool) -> &'zr str {
    let __zr_call_origin_107 = crate::zr_rt::arrow_origin();
    let __zr_origin_108 = crate::zr_rt::Origin::enter(__zr_call_origin_107);
    if !ok {
        crate::zr_rt::fail(&("pick").to_string());
    }
    return x;
}

pub(crate) fn __zr_checked_6<'zr>(x: &'zr str, ok: bool, __zr_origin_param_7: u64) -> &'zr str {
    let __zr_call_origin_109 = Some(__zr_origin_param_7);
    let __zr_origin_110 = crate::zr_rt::Origin::enter(__zr_call_origin_109);
    if !ok {
        crate::zr_rt::fail(&("pick").to_string());
    }
    return x;
}
