#![forbid(unsafe_code)]
// Generado por zer desde v0_s11_defer_early_return.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

mod zr_rt {
    pub(super) fn run(main: fn()) {
        ::std::panic::set_hook(::std::boxed::Box::new(|_| {}));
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
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(action)) {
            Err(error) => cleanup_failed(result, error),
            _ => {}
        }
    }
}

fn cerrar(listo: bool) {
    let mut __zr_pending_2: ::std::option::Option<()> = ::std::option::Option::None;
    let __zr_once_6 = crate::zr_rt::Once;
    let mut __zr_result_7 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
        ::std::mem::drop(__zr_once_6);
        __zr_pending_2 = ::std::option::Option::Some(());
        println!("cuerpo");
    }));
    let __zr_failed_8 = __zr_result_7.is_err();
    let mut __zr_cleanup_result_9: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some(()) = __zr_pending_2.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_9, __zr_failed_8, || {
            {
                '__zr_blk_10: {
                    if listo {
                        break '__zr_blk_10;
                    }
                    println!("limpia");
                }
            };
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_11) = __zr_cleanup_result_9 { crate::zr_rt::cleanup_failed(&mut __zr_result_7, __zr_cleanup_failure_11); }
    match __zr_result_7 {
        Ok(__zr_tmp_4) => {
            __zr_tmp_4
        },
        Err(__zr_tmp_5) => {
            ::std::panic::resume_unwind(__zr_tmp_5)
        },
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    cerrar(false);
    cerrar(true);
    '__zr_blk_12: for x in (&(vec![0, 1, 2])).iter() {
        let mut __zr_pending_15: ::std::option::Option<()> = ::std::option::Option::None;
        let __zr_once_19 = crate::zr_rt::Once;
        let mut __zr_result_20 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            ::std::mem::drop(__zr_once_19);
            __zr_pending_15 = ::std::option::Option::Some(());
            println!("vuelta {}", (*x));
        }));
        let __zr_failed_21 = __zr_result_20.is_err();
        let mut __zr_cleanup_result_22: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
        if let ::std::option::Option::Some(()) = __zr_pending_15.take() {
            crate::zr_rt::cleanup(&mut __zr_cleanup_result_22, __zr_failed_21, || {
                {
                    '__zr_blk_23: {
                        if (*x) == 1 {
                            break '__zr_blk_23;
                        }
                        println!("fin de vuelta {}", (*x));
                    }
                };
            });
        }
        if let ::std::result::Result::Err(__zr_cleanup_failure_24) = __zr_cleanup_result_22 { crate::zr_rt::cleanup_failed(&mut __zr_result_20, __zr_cleanup_failure_24); }
        match __zr_result_20 {
            Ok(__zr_tmp_17) => {
                __zr_tmp_17
            },
            Err(__zr_tmp_18) => {
                ::std::panic::resume_unwind(__zr_tmp_18)
            },
        }
    }
    println!("fin");
}
