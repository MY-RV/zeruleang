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
    ::std::thread_local! {
        static CURRENT_ORIGIN: ::std::cell::Cell<Option<u64>> = const { ::std::cell::Cell::new(None) };
        static PANIC_ORIGIN: ::std::cell::Cell<Option<u64>> = const { ::std::cell::Cell::new(None) };
    }
    static NEXT_ORIGIN: ::std::sync::atomic::AtomicU64 = ::std::sync::atomic::AtomicU64::new(1);
    pub(super) fn origin() -> u64 { NEXT_ORIGIN.fetch_add(1, ::std::sync::atomic::Ordering::Relaxed) }
    pub(super) struct Origin(Option<u64>);
    impl Origin {
        pub(super) fn enter(origin: Option<u64>) -> Self { Self(CURRENT_ORIGIN.with(|c| c.replace(origin))) }
    }
    impl Drop for Origin {
        fn drop(&mut self) { CURRENT_ORIGIN.with(|c| c.set(self.0)); }
    }
    pub(super) fn is_origin(payload: &(dyn ::std::any::Any + Send), origin: u64) -> bool {
        if let Some(e) = payload.downcast_ref::<Failure>() { return e.origin == Some(origin); }
        PANIC_ORIGIN.with(|p| p.get()) == Some(origin)
    }
    pub(super) struct Failure { pub message: ::std::string::String, pub origin: Option<u64> }
    pub(super) fn fail(message: &str, origin: Option<u64>) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string(), origin })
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
    pub(super) struct Defers<'a>(pub ::std::vec::Vec<::std::boxed::Box<dyn FnOnce() + 'a>>);
    impl Drop for Defers<'_> {
        fn drop(&mut self) {
            let unwinding = ::std::thread::panicking();
            let original_origin = PANIC_ORIGIN.with(|p| p.get());
            let mut failure = None;
            while let Some(action) = self.0.pop() {
                if let Err(error) = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(action)) {
                    failure = Some((error, PANIC_ORIGIN.with(|p| p.get())));
                }
            }
            if unwinding { PANIC_ORIGIN.with(|p| p.set(original_origin)); }
            else if let Some((error, origin)) = failure {
                PANIC_ORIGIN.with(|p| p.set(origin));
                ::std::panic::resume_unwind(error);
            }
        }
    }
}
use crate::later::failLater;

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_origin_0 = crate::zr_rt::Origin::enter(None);
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_2: {
                let (result, err) = {
                    let __zr_origin_3 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_5 = crate::zr_rt::Origin::enter(Some(__zr_origin_3));
                        '__zr_blk_6: {
                            break '__zr_blk_6 failLater();
                        }
                    })) {
                        Ok(__zr_tmp_7) => {
                            (Some(__zr_tmp_7), None)
                        },
                        Err(__zr_tmp_8) => {
                            if !crate::zr_rt::is_origin(__zr_tmp_8.as_ref(), __zr_origin_3) { ::std::panic::resume_unwind(__zr_tmp_8); }
                            (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_8.as_ref()) }))
                        },
                    }
                };
                println!("no");
            }
        })) {
            Ok(__zr_tmp_9) => {
                __zr_tmp_9
            },
            Err(__zr_tmp_10) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_10.as_ref()) };
                '__zr_blk_2: {
                    println!("afuera: {}", e);
                }
            },
        }
    };
}

mod later {

    pub(crate) fn failLater() -> i32 {
        let __zr_origin_11 = crate::zr_rt::Origin::enter(None);
        let mut __zr_tmp_12: Option<i32>;
        let mut __zr_tmp_13: Option<crate::ZrError>;
        let mut __zr_tmp_14 = crate::zr_rt::Defers(::std::vec::Vec::new());
        let (__zr_tmp_15, __zr_tmp_16) = {
            let __zr_origin_17 = crate::zr_rt::origin();
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                let __zr_origin_19 = crate::zr_rt::Origin::enter(Some(__zr_origin_17));
                '__zr_blk_20: {
                    __zr_tmp_14.0.push(::std::boxed::Box::new(move || unsafe {
                        let __zr_origin_21 = crate::zr_rt::Origin::enter(Some(__zr_origin_17));
                        crate::zr_rt::fail(&("diferido").to_string(), Some(__zr_origin_17));
                    }));
                    break '__zr_blk_20 1;
                }
            })) {
                Ok(__zr_tmp_22) => {
                    (Some(__zr_tmp_22), None)
                },
                Err(__zr_tmp_23) => {
                    if !crate::zr_rt::is_origin(__zr_tmp_23.as_ref(), __zr_origin_17) { ::std::panic::resume_unwind(__zr_tmp_23); }
                    (None, Some(crate::ZrError { msg: crate::zr_rt::message(__zr_tmp_23.as_ref()) }))
                },
            }
        };
        __zr_tmp_12 = __zr_tmp_15;
        __zr_tmp_13 = __zr_tmp_16;
        return 1;
    }
}
