#![forbid(unsafe_code)]
// Generado por zer desde portilla_loans.zr. No editar.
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

#[derive(Clone, Copy)]
struct Parte {
    n: i32,
}

#[derive(Clone)]
struct Datos {
    a: Parte,
    b: Parte,
    xs: Vec<i32>,
}

fn mover(a: &mut Parte, b: &mut Parte) {
    a.n -= 1;
    b.n += 1;
}

fn tomar(p: Parte) {
    println!("{}", p.n);
}

fn primero<'zr>(xs: &'zr [i32]) -> &'zr [i32] {
    return &(xs)[..(1) as usize];
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let r: ::zrrt::refs::Ref<Datos> = ::zrrt::refs::Ref::__zr_new(Datos { a: Parte { n: 8 }, b: Parte { n: 1 }, xs: vec![4] });
    '__zr_acquire_0: {
        let __zr_port_2 = &(r);
        let __zr_port_2 = __zr_port_2.__zr_write();
        let __zr_permit_3 = match __zr_port_2.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_0 };
        let __zr_locked_1 = &mut *__zr_permit_3.__zr_get_mut();
        let __zr_permit_3_body = __zr_permit_3.__zr_body();
        {
            let mut __zr_pending_6: ::std::option::Option<()> = ::std::option::Option::None;
            let __zr_once_12 = crate::zr_rt::Once;
            let mut __zr_result_13 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_12);
                mover(&mut (*__zr_locked_1).a, &mut (*__zr_locked_1).b);
                tomar((*__zr_locked_1).b.clone());
                let vista = primero(&((*__zr_locked_1).xs));
                println!("{}", (vista)[(0) as usize]);
                { let __zr_tmp_8 = 5; let __zr_tmp_9 = &mut ((*__zr_locked_1).xs); __zr_tmp_9.push(__zr_tmp_8);  };
                __zr_pending_6 = ::std::option::Option::Some(());
            }));
            let __zr_failed_14 = __zr_result_13.is_err();
            let mut __zr_cleanup_result_15: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some(()) = __zr_pending_6.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_15, __zr_failed_14, || {
                    (*__zr_locked_1).a.n += 1;
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_16) = __zr_cleanup_result_15 { crate::zr_rt::cleanup_failed(&mut __zr_result_13, __zr_cleanup_failure_16); }
            match __zr_result_13 {
                Ok(__zr_tmp_10) => {
                    __zr_tmp_10
                },
                Err(__zr_tmp_11) => {
                    ::std::panic::resume_unwind(__zr_tmp_11)
                },
            }
        }
    };
    '__zr_acquire_17: {
        let __zr_port_19 = &(r);
        let __zr_port_19 = __zr_port_19.__zr_read();
        let __zr_permit_20 = match __zr_port_19.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_17 };
        let __zr_locked_18 = &*__zr_permit_20.__zr_get();
        {
            println!("{} {} {}", (*__zr_locked_18).a.n, (*__zr_locked_18).b.n, (((*__zr_locked_18).xs).len()));
        }
    };
}
