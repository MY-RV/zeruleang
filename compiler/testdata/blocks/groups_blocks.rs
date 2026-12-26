#![forbid(unsafe_code)]
// Generado por zer desde groups_blocks.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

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
}

fn stamp(label: &str, n: i32) -> i32 {
    println!("{}", label);
    return n;
}

fn r#use(__zr_group_1: i32, __zr_group_2: &Option<String>) {
    println!("{} {}", __zr_group_1, (__zr_group_2).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}

fn forward(__zr_group_3: i32, __zr_group_4: &Option<String>) {
    r#use(__zr_group_3, __zr_group_4);
}

fn two(__zr_group_5: i32, separator: &str, __zr_group_6: i32) -> i32 {
    println!("{}", separator);
    return __zr_group_5 + __zr_group_6;
}

fn single() -> (String,) {
    return (String::from("one"),);
}

fn pair() -> (String, i32) {
    return (String::from("pair"), 9);
}

fn fromReturn() -> i32 {
    return {
        '__zr_blk_0: {
            let n: i32 = 3;
            break '__zr_blk_0 n + 1;
        }
    };
}

fn groupBlock() -> (i32,) {
    return {
        '__zr_blk_1: {
            let n: i32 = 6;
            break '__zr_blk_1 (n,);
        }
    };
}

fn edit(__zr_group_7: &mut Vec<i32>) {
    { let __zr_tmp_2 = 8; let __zr_tmp_3 = &mut (*(__zr_group_7)); __zr_tmp_3.push(__zr_tmp_2);  };
}

fn forwardEdit(__zr_group_8: &mut Vec<i32>) {
    edit(&mut *__zr_group_8);
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_group_24: i32 = stamp("local", 7);
    r#use(__zr_group_24, &None);
    r#use(__zr_group_24, &None);
    r#use(stamp("default", 3), &None);
    forward(2, &Some(String::from("hello")));
    r#use(4, &None);
    println!("{}", two(2, "two", 5));
    let (only,) = single();
    println!("{}", only);
    let (first, second) = pair();
    println!("{} {}", first, second);
    let mut value: i32 = {
        '__zr_blk_4: {
            for i in 0..3 {
                if i == 1 {
                    break '__zr_blk_4 i + 10;
                }
            }
            break '__zr_blk_4 -1;
        }
    };
    value = {
        '__zr_blk_5: {
            if value > 0 {
                break '__zr_blk_5 value + 1;
            }
            break '__zr_blk_5 0;
        }
    };
    println!("{}", value);
    println!("{}", fromReturn());
    let (answer,) = groupBlock();
    println!("{}", answer);
    let mut xs: Vec<i32> = vec![1];
    forwardEdit(&mut xs);
    println!("{}", ((xs).len()));
}
