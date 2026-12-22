#![forbid(unsafe_code)]
// Generado por zer desde defer_late.zr. No editar.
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
struct File {
    name: String,
}

impl File {
    fn show(&self, label: &str) {
        println!("{} {}", label, self.name);
    }

    fn rename(&mut self, name: &str) {
        self.name = name.to_string();
    }

    fn finish(self) {
        println!("finish {}", self.name);
    }
}

fn read(file: &File) {
    println!("read {}", file.name);
}

fn edit(file: &mut File) {
    file.rename("edited");
}

fn take(file: File) {
    println!("take {}", file.name);
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut f: File = File { name: String::from("old") };
    let mut label: String = String::from("before");
    {
        '__zr_blk_0: {
            let mut __zr_pending_3: ::std::option::Option<()> = ::std::option::Option::None;
            let mut __zr_pending_4: ::std::option::Option<()> = ::std::option::Option::None;
            let mut __zr_pending_5: ::std::option::Option<()> = ::std::option::Option::None;
            let mut __zr_pending_6: ::std::option::Option<()> = ::std::option::Option::None;
            let mut __zr_pending_7: ::std::option::Option<()> = ::std::option::Option::None;
            let mut __zr_pending_8: ::std::option::Option<()> = ::std::option::Option::None;
            let __zr_once_12 = crate::zr_rt::Once;
            let mut __zr_result_13 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_12);
                __zr_pending_3 = ::std::option::Option::Some(());
                __zr_pending_4 = ::std::option::Option::Some(());
                __zr_pending_5 = ::std::option::Option::Some(());
                __zr_pending_6 = ::std::option::Option::Some(());
                __zr_pending_7 = ::std::option::Option::Some(());
                __zr_pending_8 = ::std::option::Option::Some(());
                label = String::from("after");
                f.rename("new");
                read(&f);
            }));
            let __zr_failed_14 = __zr_result_13.is_err();
            let mut __zr_cleanup_result_15: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some(()) = __zr_pending_8.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_15, __zr_failed_14, || {
                    f.rename(&label);
                });
            }
            if let ::std::option::Option::Some(()) = __zr_pending_7.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_15, __zr_failed_14, || {
                    edit(&mut f);
                });
            }
            if let ::std::option::Option::Some(()) = __zr_pending_6.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_15, __zr_failed_14, || {
                    (f.clone()).finish();
                });
            }
            if let ::std::option::Option::Some(()) = __zr_pending_5.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_15, __zr_failed_14, || {
                    take(f.clone());
                });
            }
            if let ::std::option::Option::Some(()) = __zr_pending_4.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_15, __zr_failed_14, || {
                    read(&f);
                });
            }
            if let ::std::option::Option::Some(()) = __zr_pending_3.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_15, __zr_failed_14, || {
                    f.show(&label);
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_16) = __zr_cleanup_result_15 { crate::zr_rt::cleanup_failed(&mut __zr_result_13, __zr_cleanup_failure_16); }
            match __zr_result_13 {
                Ok(__zr_tmp_10) => {
                    __zr_tmp_10
                },
                Err(__zr_tmp_11) => {
                    ::std::panic::resume_unwind(__zr_tmp_11)
                },
            }
        }
    };
    read(&f);
    {
        enum __zr_actions_18<P0> {
            Action0(P0),
        }
        let mut __zr_pending_19: ::std::vec::Vec<__zr_actions_18<(i32,)>> = ::std::vec::Vec::new();
        let __zr_once_36 = crate::zr_rt::Once;
        let mut __zr_result_37 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            ::std::mem::drop(__zr_once_36);
            'files: for i in 0..2 {
                let mut __zr_live_21: crate::zr_rt::Live<File> = crate::zr_rt::Live(::std::option::Option::None);
                let mut __zr_pending_24: ::std::option::Option<()> = ::std::option::Option::None;
                let mut __zr_pending_25: ::std::option::Option<()> = ::std::option::Option::None;
                enum __zr_flow_26<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                let __zr_once_29 = crate::zr_rt::Once;
                let mut __zr_result_30 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_26<(), ()> {
                    ::std::mem::drop(__zr_once_29);
                    __zr_flow_26::Value({
                        __zr_live_21.0 = ::std::option::Option::Some(File { name: String::from("first") });
                        __zr_pending_19.push(__zr_actions_18::Action0((i,)));
                        __zr_pending_24 = ::std::option::Option::Some(());
                        __zr_pending_25 = ::std::option::Option::Some(());
                        label = format!("turn {}", i);
                        if i == 0 {
                            return __zr_flow_26::Exit0(());
                        }
                        f.rename("last");
                    })
                }));
                let __zr_failed_31 = __zr_result_30.is_err();
                let mut __zr_cleanup_result_32: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_25.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_32, __zr_failed_31, || {
                        (*__zr_live_21).rename(&format!("item {}", i));
                    });
                }
                if let ::std::option::Option::Some(()) = __zr_pending_24.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_32, __zr_failed_31, || {
                        (*__zr_live_21).show(&label);
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_33) = __zr_cleanup_result_32 { crate::zr_rt::cleanup_failed(&mut __zr_result_30, __zr_cleanup_failure_33); }
                match __zr_result_30 {
                    Ok(__zr_flow_26::Value(__zr_tmp_27)) => {
                        __zr_tmp_27
                    },
                    Ok(__zr_flow_26::Exit0(__zr_tmp_27)) => {
                        continue 'files;
                    },
                    Err(__zr_tmp_28) => {
                        ::std::panic::resume_unwind(__zr_tmp_28)
                    },
                }
            }
        }));
        let __zr_failed_38 = __zr_result_37.is_err();
        let mut __zr_cleanup_result_39: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
        while let ::std::option::Option::Some(__zr_action_40) = __zr_pending_19.pop() {
            match __zr_action_40 {
                __zr_actions_18::Action0((mut __zr_deferred_17,)) => {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_39, __zr_failed_38, || {
                        let mut __zr_deferred_17 = __zr_deferred_17;
                        f.show(&format!("end {}", __zr_deferred_17));
                    });
                }
            }
        }
        if let ::std::result::Result::Err(__zr_cleanup_failure_41) = __zr_cleanup_result_39 { crate::zr_rt::cleanup_failed(&mut __zr_result_37, __zr_cleanup_failure_41); }
        match __zr_result_37 {
            Ok(__zr_tmp_34) => {
                __zr_tmp_34
            },
            Err(__zr_tmp_35) => {
                ::std::panic::resume_unwind(__zr_tmp_35)
            },
        }
    }
    {
        enum __zr_actions_44<P0, P1> {
            Action0(P0),
            Action1(P1),
        }
        let mut __zr_pending_45: ::std::vec::Vec<__zr_actions_44<(File,), (File,)>> = ::std::vec::Vec::new();
        let __zr_once_49 = crate::zr_rt::Once;
        let mut __zr_result_50 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            ::std::mem::drop(__zr_once_49);
            'owned: for i in 0..2 {
                let left: File = File { name: format!("left {}", i) };
                let right: File = File { name: format!("right {}", i) };
                __zr_pending_45.push(__zr_actions_44::Action0((left,)));
                __zr_pending_45.push(__zr_actions_44::Action1((right,)));
            }
        }));
        let __zr_failed_51 = __zr_result_50.is_err();
        let mut __zr_cleanup_result_52: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
        while let ::std::option::Option::Some(__zr_action_53) = __zr_pending_45.pop() {
            match __zr_action_53 {
                __zr_actions_44::Action0((mut __zr_deferred_42,)) => {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_52, __zr_failed_51, || {
                        let mut __zr_deferred_42 = __zr_deferred_42;
                        (__zr_deferred_42).finish();
                    });
                }
                __zr_actions_44::Action1((mut __zr_deferred_43,)) => {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_52, __zr_failed_51, || {
                        let mut __zr_deferred_43 = __zr_deferred_43;
                        take(__zr_deferred_43);
                    });
                }
            }
        }
        if let ::std::result::Result::Err(__zr_cleanup_failure_54) = __zr_cleanup_result_52 { crate::zr_rt::cleanup_failed(&mut __zr_result_50, __zr_cleanup_failure_54); }
        match __zr_result_50 {
            Ok(__zr_tmp_47) => {
                __zr_tmp_47
            },
            Err(__zr_tmp_48) => {
                ::std::panic::resume_unwind(__zr_tmp_48)
            },
        }
    }
}
