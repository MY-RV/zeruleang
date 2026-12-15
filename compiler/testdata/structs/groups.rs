#![forbid(unsafe_code)]
// Generado por zer desde groups.zr. No editar.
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

#[derive(Clone)]
struct Job {
    name: String,
    retries: i32,
}

impl Job {
    fn new(name: &str, retries: i32) -> Job {
        return Job { name: name.to_string(), retries: retries };
    }
}

fn send(to: &str, retries: i32, timeout: i32) {
    println!("{} {} {}", to, retries, timeout);
}

fn op(__zr_group_1: &str, __zr_group_2: i32, __zr_group_3: i32) -> i32 {
    return if ((__zr_group_1).to_string() == ("+").to_string()) { __zr_group_2 + __zr_group_3 } else { __zr_group_2 - __zr_group_3 };
}

fn minMax(xs: &[i32]) -> (i32, i32) {
    return ((xs)[(0) as usize], (xs)[(1) as usize]);
}

fn aliased(__zr_group_4: i32, __zr_group_5: i32) {
    send("alias", __zr_group_4, __zr_group_5);
}

fn mixed(a: i32, n: i32, __zr_group_6: i32, content: &str, c: i32) {
    println!("{} {} {} {} {}", a, n, __zr_group_6, content, c);
}

fn one() -> (i32,) {
    return (7,);
}

fn empty() -> () {
    return ();
}

fn next() -> i32 {
    println!("default");
    return 8;
}

fn withDefault(a: i32) {
    println!("{}", a);
}

fn optional(a: &Option<i32>) {
    println!("{}", (a).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}

fn forward(__zr_group_7: i32, __zr_group_8: i32) {
    aliased(__zr_group_7, __zr_group_8);
}

fn modify(__zr_group_9: &mut Vec<i32>, __zr_group_10: String) {
    { let __zr_tmp_0 = 7; let __zr_tmp_1 = &mut (*(__zr_group_9)); __zr_tmp_1.push(__zr_tmp_0);  };
    println!("{}", __zr_group_10);
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    send("a", 5, 30);
    send("b", 3, 30);
    let __zr_group_24: i32 = 1;
    send("c", 3, __zr_group_24);
    println!("{}", op("+", 2, 3));
    let (min, max) = minMax(&(vec![1, 9]));
    let x: i32 = {
        '__zr_blk_2: {
            let t: i32 = min * 2;
            break '__zr_blk_2 t + max;
        }
    };
    println!("{} {} {}", min, max, x);
    aliased(3, 30);
    forward(2, 30);
    mixed(1, 2, 3, "four", 5);
    let job: Job = Job::new("build", 4);
    println!("{} {}", job.name, job.retries);
    let (a,) = one();
    println!("{}", a);
    let () = empty();
    withDefault(next());
    withDefault(1);
    optional(&None);
    optional(&Some(4));
    let mut items: Vec<i32> = vec![1];
    let name: String = String::from("owned");
    modify(&mut items, name);
    println!("{}", ((items).len()));
    let nested: i32 = {
        '__zr_blk_3: {
            if true {
                break '__zr_blk_3 ({
                    '__zr_blk_4: {
                        break '__zr_blk_4 6;
                    }
                });
            }
            break '__zr_blk_3 0;
        }
    };
    println!("{}", nested);
    let mut y: i32 = 0;
    y = {
        '__zr_blk_5: {
            for i in 0..3 {
                if i == 2 {
                    break '__zr_blk_5 i;
                }
            }
            break '__zr_blk_5 9;
        }
    };
    println!("{}", y);
    let __zr_group_36: i32 = next();
    withDefault(__zr_group_36);
    withDefault(__zr_group_36);
}
