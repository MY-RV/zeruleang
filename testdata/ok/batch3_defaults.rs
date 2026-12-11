#![forbid(unsafe_code)]
// Generado por zer desde main.zr. No editar.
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
use crate::lib::external;
use crate::lib::grouped;

fn number(n: i32) -> i32 {
    println!("arg {}", n);
    return n;
}

fn copy(a: i32, b: i32) -> i32 {
    return b;
}

fn cascade(a: i32, b: i32, c: i32) -> i32 {
    return c;
}

fn named(__zr_group_1: i32, v: i32) -> i32 {
    return v;
}

fn owned(a: String, b: &str) -> String {
    return format!("{} {}", a, b);
}

fn same<T: ::std::clone::Clone + 'static>(a: &T, b: &T) -> T {
    return (*b).clone();
}

fn relay<T: ::std::clone::Clone + 'static>(n: &T) -> T {
    return { let __zr_arg_9 = n; let __zr_tmp_0 = &(__zr_default_10(__zr_arg_9)); same::<T>(__zr_arg_9, __zr_tmp_0) };
}

fn say(a: i32, b: i32) {
    println!("defer {}", b);
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut __zr_pending_5: ::std::option::Option<(i32, i32)> = ::std::option::Option::None;
    let __zr_once_17 = crate::zr_rt::Once;
    let mut __zr_result_18 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
        ::std::mem::drop(__zr_once_17);
        println!("{}", { let __zr_arg_13 = number(3); let __zr_tmp_7 = __zr_default_14(__zr_arg_13); copy(__zr_arg_13, __zr_tmp_7) });
        println!("{}", copy(1, 2));
        println!("{}", { let __zr_arg_15 = number(5); let __zr_arg_17 = __zr_default_16(__zr_arg_15); let __zr_tmp_8 = __zr_default_18(__zr_arg_17); cascade(__zr_arg_15, __zr_arg_17, __zr_tmp_8) });
        println!("{}", { let __zr_tmp_9 = 0; let __zr_arg_19 = number(7); let __zr_tmp_10 = __zr_default_18(__zr_arg_19); cascade(__zr_tmp_9, __zr_arg_19, __zr_tmp_10) });
        println!("{}", { let __zr_arg_20 = number(9); let __zr_tmp_11 = __zr_default_21(__zr_arg_20); named(__zr_arg_20, __zr_tmp_11) });
        println!("{}", { let __zr_arg_22 = String::from("ok"); let __zr_tmp_12 = &__zr_default_23(&__zr_arg_22); owned(__zr_arg_22, __zr_tmp_12) });
        println!("{}", { let __zr_arg_24 = number(10); let __zr_tmp_13 = crate::lib::__zr_default_1(__zr_arg_24); external(__zr_arg_24, __zr_tmp_13) });
        println!("{}", { let __zr_arg_25 = number(20); let __zr_tmp_14 = crate::lib::__zr_default_2(__zr_arg_25); grouped(__zr_arg_25, __zr_tmp_14) });
        println!("{}", relay::<i32>(&(30)));
        let mut __zr_task_arg_28 = number(40);
        let mut __zr_task_arg_29 = __zr_default_27(__zr_task_arg_28);
        __zr_pending_5 = ::std::option::Option::Some((__zr_task_arg_28, __zr_task_arg_29));
    }));
    let __zr_failed_19 = __zr_result_18.is_err();
    let mut __zr_cleanup_result_20: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some((mut __zr_deferred_1, mut __zr_deferred_2)) = __zr_pending_5.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_20, __zr_failed_19, || {
            let mut __zr_deferred_1 = __zr_deferred_1;
            let mut __zr_deferred_2 = __zr_deferred_2;
            say(__zr_deferred_1, __zr_deferred_2);
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_21) = __zr_cleanup_result_20 { __zr_result_18 = ::std::result::Result::Err(__zr_cleanup_failure_21); }
    match __zr_result_18 {
        Ok(__zr_tmp_15) => {
            __zr_tmp_15
        },
        Err(__zr_tmp_16) => {
            ::std::panic::resume_unwind(__zr_tmp_16)
        },
    }
}

pub(crate) fn __zr_default_10<T: ::std::clone::Clone + 'static>(a: &T) -> T {
    return (*a).clone();
}

pub(crate) fn __zr_default_14(a: i32) -> i32 {
    return a;
}

pub(crate) fn __zr_default_16(a: i32) -> i32 {
    return a;
}

pub(crate) fn __zr_default_18(b: i32) -> i32 {
    return b + 1;
}

pub(crate) fn __zr_default_21(__zr_group_1: i32) -> i32 {
    return __zr_group_1;
}

pub(crate) fn __zr_default_23(a: &str) -> String {
    return a.to_string();
}

pub(crate) fn __zr_default_27(a: i32) -> i32 {
    return a;
}

mod lib {

    fn private(n: i32) -> i32 {
        return n + 1;
    }

    pub fn external(a: i32, b: i32) -> i32 {
        return b;
    }

    pub fn grouped(a: i32, b: i32) -> i32 {
        return b;
    }

    pub(crate) fn __zr_default_1(a: i32) -> i32 {
        return private(a);
    }

    pub(crate) fn __zr_default_2(a: i32) -> i32 {
        return private(a);
    }
}
