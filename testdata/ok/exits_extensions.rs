// Generado por zer desde main.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, unused_unsafe, arithmetic_overflow, unconditional_panic)]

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
    pub(super) struct Defers<'a>(pub ::std::vec::Vec<::std::boxed::Box<dyn FnOnce() + 'a>>);
    impl Drop for Defers<'_> {
        fn drop(&mut self) {
            let unwinding = ::std::thread::panicking();
            let mut failure = None;
            while let Some(action) = self.0.pop() {
                if let Err(error) = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(action)) {
                    failure = Some(error);
                }
            }
            if !unwinding { if let Some(error) = failure { ::std::panic::resume_unwind(error); } }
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
                    let mut __zr_tmp_1 = crate::zr_rt::Defers(::std::vec::Vec::new());
                    __zr_tmp_1.0.push(::std::boxed::Box::new(move || unsafe {
                        println!("ext defer");
                    }));
                    return __zr_flow_0::Exit0({
                        '__zr_blk_2: {
                            if ok {
                                break '__zr_blk_2 (self.value).clone();
                            } else {
                                crate::zr_rt::fail(&("ext").to_string(), None);
                            }
                        }
                    });
                })
            })) {
                Ok(__zr_flow_0::Value(__zr_tmp_3)) => {
                    unreachable!()
                },
                Ok(__zr_flow_0::Exit0(__zr_tmp_3)) => {
                    return __zr_tmp_3;
                },
                Err(__zr_tmp_4) => {
                    let mut e = crate::ZrError { msg: crate::zr_rt::message(__zr_tmp_4.as_ref()) };
                    let mut __zr_tmp_5 = crate::zr_rt::Defers(::std::vec::Vec::new());
                    return (self.value).clone();
                },
            }
        }
    }
}
