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
    let mut __zr_tmp_11: Vec<i32>;
    let mut __zr_tmp_12: Counter;
    let mut __zr_tmp_13 = crate::zr_rt::Defers(::std::vec::Vec::new());
    let (__zr_tmp_14, __zr_tmp_15) = pair();
    __zr_tmp_5 = __zr_tmp_14;
    __zr_tmp_6 = __zr_tmp_15;
    let __zr_tmp_16 = &raw mut __zr_tmp_5;
    let __zr_tmp_17 = &raw mut __zr_tmp_6;
    __zr_tmp_13.0.push(::std::boxed::Box::new(move || unsafe {
        println!("tupla {} {}", (*__zr_tmp_16), (*__zr_tmp_17));
    }));
    __zr_tmp_7 = String::from("grupo");
    let __zr_tmp_18 = &raw mut __zr_tmp_7;
    __zr_tmp_13.0.push(::std::boxed::Box::new(move || unsafe {
        println!("{}", (*__zr_tmp_18));
    }));
    __zr_tmp_8 = String::from("primero");
    let __zr_tmp_19 = &raw mut __zr_tmp_8;
    __zr_tmp_13.0.push(::std::boxed::Box::new(move || unsafe {
        println!("{}", (*__zr_tmp_19));
    }));
    __zr_tmp_9 = String::from("segundo");
    let __zr_tmp_20 = &raw mut __zr_tmp_9;
    __zr_tmp_13.0.push(::std::boxed::Box::new(move || unsafe {
        println!("{}", (*__zr_tmp_20));
    }));
    __zr_tmp_10 = String::from("vivo");
    {
        '__zr_blk_21: {
            let mut __zr_tmp_22 = crate::zr_rt::Defers(::std::vec::Vec::new());
            let __zr_tmp_23 = &raw mut __zr_tmp_10;
            __zr_tmp_22.0.push(::std::boxed::Box::new(move || unsafe {
                let taken: String = (*__zr_tmp_23).clone();
                println!("{}", taken);
            }));
        }
    };
    println!("{}", __zr_tmp_10);
    __zr_tmp_11 = vec![1];
    add(&mut __zr_tmp_11);
    println!("{}", ((__zr_tmp_11).len() as i32));
    __zr_tmp_12 = Counter { value: 0 };
    __zr_tmp_12.finish();
    println!("{}", __zr_tmp_12.value);
    {
        let mut __zr_tmp_24 = crate::zr_rt::Defers(::std::vec::Vec::new());
        'all: for i in 0..3 {
            let mut __zr_tmp_25 = i;
            __zr_tmp_24.0.push(::std::boxed::Box::new(move || unsafe {
                println!("índice {}", __zr_tmp_25);
            }));
        }
    }
    {
        let mut __zr_tmp_26 = crate::zr_rt::Defers(::std::vec::Vec::new());
        'words: for word in (&(vec![String::from("a"), String::from("b")])).iter() {
            let mut __zr_tmp_27 = word.to_string();
            __zr_tmp_26.0.push(::std::boxed::Box::new(move || unsafe {
                println!("{}", __zr_tmp_27);
            }));
        }
    }
    {
        let mut __zr_tmp_28 = crate::zr_rt::Defers(::std::vec::Vec::new());
        'direct: for i in 0..2 {
            let temp: String = format!("local {}", i);
            let mut __zr_tmp_29 = temp;
            __zr_tmp_28.0.push(::std::boxed::Box::new(move || unsafe {
                println!("{}", __zr_tmp_29);
            }));
        }
    }
    {
        '__zr_blk_30: {
            let mut __zr_tmp_31: String;
            let mut __zr_tmp_32 = crate::zr_rt::Defers(::std::vec::Vec::new());
            __zr_tmp_31 = String::from("etiqueta");
            let __zr_tmp_33 = &raw mut __zr_tmp_31;
            __zr_tmp_32.0.push(::std::boxed::Box::new(move || unsafe {
                println!("{}", (*__zr_tmp_33));
            }));
            break '__zr_blk_30;
        }
    };
    {
        '__zr_blk_34: {
            let mut __zr_tmp_35 = crate::zr_rt::Defers(::std::vec::Vec::new());
            if true {
                let localIf: String = String::from("if");
                let mut __zr_tmp_36 = localIf;
                __zr_tmp_35.0.push(::std::boxed::Box::new(move || unsafe {
                    println!("{}", __zr_tmp_36);
                }));
                break '__zr_blk_34;
            }
        }
    };
    '__zr_blk_37: {
        let mut __zr_tmp_38 = crate::zr_rt::Defers(::std::vec::Vec::new());
        match 1 {
            1 => {
                let localSwitch: String = String::from("switch");
                let mut __zr_tmp_39 = localSwitch;
                __zr_tmp_38.0.push(::std::boxed::Box::new(move || unsafe {
                    println!("{}", __zr_tmp_39);
                }));
                break '__zr_blk_37;
            },
            _ => {
                println!("no");
            },
        }
    }
    {
        '__zr_blk_40: {
            let mut __zr_tmp_41 = crate::zr_rt::Defers(::std::vec::Vec::new());
            __zr_tmp_41.0.push(::std::boxed::Box::new(move || unsafe {
                let mut __zr_tmp_42 = crate::zr_rt::Defers(::std::vec::Vec::new());
                __zr_tmp_42.0.push(::std::boxed::Box::new(move || unsafe {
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
