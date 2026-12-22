#![forbid(unsafe_code)]
// Generado por zer desde c09_defer_por_vuelta.zr. No editar.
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

#[derive(Clone)]
struct Archivo {
    ruta: String,
}

impl Archivo {
    fn cerrar(&self) {
        println!("cerrar {}", self.ruta);
    }

    fn vacio(&self) -> bool {
        return ((&self.ruta).to_string() == ("vacio").to_string());
    }
}

fn abrir(ruta: &str) -> Archivo {
    return Archivo { ruta: ruta.to_string() };
}

fn leer(archivo: &Archivo) {
    println!("leer {}", archivo.ruta);
}

fn procesar(rutas: &[String]) {
    '__zr_blk_0: for ruta in (rutas).iter() {
        let mut __zr_live_1: crate::zr_rt::Live<Archivo> = crate::zr_rt::Live(::std::option::Option::None);
        let mut __zr_pending_4: ::std::option::Option<()> = ::std::option::Option::None;
        enum __zr_flow_5<Value, Exit0> {
            Value(Value),
            Exit0(Exit0),
        }
        let __zr_once_8 = crate::zr_rt::Once;
        let mut __zr_result_9 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_5<(), ()> {
            ::std::mem::drop(__zr_once_8);
            __zr_flow_5::Value({
                __zr_live_1.0 = ::std::option::Option::Some(abrir(ruta.as_str()));
                __zr_pending_4 = ::std::option::Option::Some(());
                if (*__zr_live_1).vacio() {
                    return __zr_flow_5::Exit0(());
                }
                leer(&(*__zr_live_1));
            })
        }));
        let __zr_failed_10 = __zr_result_9.is_err();
        let mut __zr_cleanup_result_11: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
        if let ::std::option::Option::Some(()) = __zr_pending_4.take() {
            crate::zr_rt::cleanup(&mut __zr_cleanup_result_11, __zr_failed_10, || {
                (*__zr_live_1).cerrar();
            });
        }
        if let ::std::result::Result::Err(__zr_cleanup_failure_12) = __zr_cleanup_result_11 { crate::zr_rt::cleanup_failed(&mut __zr_result_9, __zr_cleanup_failure_12); }
        match __zr_result_9 {
            Ok(__zr_flow_5::Value(__zr_tmp_6)) => {
                __zr_tmp_6
            },
            Ok(__zr_flow_5::Exit0(__zr_tmp_6)) => {
                continue '__zr_blk_0;
            },
            Err(__zr_tmp_7) => {
                ::std::panic::resume_unwind(__zr_tmp_7)
            },
        }
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    procesar(&(vec![String::from("vacio"), String::from("datos")]));
}
