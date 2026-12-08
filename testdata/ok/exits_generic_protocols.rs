// Generado por zer desde exits_generic_protocols.zr. No editar.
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

pub(crate) trait Named: 'static {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named>;
    fn __zr_tmp_1(&self) -> Self where Self: Sized;
    fn __zr_tmp_2(&self) -> &dyn Named;
    fn __zr_tmp_3(&mut self) -> &mut dyn Named;
    fn name(&self) -> String;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Named> {
    fn clone(&self) -> Self { self.__zr_tmp_0() }
}
impl Named for ::std::boxed::Box<dyn Named> {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named> { Named::__zr_tmp_0(&**self) }
    fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_2(&self) -> &dyn Named { &**self }
    fn __zr_tmp_3(&mut self) -> &mut dyn Named { &mut **self }
    fn name(&self) -> String { Named::name(&**self) }
}

pub(crate) trait Ready: 'static {
    fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn Ready>;
    fn __zr_tmp_5(&self) -> Self where Self: Sized;
    fn __zr_tmp_6(&self) -> &dyn Ready;
    fn __zr_tmp_7(&mut self) -> &mut dyn Ready;
    fn ready(&self) -> bool;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Ready> {
    fn clone(&self) -> Self { self.__zr_tmp_4() }
}
impl Ready for ::std::boxed::Box<dyn Ready> {
    fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn Ready> { Ready::__zr_tmp_4(&**self) }
    fn __zr_tmp_5(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_6(&self) -> &dyn Ready { &**self }
    fn __zr_tmp_7(&mut self) -> &mut dyn Ready { &mut **self }
    fn ready(&self) -> bool { Ready::ready(&**self) }
}

pub(crate) trait Duplicate: 'static {
    fn __zr_tmp_8(&self) -> ::std::boxed::Box<dyn Duplicate>;
    fn __zr_tmp_9(&self) -> Self where Self: Sized;
    fn __zr_tmp_10(&self) -> &dyn Duplicate;
    fn __zr_tmp_11(&mut self) -> &mut dyn Duplicate;
    fn duplicate(&self) -> Self where Self: Sized;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn Duplicate> {
    fn clone(&self) -> Self { self.__zr_tmp_8() }
}

#[derive(Clone)]
struct Tag {
    text: String,
}

#[derive(Clone, Copy)]
struct Box<T: ::std::clone::Clone + 'static + Named> {
    value: T,
}

#[derive(Clone)]
struct Lease<T: ::std::clone::Clone + 'static + ::std::fmt::Display> {
    id: i32,
    value: T,
}

#[derive(Clone)]
struct Pair {
    first: Lease<String>,
    second: Lease<String>,
}

#[derive(Clone, Copy)]
struct Reader<T: ::std::clone::Clone + 'static> {
    value: T,
}

impl Tag {
    fn name(&self) -> String {
        return self.text.clone();
    }

    fn ready(&self) -> bool {
        return true;
    }

    fn duplicate(&self) -> Tag {
        return {
            '__zr_blk_12: {
                if true {
                    break '__zr_blk_12 (*self).clone();
                } else {
                    crate::zr_rt::fail(&("Self").to_string(), None);
                }
            }
        };
    }
}

impl<T: ::std::clone::Clone + 'static + Named> Box<T> {
    fn get(&self, ok: bool) -> T {
        enum __zr_flow_13<Value, Exit0> {
            Value(Value),
            Exit0(Exit0),
        }
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_13<(), T> {
            __zr_flow_13::Value({
                let mut __zr_tmp_14 = crate::zr_rt::Defers(::std::vec::Vec::new());
                __zr_tmp_14.0.push(::std::boxed::Box::new(move || unsafe {
                    println!("get defer");
                }));
                return __zr_flow_13::Exit0({
                    '__zr_blk_15: {
                        if ok {
                            break '__zr_blk_15 (self.value).clone();
                        } else {
                            crate::zr_rt::fail(&("get").to_string(), None);
                        }
                    }
                });
            })
        })) {
            Ok(__zr_flow_13::Value(__zr_tmp_16)) => {
                unreachable!()
            },
            Ok(__zr_flow_13::Exit0(__zr_tmp_16)) => {
                return __zr_tmp_16;
            },
            Err(__zr_tmp_17) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_17.as_ref()) };
                let mut __zr_tmp_18 = crate::zr_rt::Defers(::std::vec::Vec::new());
                __zr_tmp_18.0.push(::std::boxed::Box::new(move || unsafe {
                    println!("get rescue defer");
                }));
                return (self.value).clone();
            },
        }
    }
}

impl<T: ::std::clone::Clone + 'static + ::std::fmt::Display> Lease<T> {
    fn __zr_dispose(&self) {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let mut __zr_tmp_20 = crate::zr_rt::Defers(::std::vec::Vec::new());
            let __zr_tmp_21 = &raw const self;
            __zr_tmp_20.0.push(::std::boxed::Box::new(move || unsafe {
                println!("dispose defer {}", (*__zr_tmp_21).id);
            }));
            println!("dispose {}:{}", self.id, self.value);
            if self.id == 4 {
                crate::zr_rt::fail(&("dispose").to_string(), None);
            }
        })) {
            Ok(__zr_tmp_22) => {
                __zr_tmp_22
            },
            Err(__zr_tmp_23) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_23.as_ref()) };
                let mut __zr_tmp_24 = crate::zr_rt::Defers(::std::vec::Vec::new());
                __zr_tmp_24.0.push(::std::boxed::Box::new(move || unsafe {
                    println!("dispose rescue defer");
                }));
                println!("dispose rescue: {}", e);
            },
        }
    }
}

impl Pair {
    fn __zr_dispose2(&self) {
        let mut __zr_tmp_25 = crate::zr_rt::Defers(::std::vec::Vec::new());
        __zr_tmp_25.0.push(::std::boxed::Box::new(move || unsafe {
            println!("pair dispose defer");
        }));
        println!("pair dispose");
    }
}

impl<T: ::std::clone::Clone + 'static> Reader<T> {
    fn __zr_call(&self, ok: bool) -> T {
        enum __zr_flow_26<Value, Exit0> {
            Value(Value),
            Exit0(Exit0),
        }
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_26<(), T> {
            __zr_flow_26::Value({
                let mut __zr_tmp_27 = crate::zr_rt::Defers(::std::vec::Vec::new());
                __zr_tmp_27.0.push(::std::boxed::Box::new(move || unsafe {
                    println!("call defer");
                }));
                return __zr_flow_26::Exit0({
                    '__zr_blk_28: {
                        if ok {
                            break '__zr_blk_28 (self.value).clone();
                        } else {
                            crate::zr_rt::fail(&("call").to_string(), None);
                        }
                    }
                });
            })
        })) {
            Ok(__zr_flow_26::Value(__zr_tmp_29)) => {
                unreachable!()
            },
            Ok(__zr_flow_26::Exit0(__zr_tmp_29)) => {
                return __zr_tmp_29;
            },
            Err(__zr_tmp_30) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_30.as_ref()) };
                let mut __zr_tmp_31 = crate::zr_rt::Defers(::std::vec::Vec::new());
                return (self.value).clone();
            },
        }
    }
}

impl Named for Tag {
    fn __zr_tmp_0(&self) -> ::std::boxed::Box<dyn Named> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_1(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_2(&self) -> &dyn Named { self }
    fn __zr_tmp_3(&mut self) -> &mut dyn Named { self }
    fn name(&self) -> String { Tag::name(self) }
}

impl Ready for Tag {
    fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn Ready> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_5(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_6(&self) -> &dyn Ready { self }
    fn __zr_tmp_7(&mut self) -> &mut dyn Ready { self }
    fn ready(&self) -> bool { Tag::ready(self) }
}

impl Duplicate for Tag {
    fn __zr_tmp_8(&self) -> ::std::boxed::Box<dyn Duplicate> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_9(&self) -> Self { ::std::clone::Clone::clone(self) }
    fn __zr_tmp_10(&self) -> &dyn Duplicate { self }
    fn __zr_tmp_11(&mut self) -> &mut dyn Duplicate { self }
    fn duplicate(&self) -> Tag { Tag::duplicate(self) }
}

impl<T: ::std::clone::Clone + 'static + ::std::fmt::Display> ::std::ops::Drop for Lease<T> {
    fn drop(&mut self) { self.__zr_dispose(); }
}

impl ::std::ops::Drop for Pair {
    fn drop(&mut self) { self.__zr_dispose2(); }
}

fn pick<T: ::std::clone::Clone + 'static>(x: &T, ok: bool) -> T {
    enum __zr_flow_32<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_32<(), T> {
        __zr_flow_32::Value({
            let mut __zr_tmp_33 = crate::zr_rt::Defers(::std::vec::Vec::new());
            __zr_tmp_33.0.push(::std::boxed::Box::new(move || unsafe {
                println!("pick defer");
            }));
            return __zr_flow_32::Exit0({
                '__zr_blk_34: {
                    if ok {
                        break '__zr_blk_34 (*x).clone();
                    } else {
                        crate::zr_rt::fail(&("pick").to_string(), None);
                    }
                }
            });
        })
    })) {
        Ok(__zr_flow_32::Value(__zr_tmp_35)) => {
            unreachable!()
        },
        Ok(__zr_flow_32::Exit0(__zr_tmp_35)) => {
            return __zr_tmp_35;
        },
        Err(__zr_tmp_36) => {
            let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_36.as_ref()) };
            let mut __zr_tmp_37 = crate::zr_rt::Defers(::std::vec::Vec::new());
            return (*x).clone();
        },
    }
}

fn render<T: ::std::clone::Clone + 'static + Named>(x: &T, ok: bool) -> String {
    enum __zr_flow_38<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_38<(), String> {
        __zr_flow_38::Value({
            return __zr_flow_38::Exit0({
                '__zr_blk_39: {
                    if ok {
                        break '__zr_blk_39 Named::name(x);
                    } else {
                        crate::zr_rt::fail(&("constraint").to_string(), None);
                    }
                }
            });
        })
    })) {
        Ok(__zr_flow_38::Value(__zr_tmp_40)) => {
            unreachable!()
        },
        Ok(__zr_flow_38::Exit0(__zr_tmp_40)) => {
            return __zr_tmp_40;
        },
        Err(__zr_tmp_41) => {
            let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_41.as_ref()) };
            return String::from("recuperado");
        },
    }
}

fn make(ok: bool) -> ::std::boxed::Box<dyn Named> {
    return {
        '__zr_blk_42: {
            if ok {
                break '__zr_blk_42 ::std::boxed::Box::new(Tag { text: String::from("interface") });
            } else {
                crate::zr_rt::fail(&("interface").to_string(), None);
            }
        }
    };
}

fn ready(ok: bool) -> ::std::boxed::Box<dyn Ready> {
    return {
        '__zr_blk_43: {
            if ok {
                break '__zr_blk_43 ::std::boxed::Box::new(Tag { text: String::from("ready") });
            } else {
                crate::zr_rt::fail(&("explicit").to_string(), None);
            }
        }
    };
}

fn fail<T: ::std::clone::Clone + 'static>() -> T {
    crate::zr_rt::fail(&("never interface").to_string(), None);
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let r#box: Box<Tag> = Box::<Tag> { value: Tag { text: String::from("box") } };
    let tag: Tag = r#box.get(false);
    println!("{}", tag.name());
    println!("{}", pick::<String>(&(("genérico").to_string()), false));
    println!("{}", render::<Tag>(&(tag), false));
    let named: ::std::boxed::Box<dyn Named> = make(true);
    println!("{}", Named::name(::std::convert::AsRef::<dyn Named>::as_ref(&named)));
    let status: ::std::boxed::Box<dyn Ready> = ready(true);
    println!("{}", Ready::ready(::std::convert::AsRef::<dyn Ready>::as_ref(&status)));
    let copy: Tag = tag.duplicate();
    println!("{}", copy.name());
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_45: {
                let missing: ::std::boxed::Box<dyn Named> = fail::<::std::boxed::Box<dyn Named>>();
                println!("{}", Named::name(::std::convert::AsRef::<dyn Named>::as_ref(&missing)));
            }
        })) {
            Ok(__zr_tmp_46) => {
                __zr_tmp_46
            },
            Err(__zr_tmp_47) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_47.as_ref()) };
                '__zr_blk_45: {
                    println!("{}", e);
                }
            },
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_49: {
                println!("{}", { let __zr_tmp_50: String = crate::zr_rt::fail(&("argumento").to_string(), None); __zr_tmp_50 });
            }
        })) {
            Ok(__zr_tmp_51) => {
                __zr_tmp_51
            },
            Err(__zr_tmp_52) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_52.as_ref()) };
                '__zr_blk_49: {
                    println!("{}", e);
                }
            },
        }
    };
    let reader: Reader<String> = Reader::<String> { value: String::from("protocolo") };
    println!("{}", reader.__zr_call(false));
    {
        '__zr_blk_53: {
            let mut __zr_tmp_54: Lease<String>;
            let mut __zr_tmp_55: Lease<String>;
            let mut __zr_tmp_56 = crate::zr_rt::Defers(::std::vec::Vec::new());
            __zr_tmp_54 = Lease::<String> { id: 1, value: String::from("uno") };
            __zr_tmp_55 = Lease::<String> { id: 2, value: String::from("dos") };
            __zr_tmp_56.0.push(::std::boxed::Box::new(move || unsafe {
                println!("defer A");
            }));
            __zr_tmp_56.0.push(::std::boxed::Box::new(move || unsafe {
                println!("defer B");
            }));
        }
    };
    {
        '__zr_blk_57: {
            let mut __zr_tmp_58 = crate::zr_rt::Defers(::std::vec::Vec::new());
            {
                '__zr_blk_59: {
                    let moved: Lease<String> = Lease::<String> { id: 5, value: String::from("cinco") };
                    let mut __zr_tmp_60 = moved;
                    __zr_tmp_58.0.push(::std::boxed::Box::new(move || unsafe {
                        println!("captura {}", __zr_tmp_60.value);
                    }));
                }
            };
            println!("antes de captura");
        }
    };
    {
        '__zr_blk_61: {
            let mut __zr_tmp_62: Pair;
            let mut __zr_tmp_63 = crate::zr_rt::Defers(::std::vec::Vec::new());
            __zr_tmp_62 = Pair { first: Lease::<String> { id: 6, value: String::from("seis") }, second: Lease::<String> { id: 7, value: String::from("siete") } };
            __zr_tmp_63.0.push(::std::boxed::Box::new(move || unsafe {
                println!("pair scope defer");
            }));
        }
    };
    {
        '__zr_blk_64: {
            let fourth: Lease<String> = Lease::<String> { id: 4, value: String::from("cuatro") };
        }
    };
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_66: {
                let mut __zr_tmp_67: Lease<String>;
                let mut __zr_tmp_68 = crate::zr_rt::Defers(::std::vec::Vec::new());
                __zr_tmp_67 = Lease::<String> { id: 3, value: String::from("tres") };
                __zr_tmp_68.0.push(::std::boxed::Box::new(move || unsafe {
                    println!("defer fallo");
                }));
                crate::zr_rt::fail(&("fallo").to_string(), None);
            }
        })) {
            Ok(__zr_tmp_69) => {
                __zr_tmp_69
            },
            Err(__zr_tmp_70) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_70.as_ref()) };
                '__zr_blk_66: {
                    let mut __zr_tmp_71 = crate::zr_rt::Defers(::std::vec::Vec::new());
                    println!("{}", e);
                }
            },
        }
    };
}
