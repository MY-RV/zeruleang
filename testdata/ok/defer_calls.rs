// Generado por zer desde defer_calls.zr. No editar.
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

#[derive(Clone, Copy)]
struct Counter {
    n: i32,
}

impl Counter {
    fn bump(&mut self) {
        self.n += 1;
    }
}

fn input(n: i32) -> i32 {
    println!("input {}", n);
    return n;
}

fn finish(n: i32) -> i32 {
    let mut __zr_tmp_0 = crate::zr_rt::Defers(::std::vec::Vec::new());
    let __zr_tmp_1 = &raw const n;
    __zr_tmp_0.0.push(::std::boxed::Box::new(move || unsafe {
        println!("callee defer {}", (*__zr_tmp_1));
    }));
    println!("finish {}", n);
    return n;
}

fn failure() {
    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
        crate::zr_rt::fail(&("rescued cleanup").to_string(), None);
    })) {
        Ok(__zr_tmp_3) => {
            __zr_tmp_3
        },
        Err(__zr_tmp_4) => {
            let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_4.as_ref()) };
            println!("{}", e);
        },
    }
}

fn update(value: &mut Counter) {
    value.bump();
}

fn borrowed(value: &mut Counter) {
    let mut __zr_tmp_5 = crate::zr_rt::Defers(::std::vec::Vec::new());
    let __zr_tmp_6 = &raw mut *value;
    __zr_tmp_5.0.push(::std::boxed::Box::new(move || unsafe {
        (&mut *__zr_tmp_6).bump();
    }));
}

fn mutable() {
    let mut __zr_tmp_7: Counter;
    let mut __zr_tmp_8 = crate::zr_rt::Defers(::std::vec::Vec::new());
    __zr_tmp_7 = Counter { n: 0 };
    borrowed(&mut __zr_tmp_7);
    let __zr_tmp_9 = &raw mut __zr_tmp_7;
    __zr_tmp_8.0.push(::std::boxed::Box::new(move || unsafe {
        println!("counter {}", (*__zr_tmp_9).n);
    }));
    let __zr_tmp_10 = &raw mut __zr_tmp_7;
    __zr_tmp_8.0.push(::std::boxed::Box::new(move || unsafe {
        (*__zr_tmp_10).bump();
    }));
    let __zr_tmp_11 = &raw mut __zr_tmp_7;
    __zr_tmp_8.0.push(::std::boxed::Box::new(move || unsafe {
        update(&mut (*__zr_tmp_11));
    }));
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut __zr_tmp_12: ::std::boxed::Box<dyn Fn(i32) -> ()>;
    let mut __zr_tmp_13 = crate::zr_rt::Defers(::std::vec::Vec::new());
    mutable();
    let mut __zr_task_arg_14 = input(1);
    __zr_tmp_13.0.push(::std::boxed::Box::new(move || unsafe {
        finish(__zr_task_arg_14);
    }));
    let mut __zr_task_arg_16 = input(2);
    __zr_tmp_13.0.push(::std::boxed::Box::new(move || unsafe {
        finish(__zr_task_arg_16);
    }));
    __zr_tmp_13.0.push(::std::boxed::Box::new(move || unsafe {
        failure();
    }));
    {
        '__zr_blk_14: {
            let mut __zr_tmp_15 = crate::zr_rt::Defers(::std::vec::Vec::new());
            let mut __zr_task_arg_21 = String::from("scope cleanup");
            __zr_tmp_15.0.push(::std::boxed::Box::new(move || unsafe {
                println!("{}", __zr_task_arg_21);
            }));
            let mut __zr_task_arg_23 = String::from("main cleanup");
            __zr_tmp_13.0.push(::std::boxed::Box::new(move || unsafe {
                println!("{}", __zr_task_arg_23);
            }));
            println!("scope");
        }
    };
    __zr_tmp_12 = ::std::boxed::Box::new(move |x: i32| {
        println!("{}", x);
    });
    let mut __zr_task_arg_25 = __zr_tmp_12;
    let mut __zr_task_arg_26 = input(3);
    __zr_tmp_13.0.push(::std::boxed::Box::new(move || unsafe {
        (__zr_task_arg_25)(__zr_task_arg_26);
    }));
    let mut __zr_task_arg_28 = String::from("last");
    __zr_tmp_13.0.push(::std::boxed::Box::new(move || unsafe {
        println!("{}", __zr_task_arg_28);
    }));
    println!("body");
}
