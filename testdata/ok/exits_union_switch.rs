// Generado por zer desde exits_union_switch.zr. No editar.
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
pub(crate) enum __zr_union_1 {
    Case0(Circle),
    Case1(Rect),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum __zr_union_2 {
    Case0,
    Case1,
}
impl ::std::fmt::Display for __zr_union_2 {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Case0 => write!(f, "{}", "circle"),
            Self::Case1 => write!(f, "{}", "rect"),
        }
    }
}

#[derive(Clone, Copy)]
struct Circle {
    radius: i32,
}

#[derive(Clone, Copy)]
struct Rect {
    width: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Priority {
    Low,
    High,
}
impl Priority {
    fn __zr_values_1() -> &'static [Self; 2] {
        &[Self::Low, Self::High]
    }
    fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "Low" => (Some(Self::Low), None),
            "High" => (Some(Self::High), None),
            _ => (None, Some(ZrError { msg: String::from("key inválida para Priority") })),
        }
    }
}
impl ::std::fmt::Display for Priority {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::Low => "Low",
            Self::High => "High",
        })
    }
}

fn area(s: __zr_union_1, p: Priority) -> i32 {
    enum __zr_flow_4<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_4<(), i32> {
        __zr_flow_4::Value({
            return __zr_flow_4::Exit0(('__zr_blk_5: {
    match &(s) {
        __zr_union_1::Case0(c) => {
            match p {
                Priority::High => {
                    break '__zr_blk_5 c.radius;
                },
                Priority::Low => {
                },
            }
            '__zr_blk_6: for i in 0..2 {
                if i == 1 {
                    break '__zr_blk_5 c.radius + 1;
                }
            }
            break '__zr_blk_5 0;
        },
        __zr_union_1::Case1(r) => {
            crate::zr_rt::fail(&("rectángulo").to_string(), None);
        },
    }
}));
        })
    })) {
        Ok(__zr_flow_4::Value(__zr_tmp_7)) => {
            unreachable!()
        },
        Ok(__zr_flow_4::Exit0(__zr_tmp_7)) => {
            return __zr_tmp_7;
        },
        Err(__zr_tmp_8) => {
            let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_8.as_ref()) };
            return -1;
        },
    }
}

fn returnFunction(s: __zr_union_1) -> i32 {
    let value: i32 = ('__zr_blk_9: {
    match &(s) {
        __zr_union_1::Case0(c) => {
            return c.radius;
        },
        __zr_union_1::Case1(r) => {
            break '__zr_blk_9 0;
        },
    }
});
    return value + 10;
}

fn fail<T: ::std::clone::Clone + 'static>() -> T {
    crate::zr_rt::fail(&("genérico").to_string(), None);
}

fn neverUnion(ok: bool) -> __zr_union_1 {
    return {
        '__zr_blk_10: {
            if ok {
                break '__zr_blk_10 __zr_union_1::Case0(Circle { radius: 7 });
            } else {
                crate::zr_rt::fail(&("unión").to_string(), None);
            }
        }
    };
}

fn shapeForDefer() -> __zr_union_1 {
    return __zr_union_1::Case0(Circle { radius: 6 });
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    println!("{}", area(__zr_union_1::Case0(Circle { radius: 3 }), Priority::High));
    println!("{}", area(__zr_union_1::Case0(Circle { radius: 3 }), Priority::Low));
    println!("{}", area(__zr_union_1::Case1(Rect { width: 2 }), Priority::High));
    println!("{}", returnFunction(__zr_union_1::Case0(Circle { radius: 9 })));
    'outer: for i in 0..3 {
        let shape: __zr_union_1 = __zr_union_1::Case0(Circle { radius: i });
        '__zr_blk_11: {
            match &(shape) {
                __zr_union_1::Case0(c) => {
                    if c.radius == 0 {
                        break '__zr_blk_11;
                    }
                    '__zr_blk_12: for j in 0..2 {
                        if j == 0 {
                            break '__zr_blk_12;
                        }
                        println!("no");
                    }
                    if c.radius == 2 {
                        break 'outer;
                    }
                    println!("círculo {}", c.radius);
                },
                __zr_union_1::Case1(r) => {
                    continue 'outer;
                },
            }
        }
        println!("después {}", i);
    }
    let delayed: i32 = ('__zr_blk_13: {
    let mut __zr_tmp_14 = crate::zr_rt::Defers(::std::vec::Vec::new());
    match &(shapeForDefer()) {
        __zr_union_1::Case0(c) => {
            let mut __zr_tmp_15 = (*c).clone();
            __zr_tmp_14.0.push(::std::boxed::Box::new(move || unsafe {
                println!("binding {}", __zr_tmp_15.radius);
            }));
            break '__zr_blk_13 c.radius;
        },
        __zr_union_1::Case1(r) => {
            break '__zr_blk_13 r.width;
        },
    }
});
    println!("{}", delayed);
    let (kind, err) = { match "circle" { "circle" => (Some(__zr_union_2::Case0), None), "rect" => (Some(__zr_union_2::Case1), None), _ => (None, Some(ZrError { msg: String::from("valor inválido para unión") })) } };
    if !(err).is_some() {
        println!("{}", (kind).unwrap());
    }
    let shape: __zr_union_1 = neverUnion(true);
    match &(shape) {
        __zr_union_1::Case0(c) => {
            println!("{}", c.radius);
        },
        __zr_union_1::Case1(r) => {
            println!("{}", r.width);
        },
    }
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_17: {
                println!("{}", fail::<i32>());
            }
        })) {
            Ok(__zr_tmp_18) => {
                __zr_tmp_18
            },
            Err(__zr_tmp_19) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_19.as_ref()) };
                '__zr_blk_17: {
                    println!("{}", e);
                }
            },
        }
    };
}
