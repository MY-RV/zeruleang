#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

#[derive(Clone, Debug)]
pub(crate) struct ZrError { pub(crate) msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

mod zr_rt {
    pub(super) struct Failure { pub message: ::std::string::String, pub origin: Option<u64> }
    pub(super) fn fail(message: &str, origin: Option<u64>) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string(), origin })
    }
    pub(super) fn run(main: fn()) {
        ::std::panic::set_hook(::std::boxed::Box::new(|_| {}));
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
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(action)) {
            Err(error) if !original_failure => *result = Err(error),
            _ => {}
        }
    }
}
use crate::model::Box;

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let r#box: Box<String> = Box::<String> { value: String::from("extensión") };
    println!("{}", crate::ops_ext::ZrExtensionRecover::recover(&(r#box), false));
}

mod model {

    #[derive(Clone, Copy)]
    pub(crate) struct Box<T: ::std::clone::Clone + 'static> {
        pub(crate) value: T,
    }
}

mod ops_ext {
    use crate::model::Box;

    pub(crate) trait ZrExtensionRecover<T: ::std::clone::Clone + 'static> {
        fn recover(&self, ok: bool) -> T;
    }
    impl<T: ::std::clone::Clone + 'static> ZrExtensionRecover<T> for Box<T> {
        fn recover(&self, ok: bool) -> T {
            enum __zr_flow_0<Value, Exit0> {
                Value(Value),
                Exit0(Exit0),
            }
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_0<(), T> {
                __zr_flow_0::Value({
                    let mut __zr_pending_3: ::std::option::Option<()> = ::std::option::Option::None;
                    enum __zr_flow_4<Value, Exit0> {
                        Value(Value),
                        Exit0(Exit0),
                    }
                    let __zr_once_8 = crate::zr_rt::Once;
                    let mut __zr_result_9 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_4<(), T> {
                        ::std::mem::drop(__zr_once_8);
                        __zr_flow_4::Value({
                            __zr_pending_3 = ::std::option::Option::Some(());
                            return __zr_flow_4::Exit0({
                                '__zr_blk_5: {
                                    if ok {
                                        break '__zr_blk_5 (self.value).clone();
                                    } else {
                                        crate::zr_rt::fail(&("ext").to_string(), None);
                                    }
                                }
                            });
                        })
                    }));
                    let __zr_failed_10 = __zr_result_9.is_err();
                    let mut __zr_cleanup_result_11: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                    if let ::std::option::Option::Some(()) = __zr_pending_3.take() {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_11, __zr_failed_10, || {
                            println!("ext defer");
                        });
                    }
                    if let ::std::result::Result::Err(__zr_cleanup_failure_12) = __zr_cleanup_result_11 { __zr_result_9 = ::std::result::Result::Err(__zr_cleanup_failure_12); }
                    match __zr_result_9 {
                        Ok(__zr_flow_4::Value(__zr_tmp_6)) => {
                            unreachable!()
                        },
                        Ok(__zr_flow_4::Exit0(__zr_tmp_6)) => {
                            return __zr_flow_0::Exit0(__zr_tmp_6);
                        },
                        Err(__zr_tmp_7) => {
                            ::std::panic::resume_unwind(__zr_tmp_7)
                        },
                    }
                })
            })) {
                Ok(__zr_flow_0::Value(__zr_tmp_13)) => {
                    unreachable!()
                },
                Ok(__zr_flow_0::Exit0(__zr_tmp_13)) => {
                    return __zr_tmp_13;
                },
                Err(__zr_tmp_14) => {
                    let mut e = crate::ZrError { msg: crate::zr_rt::message(__zr_tmp_14.as_ref()) };
                    return (self.value).clone();
                },
            }
        }
    }
}
