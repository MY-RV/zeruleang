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
    let mut __zr_live_1: crate::zr_rt::Live<::zrrt::refs::Ref<Counter>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_pending_4: ::std::option::Option<(String,)> = ::std::option::Option::None;
    enum __zr_flow_5<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    let __zr_once_12 = crate::zr_rt::Once;
    let mut __zr_result_13 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_5<(), i32> {
        ::std::mem::drop(__zr_once_12);
        __zr_flow_5::Value({
            __zr_live_1.0 = ::std::option::Option::Some(::zrrt::refs::Ref::__zr_new(Counter { n: 0 }));
            let mut __zr_task_arg_2 = String::from("function cleanup");
            __zr_pending_4 = ::std::option::Option::Some((__zr_task_arg_2,));
            '__zr_acquire_6: {
                let __zr_port_8 = &((*__zr_live_1));
                let __zr_port_8 = __zr_port_8.__zr_write();
                let __zr_permit_9 = match __zr_port_8.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_6 };
                let __zr_locked_7 = &mut *__zr_permit_9.__zr_get_mut();
                let __zr_permit_9_body = __zr_permit_9.__zr_body();
                {
                    (*__zr_locked_7).inc();
                    return __zr_flow_5::Exit0(9);
                }
            };
            return __zr_flow_5::Exit0(0);
        })
    }));
    let __zr_failed_14 = __zr_result_13.is_err();
    let mut __zr_cleanup_result_15: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some((mut __zr_deferred_0,)) = __zr_pending_4.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_15, __zr_failed_14, || {
            let mut __zr_deferred_0 = __zr_deferred_0;
            println!("{}", __zr_deferred_0);
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_16) = __zr_cleanup_result_15 { __zr_result_13 = ::std::result::Result::Err(__zr_cleanup_failure_16); }
    match __zr_result_13 {
        Ok(__zr_flow_5::Value(__zr_tmp_10)) => {
            unreachable!()
        },
        Ok(__zr_flow_5::Exit0(__zr_tmp_10)) => {
            return __zr_tmp_10;
        },
        Err(__zr_tmp_11) => {
            ::std::panic::resume_unwind(__zr_tmp_11)
        },
    }
}

fn plain(c: &::zrrt::refs::Ref<Counter>) -> i32 {
    '__zr_acquire_17: {
        let __zr_port_19 = &(c);
        let __zr_port_19 = __zr_port_19.__zr_write();
        let __zr_permit_20 = match __zr_port_19.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_17 };
        let __zr_locked_18 = &mut *__zr_permit_20.__zr_get_mut();
        let __zr_permit_20_body = __zr_permit_20.__zr_body();
        {
            (*__zr_locked_18).inc();
            return 10;
        }
    };
    return 0;
}

fn tagged(c: &::zrrt::refs::Ref<Counter>) -> i32 {
    '__zr_acquire_21: {
        let __zr_port_23 = &(c);
        let __zr_port_23 = __zr_port_23.__zr_write();
        let __zr_permit_24 = match __zr_port_23.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_21 };
        let __zr_locked_22 = &mut *__zr_permit_24.__zr_get_mut();
        let __zr_permit_24_body = __zr_permit_24.__zr_body();
        {
            (*__zr_locked_22).inc();
            return 11;
        }
    };
    return 0;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let a: i32 = {
        '__zr_blk_25: {
            if false {
                break '__zr_blk_25 1;
            } else {
                break '__zr_blk_25 ({
                    '__zr_blk_26: {
                        if true {
                            break '__zr_blk_26 2;
                        } else {
                            break '__zr_blk_26 ({
                                '__zr_blk_27: {
                                    break '__zr_blk_27 3;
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
        '__zr_blk_28: {
            if false {
                break '__zr_blk_28 1;
            } else if false {
                break '__zr_blk_28 2;
            } else {
                break '__zr_blk_28 ({
                    '__zr_blk_29: {
                        break '__zr_blk_29 3;
                    }
                });
            }
        }
    };
    println!("{}", last);
    let partial: Option<i32> = {
        '__zr_blk_30: {
            if false {
                break '__zr_blk_30 Some(1);
            } else {
                break '__zr_blk_30 ({
                    '__zr_blk_31: {
                        if false {
                            break '__zr_blk_31 Some(2);
                        }
                        break '__zr_blk_31 None;
                    }
                });
            }
        }
    };
    println!("{}", (partial).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let ignored: i32 = {
        '__zr_blk_32: {
            {
                '__zr_blk_33: {
                    if true {
                        break '__zr_blk_33 Some(1);
                    }
                    break '__zr_blk_33 None;
                }
            };
            break '__zr_blk_32 2;
        }
    };
    println!("{}", ignored);
    let loopValue: Option<i32> = {
        '__zr_blk_34: {
            'found: for i in 0..3 {
                if i == 1 {
                    break '__zr_blk_34 Some(i);
                }
            }
            break '__zr_blk_34 None;
        }
    };
    println!("{}", (loopValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let switchValue: i32 = ('__zr_blk_35: {
    match true {
        true => {
            break '__zr_blk_35 6;
        },
        false => {
            break '__zr_blk_35 7;
        },
    }
});
    println!("{}", switchValue);
    let counter: ::zrrt::refs::Ref<Counter> = ::zrrt::refs::Ref::__zr_new(Counter { n: 0 });
    println!("{}", plain(&counter));
    println!("{}", tagged(&counter));
    '__zr_acquire_36: {
        let __zr_port_38 = &(counter);
        let __zr_port_38 = __zr_port_38.__zr_read();
        let __zr_permit_39 = match __zr_port_38.__zr_lock() { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_36 };
        let __zr_locked_37 = &*__zr_permit_39.__zr_get();
        {
            println!("{}", (*__zr_locked_37).n);
        }
    };
    {
        '__zr_blk_40: {
            if true {
                break '__zr_blk_40 Some(4);
            }
            break '__zr_blk_40 None;
        }
    };
    println!("after if");
    {
        '__zr_blk_41: {
            '__zr_label_loop: for i in 0..2 {
                break '__zr_blk_41 Some(5);
            }
            break '__zr_blk_41 None;
        }
    };
    println!("after for");
    '__zr_blk_42: {
        match true {
            true => {
                break '__zr_blk_42 6;
            },
            false => {
                break '__zr_blk_42 7;
            },
        }
    }
    ;
    {
        '__zr_blk_43: {
            break '__zr_blk_43 8;
        }
    };
    let cut: Option<i32> = {
        '__zr_blk_44: {
            if true {
                break '__zr_blk_44 None;
            } else {
                break '__zr_blk_44 Some(7);
            }
            break '__zr_blk_44 None;
        }
    };
    println!("{}", (cut).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let scope: Option<i32> = {
        '__zr_blk_45: {
            if true {
                break '__zr_blk_45 None;
            }
            break '__zr_blk_45 Some(8);
            break '__zr_blk_45 None;
        }
    };
    println!("{}", (scope).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", locked());
    '__zr_blk_46: for i in 0..2 {
        let mut __zr_pending_51: ::std::option::Option<(String,)> = ::std::option::Option::None;
        let mut __zr_pending_52: ::std::option::Option<(String,)> = ::std::option::Option::None;
        let __zr_once_56 = crate::zr_rt::Once;
        let mut __zr_result_57 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            ::std::mem::drop(__zr_once_56);
            let mut __zr_task_arg_69 = format!("defer {} first", i);
            __zr_pending_51 = ::std::option::Option::Some((__zr_task_arg_69,));
            let mut __zr_task_arg_72 = format!("defer {} second", i);
            __zr_pending_52 = ::std::option::Option::Some((__zr_task_arg_72,));
            println!("body {}", i);
        }));
        let __zr_failed_58 = __zr_result_57.is_err();
        let mut __zr_cleanup_result_59: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
        if let ::std::option::Option::Some((mut __zr_deferred_48,)) = __zr_pending_52.take() {
            crate::zr_rt::cleanup(&mut __zr_cleanup_result_59, __zr_failed_58, || {
                let mut __zr_deferred_48 = __zr_deferred_48;
                println!("{}", __zr_deferred_48);
            });
        }
        if let ::std::option::Option::Some((mut __zr_deferred_47,)) = __zr_pending_51.take() {
            crate::zr_rt::cleanup(&mut __zr_cleanup_result_59, __zr_failed_58, || {
                let mut __zr_deferred_47 = __zr_deferred_47;
                println!("{}", __zr_deferred_47);
            });
        }
        if let ::std::result::Result::Err(__zr_cleanup_failure_60) = __zr_cleanup_result_59 { __zr_result_57 = ::std::result::Result::Err(__zr_cleanup_failure_60); }
        match __zr_result_57 {
            Ok(__zr_tmp_54) => {
                __zr_tmp_54
            },
            Err(__zr_tmp_55) => {
                ::std::panic::resume_unwind(__zr_tmp_55)
            },
        }
    }
}
