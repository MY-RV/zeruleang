#![forbid(unsafe_code)]
// Generado por zer desde v0_s11_tags.zr. No editar.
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
struct Counter {
    n: i32,
}

impl Counter {
    fn inc(&mut self) {
        self.n += 1;
    }
}

fn locked() -> i32 {
    let mut __zr_live_0: crate::zr_rt::Live<::zrrt::refs::Ref<Counter>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_pending_3: ::std::option::Option<()> = ::std::option::Option::None;
    enum __zr_flow_4<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    let __zr_once_11 = crate::zr_rt::Once;
    let mut __zr_result_12 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_4<(), i32> {
        ::std::mem::drop(__zr_once_11);
        __zr_flow_4::Value({
            __zr_live_0.0 = ::std::option::Option::Some(::zrrt::refs::Ref::__zr_new(Counter { n: 0 }));
            __zr_pending_3 = ::std::option::Option::Some(());
            '__zr_acquire_5: {
                let __zr_port_7 = &((*__zr_live_0));
                let __zr_port_7 = __zr_port_7.__zr_write();
                let __zr_permit_8 = match __zr_port_7.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_5 };
                let __zr_locked_6 = &mut *__zr_permit_8.__zr_get_mut();
                let __zr_permit_8_body = __zr_permit_8.__zr_body();
                {
                    (*__zr_locked_6).inc();
                    return __zr_flow_4::Exit0(9);
                }
            };
            return __zr_flow_4::Exit0(0);
        })
    }));
    let __zr_failed_13 = __zr_result_12.is_err();
    let mut __zr_cleanup_result_14: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some(()) = __zr_pending_3.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_14, __zr_failed_13, || {
            println!("function cleanup");
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_15) = __zr_cleanup_result_14 { crate::zr_rt::cleanup_failed(&mut __zr_result_12, __zr_cleanup_failure_15); }
    match __zr_result_12 {
        Ok(__zr_flow_4::Value(__zr_tmp_9)) => {
            unreachable!()
        },
        Ok(__zr_flow_4::Exit0(__zr_tmp_9)) => {
            return __zr_tmp_9;
        },
        Err(__zr_tmp_10) => {
            ::std::panic::resume_unwind(__zr_tmp_10)
        },
    }
}

fn plain(c: &::zrrt::refs::Ref<Counter>) -> i32 {
    '__zr_acquire_16: {
        let __zr_port_18 = &(c);
        let __zr_port_18 = __zr_port_18.__zr_write();
        let __zr_permit_19 = match __zr_port_18.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_16 };
        let __zr_locked_17 = &mut *__zr_permit_19.__zr_get_mut();
        let __zr_permit_19_body = __zr_permit_19.__zr_body();
        {
            (*__zr_locked_17).inc();
            return 10;
        }
    };
    return 0;
}

fn tagged(c: &::zrrt::refs::Ref<Counter>) -> i32 {
    '__zr_acquire_20: {
        let __zr_port_22 = &(c);
        let __zr_port_22 = __zr_port_22.__zr_write();
        let __zr_permit_23 = match __zr_port_22.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_20 };
        let __zr_locked_21 = &mut *__zr_permit_23.__zr_get_mut();
        let __zr_permit_23_body = __zr_permit_23.__zr_body();
        {
            (*__zr_locked_21).inc();
            return 11;
        }
    };
    return 0;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let a: i32 = {
        '__zr_blk_24: {
            if false {
                break '__zr_blk_24 1;
            } else {
                break '__zr_blk_24 ({
                    '__zr_blk_25: {
                        if true {
                            break '__zr_blk_25 2;
                        } else {
                            break '__zr_blk_25 ({
                                '__zr_blk_26: {
                                    break '__zr_blk_26 3;
                                }
                            });
                        }
                    }
                });
            }
        }
    };
    println!("{}", a);
    let last: i32 = {
        '__zr_blk_27: {
            if false {
                break '__zr_blk_27 1;
            } else if false {
                break '__zr_blk_27 2;
            } else {
                break '__zr_blk_27 ({
                    '__zr_blk_28: {
                        break '__zr_blk_28 3;
                    }
                });
            }
        }
    };
    println!("{}", last);
    let partial: Option<i32> = {
        '__zr_blk_29: {
            if false {
                break '__zr_blk_29 Some(1);
            } else {
                break '__zr_blk_29 ({
                    '__zr_blk_30: {
                        if false {
                            break '__zr_blk_30 Some(2);
                        }
                        break '__zr_blk_30 None;
                    }
                });
            }
        }
    };
    println!("{}", (partial).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let ignored: i32 = {
        '__zr_blk_31: {
            {
                '__zr_blk_32: {
                    if true {
                        break '__zr_blk_32 Some(1);
                    }
                    break '__zr_blk_32 None;
                }
            };
            break '__zr_blk_31 2;
        }
    };
    println!("{}", ignored);
    let loopValue: Option<i32> = {
        '__zr_blk_33: {
            'found: for i in 0..3 {
                if i == 1 {
                    break '__zr_blk_33 Some(i);
                }
            }
            break '__zr_blk_33 None;
        }
    };
    println!("{}", (loopValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let switchValue: i32 = ('__zr_blk_34: {
    match true {
        true => {
            break '__zr_blk_34 6;
        },
        false => {
            break '__zr_blk_34 7;
        },
    }
});
    println!("{}", switchValue);
    let counter: ::zrrt::refs::Ref<Counter> = ::zrrt::refs::Ref::__zr_new(Counter { n: 0 });
    println!("{}", plain(&counter));
    println!("{}", tagged(&counter));
    '__zr_acquire_35: {
        let __zr_port_37 = &(counter);
        let __zr_port_37 = __zr_port_37.__zr_read();
        let __zr_permit_38 = match __zr_port_37.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_35 };
        let __zr_locked_36 = &*__zr_permit_38.__zr_get();
        {
            println!("{}", (*__zr_locked_36).n);
        }
    };
    {
        '__zr_blk_39: {
            if true {
                break '__zr_blk_39 Some(4);
            }
            break '__zr_blk_39 None;
        }
    };
    println!("after if");
    {
        '__zr_blk_40: {
            '__zr_label_loop: for i in 0..2 {
                break '__zr_blk_40 Some(5);
            }
            break '__zr_blk_40 None;
        }
    };
    println!("after for");
    '__zr_blk_41: {
        match true {
            true => {
                break '__zr_blk_41 6;
            },
            false => {
                break '__zr_blk_41 7;
            },
        }
    }
    ;
    {
        '__zr_blk_42: {
            break '__zr_blk_42 8;
        }
    };
    let cut: Option<i32> = {
        '__zr_blk_43: {
            if true {
                break '__zr_blk_43 None;
            } else {
                break '__zr_blk_43 Some(7);
            }
            break '__zr_blk_43 None;
        }
    };
    println!("{}", (cut).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let scope: Option<i32> = {
        '__zr_blk_44: {
            if true {
                break '__zr_blk_44 None;
            }
            break '__zr_blk_44 Some(8);
            break '__zr_blk_44 None;
        }
    };
    println!("{}", (scope).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", locked());
    '__zr_blk_45: for i in 0..2 {
        let mut __zr_pending_48: ::std::option::Option<()> = ::std::option::Option::None;
        let mut __zr_pending_49: ::std::option::Option<()> = ::std::option::Option::None;
        let __zr_once_53 = crate::zr_rt::Once;
        let mut __zr_result_54 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            ::std::mem::drop(__zr_once_53);
            __zr_pending_48 = ::std::option::Option::Some(());
            __zr_pending_49 = ::std::option::Option::Some(());
            println!("body {}", i);
        }));
        let __zr_failed_55 = __zr_result_54.is_err();
        let mut __zr_cleanup_result_56: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
        if let ::std::option::Option::Some(()) = __zr_pending_49.take() {
            crate::zr_rt::cleanup(&mut __zr_cleanup_result_56, __zr_failed_55, || {
                println!("defer {} second", i);
            });
        }
        if let ::std::option::Option::Some(()) = __zr_pending_48.take() {
            crate::zr_rt::cleanup(&mut __zr_cleanup_result_56, __zr_failed_55, || {
                println!("defer {} first", i);
            });
        }
        if let ::std::result::Result::Err(__zr_cleanup_failure_57) = __zr_cleanup_result_56 { crate::zr_rt::cleanup_failed(&mut __zr_result_54, __zr_cleanup_failure_57); }
        match __zr_result_54 {
            Ok(__zr_tmp_51) => {
                __zr_tmp_51
            },
            Err(__zr_tmp_52) => {
                ::std::panic::resume_unwind(__zr_tmp_52)
            },
        }
    }
}
