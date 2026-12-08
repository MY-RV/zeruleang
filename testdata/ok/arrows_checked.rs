#![forbid(unsafe_code)]
// Generado por zer desde arrows_checked.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

#[derive(Clone, Debug)]
struct ZrError { msg: String }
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
        PANIC_ORIGIN.with(|p| p.get()) == Some(origin)
    }
    pub(super) fn run(main: fn()) {
        ::std::panic::set_hook(::std::boxed::Box::new(|_| PANIC_ORIGIN.with(|p| p.set(CURRENT_ORIGIN.with(|c| c.get())))));
        if let Err(error) = ::std::panic::catch_unwind(main) {
            eprintln!("limitación: {}", message(error.as_ref()));
            ::std::process::exit(1);
        }
    }
    pub(super) fn message(payload: &(dyn ::std::any::Any + Send)) -> ::std::string::String {
        let message = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap_or("fallo de la máquina");
        if message.contains("overflow") { "overflow entero".to_string() }
        else if message.contains("divide by zero") || message.contains("divisor of zero") { "división entera por cero".to_string() }
        else if message.contains("index out of bounds") { "índice fuera de rango".to_string() }
        else if message.contains("Option::unwrap()") { "valor vacío: revisa si es nil".to_string() }
        else { message.to_string() }
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_origin_0 = crate::zr_rt::Origin::enter(None);
    let f: ::std::boxed::Box<dyn Fn() -> i32 + '_> = ::std::boxed::Box::new(|| { let __zr_origin_1 = crate::zr_rt::Origin::enter(None); 1 / 0 });
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_3: {
                let (a, e) = {
                    let __zr_origin_4 = crate::zr_rt::origin();
                    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        let __zr_origin_6 = crate::zr_rt::Origin::enter(Some(__zr_origin_4));
                        '__zr_blk_7: {
                            break '__zr_blk_7 (f)();
                        }
                    })) {
                        Ok(__zr_tmp_8) => {
                            (Some(__zr_tmp_8), None)
                        },
                        Err(__zr_tmp_9) => {
                            if !crate::zr_rt::is_origin(__zr_tmp_9.as_ref(), __zr_origin_4) { ::std::panic::resume_unwind(__zr_tmp_9); }
                            (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_9.as_ref()) }))
                        },
                    }
                };
                println!("no");
            }
        })) {
            Ok(__zr_tmp_10) => {
                __zr_tmp_10
            },
            Err(__zr_tmp_11) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_11.as_ref()) };
                '__zr_blk_3: {
                    println!("afuera: {}", e);
                }
            },
        }
    };
    let g: ::std::boxed::Box<dyn Fn() -> () + '_> = ::std::boxed::Box::new(|| { let __zr_origin_18 = crate::zr_rt::Origin::enter(None); {
        let (a, e) = {
            let __zr_origin_12 = crate::zr_rt::origin();
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                let __zr_origin_14 = crate::zr_rt::Origin::enter(Some(__zr_origin_12));
                '__zr_blk_15: {
                    break '__zr_blk_15 1 / 0;
                }
            })) {
                Ok(__zr_tmp_16) => {
                    (Some(__zr_tmp_16), None)
                },
                Err(__zr_tmp_17) => {
                    if !crate::zr_rt::is_origin(__zr_tmp_17.as_ref(), __zr_origin_12) { ::std::panic::resume_unwind(__zr_tmp_17); }
                    (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_17.as_ref()) }))
                },
            }
        };
        println!("{}", (e).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    } });
    (g)();
}
