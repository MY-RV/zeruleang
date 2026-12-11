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
    pub(super) fn run(main: fn()) {
        ::std::panic::set_hook(::std::boxed::Box::new(|_| {}));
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
    let mut __zr_live_0: crate::zr_rt::Live<i32> = crate::zr_rt::Live(::std::option::Option::None);
    if flag {
        __zr_live_0.0 = ::std::option::Option::Some(1);
    } else {
        __zr_live_0.0 = ::std::option::Option::Some(2);
    }
    return (*__zr_live_0);
}

fn bare() -> i32 {
    {
        '__zr_blk_1: {
            return 3;
        }
    };
}

fn protected(n: i32) -> i32 {
    {
        '__zr_blk_2: {
            return n + 1;
        }
    };
}

fn recoverValue() -> i32 {
    let mut __zr_live_3: crate::zr_rt::Live<i32> = crate::zr_rt::Live(::std::option::Option::None);
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_5: {
                __zr_live_3.0 = ::std::option::Option::Some(5);
            }
        })) {
            Ok(__zr_tmp_6) => {
                __zr_tmp_6
            },
            Err(__zr_tmp_7) => {
                let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_7.as_ref()) };
                '__zr_blk_5: {
                    __zr_live_3.0 = ::std::option::Option::Some(6);
                }
            },
        }
    };
    return (*__zr_live_3);
}

fn choice(value: __zr_union_1) -> bool {
    return if (match &(value) { __zr_union_1::Case0(__zr_tmp_8) => *(__zr_tmp_8), __zr_union_1::Case1(__zr_tmp_9) => true }) { true } else { false };
}

fn truth(n: i32, s: &str, b: Option<bool>) {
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
    println!("evaluated");
    return String::from("");
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut __zr_live_10: crate::zr_rt::Live<i32> = crate::zr_rt::Live(::std::option::Option::None);
    __zr_live_10.0 = ::std::option::Option::Some(1);
    println!("{}", (*__zr_live_10));
    println!("{}", sum(false));
    println!("{}", bare());
    println!("{}", protected(3));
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
    '__zr_blk_11: while { let _ = 0; true } {
        println!("loop");
        break '__zr_blk_11;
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
        '__zr_blk_12: {
            '__zr_blk_13: for i in (&(vec![0])).iter() {
                if (*i) == 0 {
                    break '__zr_blk_13;
                }
                break '__zr_blk_12 Some((*i));
            }
            break '__zr_blk_12 None;
        }
    };
    println!("{}", (picked).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let one: i32 = {
        '__zr_blk_14: {
            break '__zr_blk_14 bare();
        }
    };
    println!("{}", one);
    let mapped: Vec<u8> = { let __zr_tmp_17 = "é"; let mut __zr_tmp_15 = __zr_tmp_17.as_bytes().iter().copied(); let __zr_tmp_18 = &(::std::boxed::Box::new(|b: u8| b)); let mut __zr_tmp_19 = ::std::vec::Vec::new(); while let Some(__zr_tmp_16) = __zr_tmp_15.next() { __zr_tmp_19.push((__zr_tmp_18)(__zr_tmp_16)); } __zr_tmp_19 };
    let filtered: Vec<u8> = { let __zr_tmp_23 = "x "; let mut __zr_tmp_21 = __zr_tmp_23.as_bytes().iter().copied(); let __zr_tmp_24 = &(::std::boxed::Box::new(|b: u8| b == 120u8)); let mut __zr_tmp_25 = ::std::vec::Vec::new(); while let Some(__zr_tmp_22) = __zr_tmp_21.next() { if (__zr_tmp_24)(__zr_tmp_22) { __zr_tmp_25.push(__zr_tmp_22); } } __zr_tmp_25 };
    println!("{} {} {} {} {}", ((mapped).len()), (mapped)[(0) as usize], (mapped)[(1) as usize], ((filtered).len()), (filtered)[(0) as usize]);
}
