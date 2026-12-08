// Generado por zer desde defer_scopes.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, unused_unsafe, arithmetic_overflow, unconditional_panic)]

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
    value: i32,
}

impl Counter {
    fn finish(&mut self) {
        let mut __zr_tmp_0 = crate::zr_rt::Defers(::std::vec::Vec::new());
        let __zr_tmp_1 = &raw mut *self;
        __zr_tmp_0.0.push(::std::boxed::Box::new(move || unsafe {
            (&mut *__zr_tmp_1).value += 1;
        }));
    }
}

fn add(xs: &mut Vec<i32>) {
    let mut __zr_tmp_2 = crate::zr_rt::Defers(::std::vec::Vec::new());
    let __zr_tmp_3 = &raw mut *xs;
    __zr_tmp_2.0.push(::std::boxed::Box::new(move || unsafe {
        { let __zr_tmp_4 = 2; ((&mut *__zr_tmp_3)).push(__zr_tmp_4); };
    }));
}

fn pair() -> (String, i32) {
    return (String::from("hola"), 3);
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let mut __zr_tmp_5: String;
    let mut __zr_tmp_6: i32;
    let mut __zr_tmp_7: String;
    let mut __zr_tmp_8: String;
    let mut __zr_tmp_9: String;
    let mut __zr_tmp_10: String;
    let mut __zr_tmp_11 = crate::zr_rt::Defers(::std::vec::Vec::new());
    let (__zr_tmp_12, __zr_tmp_13) = pair();
    __zr_tmp_5 = __zr_tmp_12;
    __zr_tmp_6 = __zr_tmp_13;
    let __zr_tmp_14 = &raw mut __zr_tmp_5;
    let __zr_tmp_15 = &raw mut __zr_tmp_6;
    __zr_tmp_11.0.push(::std::boxed::Box::new(move || unsafe {
        println!("tupla {} {}", (*__zr_tmp_14), (*__zr_tmp_15));
    }));
    __zr_tmp_7 = String::from("grupo");
    let __zr_tmp_16 = &raw mut __zr_tmp_7;
    __zr_tmp_11.0.push(::std::boxed::Box::new(move || unsafe {
        println!("{}", (*__zr_tmp_16));
    }));
    __zr_tmp_8 = String::from("primero");
    let __zr_tmp_17 = &raw mut __zr_tmp_8;
    __zr_tmp_11.0.push(::std::boxed::Box::new(move || unsafe {
        println!("{}", (*__zr_tmp_17));
    }));
    __zr_tmp_9 = String::from("segundo");
    let __zr_tmp_18 = &raw mut __zr_tmp_9;
    __zr_tmp_11.0.push(::std::boxed::Box::new(move || unsafe {
        println!("{}", (*__zr_tmp_18));
    }));
    __zr_tmp_10 = String::from("vivo");
    {
        '__zr_blk_19: {
            let mut __zr_tmp_20 = crate::zr_rt::Defers(::std::vec::Vec::new());
            let __zr_tmp_21 = &raw mut __zr_tmp_10;
            __zr_tmp_20.0.push(::std::boxed::Box::new(move || unsafe {
                let taken: String = (*__zr_tmp_21).clone();
                println!("{}", taken);
            }));
        }
    };
    println!("{}", __zr_tmp_10);
    let mut xs: Vec<i32> = vec![1];
    add(&mut xs);
    println!("{}", ((xs).len() as i32));
    let mut counter: Counter = Counter { value: 0 };
    counter.finish();
    println!("{}", counter.value);
    {
        let mut __zr_tmp_22 = crate::zr_rt::Defers(::std::vec::Vec::new());
        'all: for i in 0..3 {
            let mut __zr_tmp_23 = i;
            __zr_tmp_22.0.push(::std::boxed::Box::new(move || unsafe {
                println!("índice {}", __zr_tmp_23);
            }));
        }
    }
    {
        let mut __zr_tmp_24 = crate::zr_rt::Defers(::std::vec::Vec::new());
        'words: for word in (&(vec![String::from("a"), String::from("b")])).iter() {
            let mut __zr_tmp_25 = word.to_string();
            __zr_tmp_24.0.push(::std::boxed::Box::new(move || unsafe {
                println!("{}", __zr_tmp_25);
            }));
        }
    }
    {
        let mut __zr_tmp_26 = crate::zr_rt::Defers(::std::vec::Vec::new());
        'direct: for i in 0..2 {
            let temp: String = format!("local {}", i);
            let mut __zr_tmp_27 = temp;
            __zr_tmp_26.0.push(::std::boxed::Box::new(move || unsafe {
                println!("{}", __zr_tmp_27);
            }));
        }
    }
    {
        '__zr_blk_28: {
            let mut __zr_tmp_29: String;
            let mut __zr_tmp_30 = crate::zr_rt::Defers(::std::vec::Vec::new());
            __zr_tmp_29 = String::from("etiqueta");
            let __zr_tmp_31 = &raw mut __zr_tmp_29;
            __zr_tmp_30.0.push(::std::boxed::Box::new(move || unsafe {
                println!("{}", (*__zr_tmp_31));
            }));
            break '__zr_blk_28;
        }
    };
    {
        '__zr_blk_32: {
            let mut __zr_tmp_33 = crate::zr_rt::Defers(::std::vec::Vec::new());
            if true {
                let localIf: String = String::from("if");
                let mut __zr_tmp_34 = localIf;
                __zr_tmp_33.0.push(::std::boxed::Box::new(move || unsafe {
                    println!("{}", __zr_tmp_34);
                }));
                break '__zr_blk_32;
            }
        }
    };
    '__zr_blk_35: {
        let mut __zr_tmp_36 = crate::zr_rt::Defers(::std::vec::Vec::new());
        match 1 {
            1 => {
                let localSwitch: String = String::from("switch");
                let mut __zr_tmp_37 = localSwitch;
                __zr_tmp_36.0.push(::std::boxed::Box::new(move || unsafe {
                    println!("{}", __zr_tmp_37);
                }));
                break '__zr_blk_35;
            },
            _ => {
                println!("no");
            },
        }
    }
    {
        '__zr_blk_38: {
            let mut __zr_tmp_39 = crate::zr_rt::Defers(::std::vec::Vec::new());
            __zr_tmp_39.0.push(::std::boxed::Box::new(move || unsafe {
                let mut __zr_tmp_40 = crate::zr_rt::Defers(::std::vec::Vec::new());
                __zr_tmp_40.0.push(::std::boxed::Box::new(move || unsafe {
                    println!("interno");
                }));
                println!("externo");
            }));
        }
    };
    '__zr_label_static: for i in 0..1 {
        break '__zr_label_static;
    }
}
