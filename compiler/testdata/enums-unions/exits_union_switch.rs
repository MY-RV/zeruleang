#![forbid(unsafe_code)]
// Generado por zer desde exits_union_switch.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

pub(crate) trait ZrErrorTrait: 'static {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait>;
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait;
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait;
    fn __zr_report(&self) -> ::std::string::String { self.errmsg() }
    fn errmsg(&self) -> String;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn ZrErrorTrait> {
    fn clone(&self) -> Self { self.__zr_clone_error() }
}
impl ZrErrorTrait for ::std::boxed::Box<dyn ZrErrorTrait> {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait> { ZrErrorTrait::__zr_clone_error(&**self) }
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait { &**self }
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait { &mut **self }
    fn errmsg(&self) -> String { ZrErrorTrait::errmsg(&**self) }
}
pub(crate) type ZrError = ::std::boxed::Box<dyn ZrErrorTrait>;
#[derive(Clone)]
struct ZrBasicError(String);
impl ZrErrorTrait for ZrBasicError {
    fn __zr_clone_error(&self) -> ZrError { ::std::boxed::Box::new(self.clone()) }
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait { self }
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait { self }
    fn errmsg(&self) -> String { self.0.clone() }
}
impl ::std::convert::From<String> for ZrError {
    fn from(message: String) -> Self { ::std::boxed::Box::new(ZrBasicError(message)) }
}
impl ::std::fmt::Display for dyn ZrErrorTrait {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { f.write_str(&self.errmsg()) }
}
impl ::std::fmt::Debug for dyn ZrErrorTrait {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { ::std::fmt::Display::fmt(self, f) }
}

mod zr_rt {
    pub(super) struct Failure { pub message: ::std::string::String }
    pub(super) fn fail(message: &str) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string() })
    }
    #[derive(Clone)]
    struct ChainedError(super::ZrError, super::ZrError);
    impl super::ZrErrorTrait for ChainedError {
        fn __zr_clone_error(&self) -> super::ZrError { Box::new(self.clone()) }
        fn __zr_error_view(&self) -> &dyn super::ZrErrorTrait { self }
        fn __zr_error_view_mut(&mut self) -> &mut dyn super::ZrErrorTrait { self }
        fn errmsg(&self) -> String { self.0.errmsg() }
        fn __zr_report(&self) -> String { format!("{}\nfallo anterior: {}", self.0.as_ref().__zr_report(), self.1.as_ref().__zr_report()) }
    }
    pub(super) fn caught_error(payload: ::std::boxed::Box<dyn ::std::any::Any + Send>) -> super::ZrError {
        let payload = match payload.downcast::<FailureChain>() {
            Ok(chain) => return Box::new(ChainedError(caught_error(chain.latest), caught_error(chain.previous))),
            Err(payload) => payload,
        };
        super::ZrError::from(message(payload.as_ref()))
    }
    pub(super) fn run(main: fn()) {
        ::std::panic::set_hook(::std::boxed::Box::new(|_| {}));
        if let Err(error) = ::std::panic::catch_unwind(main) {
            eprintln!("limitación: {}", message(error.as_ref()));
            ::std::process::exit(1);
        }
    }
    pub(super) fn message(payload: &(dyn ::std::any::Any + Send)) -> ::std::string::String {
        if let Some(chain) = payload.downcast_ref::<FailureChain>() { return format!("{}\nfallo anterior: {}", message(chain.latest.as_ref()), message(chain.previous.as_ref())); }
        if let Some(e) = payload.downcast_ref::<Failure>() { return e.message.clone(); }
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
#[repr(u8)]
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
            _ => (None, Some(ZrError::from(String::from("key inválida para Priority")))),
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
        __zr_union_1::Case0(s) => {
            match p {
                Priority::High => {
                    break '__zr_blk_5 s.radius;
                },
                Priority::Low => {
                },
            }
            '__zr_blk_6: for i in 0..2 {
                if i == 1 {
                    break '__zr_blk_5 s.radius + 1;
                }
            }
            break '__zr_blk_5 0;
        },
        __zr_union_1::Case1(s) => {
            crate::zr_rt::fail(&("rectángulo").to_string());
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
            let mut e = crate::zr_rt::caught_error(__zr_tmp_8);
            return -1;
        },
    }
}

fn returnFunction(s: __zr_union_1) -> i32 {
    let value: i32 = ('__zr_blk_9: {
    match &(s) {
        __zr_union_1::Case0(s) => {
            return s.radius;
        },
        __zr_union_1::Case1(s) => {
            break '__zr_blk_9 0;
        },
    }
});
    return value + 10;
}

fn fail<T: ::std::clone::Clone + 'static>() -> T {
    crate::zr_rt::fail(&("genérico").to_string());
}

fn neverUnion(ok: bool) -> __zr_union_1 {
    return {
        '__zr_blk_10: {
            if ok {
                break '__zr_blk_10 __zr_union_1::Case0(Circle { radius: 7 });
            } else {
                crate::zr_rt::fail(&("unión").to_string());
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
                __zr_union_1::Case0(shape) => {
                    if shape.radius == 0 {
                        break '__zr_blk_11;
                    }
                    '__zr_blk_12: for j in 0..2 {
                        if j == 0 {
                            break '__zr_blk_12;
                        }
                        println!("no");
                    }
                    if shape.radius == 2 {
                        break 'outer;
                    }
                    println!("círculo {}", shape.radius);
                },
                __zr_union_1::Case1(shape) => {
                    continue 'outer;
                },
            }
        }
        println!("después {}", i);
    }
    let deferredShape: __zr_union_1 = shapeForDefer();
    let delayed: i32 = ({
    enum __zr_actions_14<P0> {
        Action0(P0),
    }
    let mut __zr_pending_15: ::std::vec::Vec<__zr_actions_14<(i32,)>> = ::std::vec::Vec::new();
    let __zr_once_20 = crate::zr_rt::Once;
    let mut __zr_result_21 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
        ::std::mem::drop(__zr_once_20);
        '__zr_blk_17: {
            match &(deferredShape) {
                __zr_union_1::Case0(deferredShape) => {
                    let radius: i32 = deferredShape.radius;
                    __zr_pending_15.push(__zr_actions_14::Action0((radius,)));
                    break '__zr_blk_17 deferredShape.radius;
                },
                __zr_union_1::Case1(deferredShape) => {
                    break '__zr_blk_17 deferredShape.width;
                },
            }
        }
    }));
    let __zr_failed_22 = __zr_result_21.is_err();
    let mut __zr_cleanup_result_23: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    while let ::std::option::Option::Some(__zr_action_24) = __zr_pending_15.pop() {
        match __zr_action_24 {
            __zr_actions_14::Action0((mut __zr_deferred_13,)) => {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_23, __zr_failed_22, || {
                    let mut __zr_deferred_13 = __zr_deferred_13;
                    println!("binding {}", __zr_deferred_13);
                });
            }
        }
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_25) = __zr_cleanup_result_23 { crate::zr_rt::cleanup_failed(&mut __zr_result_21, __zr_cleanup_failure_25); }
    match __zr_result_21 {
        Ok(__zr_tmp_18) => {
            __zr_tmp_18
        },
        Err(__zr_tmp_19) => {
            ::std::panic::resume_unwind(__zr_tmp_19)
        },
    }
});
    println!("{}", delayed);
    let (kind, err) = (match { match "circle" { "circle" => ::std::result::Result::Ok(__zr_union_2::Case0), "rect" => ::std::result::Result::Ok(__zr_union_2::Case1), _ => ::std::result::Result::Err(ZrError::from(String::from("valor inválido para unión"))) } } { ::std::result::Result::Ok(__zr_value_26) => (Some(__zr_value_26), None), ::std::result::Result::Err(__zr_error_27) => (None, Some(__zr_error_27)) });
    if !(err).is_some() {
        println!("{}", (kind).unwrap());
    }
    let shape: __zr_union_1 = neverUnion(true);
    match &(shape) {
        __zr_union_1::Case0(shape) => {
            println!("{}", shape.radius);
        },
        __zr_union_1::Case1(shape) => {
            println!("{}", shape.width);
        },
    }
    {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            '__zr_blk_29: {
                println!("{}", fail::<i32>());
            }
        })) {
            Ok(__zr_tmp_30) => {
                __zr_tmp_30
            },
            Err(__zr_tmp_31) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_31);
                '__zr_blk_29: {
                    println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
}
