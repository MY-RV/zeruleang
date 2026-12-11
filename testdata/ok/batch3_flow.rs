#![forbid(unsafe_code)]
// Generado por zer desde batch3_flow.zr. No editar.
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
    // Locals outlive the protected body so cleanup observes their final values.
    pub(super) struct Live<T>(pub Option<T>);
    impl<T> ::std::ops::Deref for Live<T> {
        type Target = T;
        fn deref(&self) -> &T { self.0.as_ref().unwrap() }
    }
    impl<T> ::std::ops::DerefMut for Live<T> {
        fn deref_mut(&mut self) -> &mut T { self.0.as_mut().unwrap() }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum __zr_union_1 {
    Case0(bool),
    Case1(i32),
}

fn sum(flag: bool) -> i32 {
    let __zr_call_origin_0 = crate::zr_rt::arrow_origin();
    let __zr_origin_1 = crate::zr_rt::Origin::enter(__zr_call_origin_0);
    let mut __zr_live_2: crate::zr_rt::Live<i32> = crate::zr_rt::Live(::std::option::Option::None);
    if flag {
        __zr_live_2.0 = ::std::option::Option::Some(1);
    } else {
        __zr_live_2.0 = ::std::option::Option::Some(2);
    }
    return (*__zr_live_2);
}

fn bare() -> i32 {
    let __zr_call_origin_3 = crate::zr_rt::arrow_origin();
    let __zr_origin_4 = crate::zr_rt::Origin::enter(__zr_call_origin_3);
    {
        '__zr_blk_5: {
            return 3;
        }
    };
}

fn protected(n: i32) -> i32 {
    let __zr_call_origin_6 = crate::zr_rt::arrow_origin();
    let __zr_origin_7 = crate::zr_rt::Origin::enter(__zr_call_origin_6);
    let _ = {
        let __zr_origin_8 = crate::zr_rt::origin();
        enum __zr_flow_9<Value, Exit0> {
            Value(Value),
            Exit0(Exit0),
        }
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_9<(), i32> {
            __zr_flow_9::Value({
                let __zr_origin_10 = crate::zr_rt::Origin::enter(Some(__zr_origin_8));
                '__zr_blk_11: {
                    return __zr_flow_9::Exit0(n + 1);
                }
            })
        })) {
            Ok(__zr_flow_9::Value(__zr_tmp_12)) => {
                ::std::result::Result::Ok(__zr_tmp_12)
            },
            Ok(__zr_flow_9::Exit0(__zr_tmp_12)) => {
                return __zr_tmp_12;
            },
            Err(__zr_tmp_13) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_13.as_ref(), __zr_origin_8) { ::std::panic::resume_unwind(__zr_tmp_13); }
                ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_13.as_ref()) })
            },
        }
    };
    return 0;
}

fn recoverValue() -> i32 {
    let __zr_call_origin_14 = crate::zr_rt::arrow_origin();
    let __zr_origin_15 = crate::zr_rt::Origin::enter(__zr_call_origin_14);
    let mut __zr_live_16: crate::zr_rt::Live<i32> = crate::zr_rt::Live(::std::option::Option::None);
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_18: {
                __zr_live_16.0 = ::std::option::Option::Some(5);
            }
        })) {
            Ok(__zr_tmp_19) => {
                __zr_tmp_19
            },
            Err(__zr_tmp_20) => {
                let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_20.as_ref()) };
                '__zr_blk_18: {
                    __zr_live_16.0 = ::std::option::Option::Some(6);
                }
            },
        }
    };
    return (*__zr_live_16);
}

fn choice(value: __zr_union_1) -> bool {
    let __zr_call_origin_21 = crate::zr_rt::arrow_origin();
    let __zr_origin_22 = crate::zr_rt::Origin::enter(__zr_call_origin_21);
    return if (match &(value) { __zr_union_1::Case0(__zr_tmp_23) => *(__zr_tmp_23), __zr_union_1::Case1(__zr_tmp_24) => true }) { true } else { false };
}

fn truth(n: i32, s: &str, b: Option<bool>) {
    let __zr_call_origin_25 = crate::zr_rt::arrow_origin();
    let __zr_origin_26 = crate::zr_rt::Origin::enter(__zr_call_origin_25);
    if { let _ = n; true } {
        println!("number");
    }
    if { let _ = s; true } {
        println!("text");
    }
    if (b) == Some(true) {
        println!("optional true");
    }
}

fn read() -> String {
    let __zr_call_origin_27 = crate::zr_rt::arrow_origin();
    let __zr_origin_28 = crate::zr_rt::Origin::enter(__zr_call_origin_27);
    println!("evaluated");
    return String::from("");
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_call_origin_29 = crate::zr_rt::arrow_origin();
    let __zr_origin_30 = crate::zr_rt::Origin::enter(__zr_call_origin_29);
    let mut __zr_live_31: crate::zr_rt::Live<i32> = crate::zr_rt::Live(::std::option::Option::None);
    __zr_live_31.0 = ::std::option::Option::Some(1);
    println!("{}", (*__zr_live_31));
    println!("{}", sum(false));
    println!("{}", bare());
    println!("{}", protected(3));
    println!("{}", protected(2147483647));
    println!("{}", recoverValue());
    if { let _ = 0; true } {
        println!("zero");
    }
    if { let _ = ""; true } {
        println!("empty");
    }
    if false {
        println!("unreachable");
    }
    if false {
        println!("unreachable");
    }
    '__zr_blk_32: while { let _ = 0; true } {
        println!("loop");
        break '__zr_blk_32;
    }
    println!("{}", if { let _ = 0; true } { String::from("yes") } else { String::from("no") });
    if { let _ = read(); true } {
        println!("call");
    }
    truth(0, "", Some(false));
    truth(1, "a", Some(true));
    println!("{} {}", choice(__zr_union_1::Case0(false)), choice(__zr_union_1::Case1(0)));
    let _x: i32 = 0;
    let _x: i32 = 1;
    println!("{}", _x);
    let _err: ZrError = ZrError { msg: ("unused").to_string() };
    let picked: Option<i32> = {
        '__zr_blk_33: {
            '__zr_blk_34: for i in (&(vec![0])).iter() {
                if (*i) == 0 {
                    break '__zr_blk_34;
                }
                break '__zr_blk_33 Some((*i));
            }
            break '__zr_blk_33 None;
        }
    };
    println!("{}", (picked).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let one: i32 = {
        '__zr_blk_35: {
            break '__zr_blk_35 bare();
        }
    };
    println!("{}", one);
    let mapped: Vec<u8> = { let __zr_tmp_38 = "é"; let mut __zr_tmp_36 = __zr_tmp_38.as_bytes().iter().copied(); let __zr_tmp_39 = &(::std::boxed::Box::new(|b: u8| { let __zr_arrow_origin_40 = crate::zr_rt::arrow_origin(); let __zr_origin_41 = crate::zr_rt::Origin::enter(__zr_arrow_origin_40); b })); let mut __zr_tmp_42 = ::std::vec::Vec::new(); while let Some(__zr_tmp_37) = __zr_tmp_36.next() { __zr_tmp_42.push((__zr_tmp_39)(__zr_tmp_37)); } __zr_tmp_42 };
    let filtered: Vec<u8> = { let __zr_tmp_46 = "x "; let mut __zr_tmp_44 = __zr_tmp_46.as_bytes().iter().copied(); let __zr_tmp_47 = &(::std::boxed::Box::new(|b: u8| { let __zr_arrow_origin_48 = crate::zr_rt::arrow_origin(); let __zr_origin_49 = crate::zr_rt::Origin::enter(__zr_arrow_origin_48); b == 120u8 })); let mut __zr_tmp_50 = ::std::vec::Vec::new(); while let Some(__zr_tmp_45) = __zr_tmp_44.next() { if (__zr_tmp_47)(__zr_tmp_45) { __zr_tmp_50.push(__zr_tmp_45); } } __zr_tmp_50 };
    println!("{} {} {} {} {}", ((mapped).len()), (mapped)[(0) as usize], (mapped)[(1) as usize], ((filtered).len()), (filtered)[(0) as usize]);
}
