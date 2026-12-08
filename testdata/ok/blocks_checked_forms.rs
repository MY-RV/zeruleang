// Generado por zer desde blocks_checked_forms.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, unused_unsafe, arithmetic_overflow, unconditional_panic)]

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

#[derive(Clone, Copy)]
struct Counter {
    n: i8,
}

#[derive(Clone, Copy)]
struct Box<T: ::std::clone::Clone + 'static> {
    v: T,
}

impl Counter {
    fn bump(&mut self) -> i8 {
        let __zr_origin_8 = crate::zr_rt::Origin::enter(None);
        self.n += 100i8;
        return self.n;
    }

    fn __zr_checked_4(&mut self, __zr_origin_param_5: u64) -> i8 {
        let __zr_origin_9 = crate::zr_rt::Origin::enter(Some(__zr_origin_param_5));
        self.n += 100i8;
        return self.n;
    }
}

impl<T: ::std::clone::Clone + 'static> Box<T> {
    fn get(&self, ok: bool) -> T {
        let __zr_origin_10 = crate::zr_rt::Origin::enter(None);
        if !ok {
            crate::zr_rt::fail(&("get").to_string(), None);
        }
        return (self.v).clone();
    }

    fn __zr_checked_6(&self, ok: bool, __zr_origin_param_7: u64) -> T {
        let __zr_origin_11 = crate::zr_rt::Origin::enter(Some(__zr_origin_param_7));
        if !ok {
            crate::zr_rt::fail(&("get").to_string(), Some(__zr_origin_param_7));
        }
        return (self.v).clone();
    }
}

fn pick<T: ::std::clone::Clone + 'static>(x: &T, ok: bool) -> T {
    let __zr_origin_12 = crate::zr_rt::Origin::enter(None);
    if !ok {
        crate::zr_rt::fail(&("pick").to_string(), None);
    }
    return (*x).clone();
}

fn __zr_checked_0<T: ::std::clone::Clone + 'static>(x: &T, ok: bool, __zr_origin_param_1: u64) -> T {
    let __zr_origin_13 = crate::zr_rt::Origin::enter(Some(__zr_origin_param_1));
    if !ok {
        crate::zr_rt::fail(&("pick").to_string(), Some(__zr_origin_param_1));
    }
    return (*x).clone();
}

fn cleanup() -> i32 {
    let __zr_origin_14 = crate::zr_rt::Origin::enter(None);
    let mut __zr_tmp_15 = crate::zr_rt::Defers(::std::vec::Vec::new());
    __zr_tmp_15.0.push(::std::boxed::Box::new(move || unsafe {
        let __zr_origin_16 = crate::zr_rt::Origin::enter(None);
        crate::zr_rt::fail(&("cleanup").to_string(), None);
    }));
    return 2;
}

fn __zr_checked_2(__zr_origin_param_3: u64) -> i32 {
    let __zr_origin_17 = crate::zr_rt::Origin::enter(Some(__zr_origin_param_3));
    let mut __zr_tmp_18 = crate::zr_rt::Defers(::std::vec::Vec::new());
    __zr_tmp_18.0.push(::std::boxed::Box::new(move || unsafe {
        let __zr_origin_19 = crate::zr_rt::Origin::enter(Some(__zr_origin_param_3));
        crate::zr_rt::fail(&("cleanup").to_string(), Some(__zr_origin_param_3));
    }));
    return 2;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_origin_20 = crate::zr_rt::Origin::enter(None);
    let mut c: Counter = Counter { n: 100i8 };
    let (n, e) = {
        let __zr_origin_21 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_23 = crate::zr_rt::Origin::enter(Some(__zr_origin_21));
            '__zr_blk_24: {
                break '__zr_blk_24 c.__zr_checked_4(__zr_origin_21);
            }
        })) {
            Ok(__zr_tmp_25) => {
                (Some(__zr_tmp_25), None)
            },
            Err(__zr_tmp_26) => {
                if !crate::zr_rt::is_origin(__zr_tmp_26.as_ref(), __zr_origin_21) { ::std::panic::resume_unwind(__zr_tmp_26); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_26.as_ref()) }))
            },
        }
    };
    println!("{}", (e).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let b: Box<i32> = Box::<i32> { v: 4 };
    let (v, err) = {
        let __zr_origin_27 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_29 = crate::zr_rt::Origin::enter(Some(__zr_origin_27));
            '__zr_blk_30: {
                break '__zr_blk_30 b.__zr_checked_6(false, __zr_origin_27);
            }
        })) {
            Ok(__zr_tmp_31) => {
                (Some(__zr_tmp_31), None)
            },
            Err(__zr_tmp_32) => {
                if !crate::zr_rt::is_origin(__zr_tmp_32.as_ref(), __zr_origin_27) { ::std::panic::resume_unwind(__zr_tmp_32); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_32.as_ref()) }))
            },
        }
    };
    println!("{}", (err).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (good, ge) = {
        let __zr_origin_33 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_35 = crate::zr_rt::Origin::enter(Some(__zr_origin_33));
            '__zr_blk_36: {
                break '__zr_blk_36 __zr_checked_0::<i32>(&(7), true, __zr_origin_33);
            }
        })) {
            Ok(__zr_tmp_37) => {
                (Some(__zr_tmp_37), None)
            },
            Err(__zr_tmp_38) => {
                if !crate::zr_rt::is_origin(__zr_tmp_38.as_ref(), __zr_origin_33) { ::std::panic::resume_unwind(__zr_tmp_38); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_38.as_ref()) }))
            },
        }
    };
    if !(ge).is_some() {
        println!("{}", (good).unwrap() + 1);
    }
    let (bad, be) = {
        let __zr_origin_39 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_41 = crate::zr_rt::Origin::enter(Some(__zr_origin_39));
            '__zr_blk_42: {
                break '__zr_blk_42 __zr_checked_0::<String>(&(("x").to_string()), false, __zr_origin_39);
            }
        })) {
            Ok(__zr_tmp_43) => {
                (Some(__zr_tmp_43), None)
            },
            Err(__zr_tmp_44) => {
                if !crate::zr_rt::is_origin(__zr_tmp_44.as_ref(), __zr_origin_39) { ::std::panic::resume_unwind(__zr_tmp_44); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_44.as_ref()) }))
            },
        }
    };
    println!("{}", (be).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (cleaned, ce) = {
        let __zr_origin_45 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_47 = crate::zr_rt::Origin::enter(Some(__zr_origin_45));
            '__zr_blk_48: {
                break '__zr_blk_48 __zr_checked_2(__zr_origin_45);
            }
        })) {
            Ok(__zr_tmp_49) => {
                (Some(__zr_tmp_49), None)
            },
            Err(__zr_tmp_50) => {
                if !crate::zr_rt::is_origin(__zr_tmp_50.as_ref(), __zr_origin_45) { ::std::panic::resume_unwind(__zr_tmp_50); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_50.as_ref()) }))
            },
        }
    };
    println!("{}", (ce).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}
