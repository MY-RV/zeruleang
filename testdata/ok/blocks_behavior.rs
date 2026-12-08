#![forbid(unsafe_code)]
// Generado por zer desde blocks_behavior.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

#[derive(Clone, Debug)]
struct ZrError { msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

mod zr_rt {
    ::std::thread_local! {
        static CURRENT_ORIGIN: ::std::cell::Cell<Option<u64>> = const { ::std::cell::Cell::new(None) };
        static PANIC_ORIGIN: ::std::cell::Cell<Option<u64>> = const { ::std::cell::Cell::new(None) };
    }
    static NEXT_ORIGIN: ::std::sync::atomic::AtomicU64 = ::std::sync::atomic::AtomicU64::new(1);
    pub(super) fn origin() -> u64 { NEXT_ORIGIN.fetch_add(1, ::std::sync::atomic::Ordering::Relaxed) }
    pub(super) struct Origin(Option<u64>);
    impl Origin {
        pub(super) fn enter(origin: Option<u64>) -> Self { Self(CURRENT_ORIGIN.with(|c| c.replace(origin))) }
    }
    impl Drop for Origin {
        fn drop(&mut self) { CURRENT_ORIGIN.with(|c| c.set(self.0)); }
    }
    pub(super) fn is_origin(payload: &(dyn ::std::any::Any + Send), origin: u64) -> bool {
        if let Some(e) = payload.downcast_ref::<Failure>() { return e.origin == Some(origin); }
        PANIC_ORIGIN.with(|p| p.get()) == Some(origin)
    }
    pub(super) struct Failure { pub message: ::std::string::String, pub origin: Option<u64> }
    pub(super) fn fail(message: &str, origin: Option<u64>) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string(), origin })
    }
    pub(super) fn run(main: fn()) {
        ::std::panic::set_hook(::std::boxed::Box::new(|_| PANIC_ORIGIN.with(|p| p.set(CURRENT_ORIGIN.with(|c| c.get())))));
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
    use ::std::future::Future;
    use ::std::pin::Pin;
    use ::std::task::{Context, Poll, Waker};
    use ::std::sync::{Arc, Mutex};
    use ::std::sync::atomic::{AtomicUsize, AtomicU64, Ordering};
    static ACTIVE: AtomicUsize = AtomicUsize::new(0);
    static FINISHED: AtomicU64 = AtomicU64::new(1);
    struct State<T> {
        value: Option<Result<Option<T>, ::std::string::String>>,
        order: u64,
        observed: bool,
        handles: usize,
        wakers: Vec<Waker>,
    }
    pub(crate) struct Task<T> { state: Arc<Mutex<State<T>>> }
    impl<T> Clone for Task<T> {
        fn clone(&self) -> Self {
            self.state.lock().unwrap().handles += 1;
            Self { state: self.state.clone() }
        }
    }
    impl<T> Drop for Task<T> {
        fn drop(&mut self) {
            let mut s = self.state.lock().unwrap();
            s.handles -= 1;
            if s.handles == 0 && !s.observed {
                if let Some(Err(error)) = &s.value { eprintln!("tarea huérfana: {}", error); }
            }
        }
    }
    fn receipt<T>() -> Task<T> {
        ACTIVE.fetch_add(1, Ordering::SeqCst);
        Task { state: Arc::new(Mutex::new(State { value: None, order: 0, observed: false, handles: 1, wakers: Vec::new() })) }
    }
    fn complete<T>(state: Arc<Mutex<State<T>>>, value: Result<T, Box<dyn ::std::any::Any + Send>>) {
        let value = value.map(Some).map_err(|error| message(error.as_ref()));
        let wakers = {
            let mut s = state.lock().unwrap();
            if s.handles == 0 && !s.observed {
                if let Err(error) = &value { eprintln!("tarea huérfana: {}", error); }
            }
            s.order = FINISHED.fetch_add(1, Ordering::SeqCst);
            s.value = Some(value);
            ::std::mem::take(&mut s.wakers)
        };
        ACTIVE.fetch_sub(1, Ordering::SeqCst);
        for waker in wakers { waker.wake(); }
    }
    fn listen<T>(s: &mut State<T>, cx: &Context<'_>) {
        if !s.wakers.iter().any(|w| w.will_wake(cx.waker())) { s.wakers.push(cx.waker().clone()); }
    }
    impl<T> Task<T> {
        pub(crate) async fn wait(&self) -> Option<super::ZrError> {
            ::std::future::poll_fn(|cx| {
                let mut s = self.state.lock().unwrap();
                s.observed = true;
                match &s.value {
                    Some(Ok(_)) => Poll::Ready(None),
                    Some(Err(error)) => Poll::Ready(Some(super::ZrError { msg: error.clone() })),
                    None => { listen(&mut s, cx); Poll::Pending }
                }
            }).await
        }
        pub(crate) async fn result(self) -> T {
            if let Some(error) = self.wait().await { fail(&error.msg, None); }
            let value = {
                let mut s = self.state.lock().unwrap();
                match s.value.as_mut().unwrap() { Ok(value) => value.take(), Err(_) => unreachable!() }
            };
            value.unwrap_or_else(|| fail("el resultado de la tarea ya fue retirado", None))
        }
    }
    // Own the pinned future: catching each poll also catches cleanup during unwinding.
    pub(super) struct Catch<F> { future: Option<Pin<Box<F>>>, origin: Option<u64> }
    pub(super) fn catch_future<F: Future>(future: F) -> Catch<F> { Catch { future: Some(Box::pin(future)), origin: CURRENT_ORIGIN.with(|c| c.get()) } }
    impl<F: Future> Future for Catch<F> {
        type Output = Result<F::Output, Box<dyn ::std::any::Any + Send>>;
        fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
            let this = self.get_mut();
            let previous = CURRENT_ORIGIN.with(|c| c.replace(this.origin));
            let value = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| this.future.as_mut().unwrap().as_mut().poll(cx)));
            let value = match value {
                Ok(Poll::Pending) => Poll::Pending,
                Ok(Poll::Ready(v)) => match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| drop(this.future.take()))) {
                    Ok(()) => Poll::Ready(Ok(v)), Err(e) => Poll::Ready(Err(e)),
                },
                Err(e) => {
                    let original_panic = PANIC_ORIGIN.with(|p| p.get());
                    let _ = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| drop(this.future.take())));
                    PANIC_ORIGIN.with(|p| p.set(original_panic));
                    Poll::Ready(Err(e))
                }
            };
            this.origin = CURRENT_ORIGIN.with(|c| c.replace(previous));
            value
        }
    }
    pub(super) fn all<T: 'static>(tasks: Vec<Task<T>>) -> Task<Vec<T>> {
        for t in &tasks { t.state.lock().unwrap().observed = true; }
        spawn(move || async move {
            let failure = ::std::future::poll_fn(|cx| {
                let mut pending = false;
                let mut failure = None;
                for task in &tasks {
                    let mut s = task.state.lock().unwrap();
                    match &s.value {
                        Some(Err(error)) => {
                            if failure.as_ref().map_or(true, |(order, _)| s.order < *order) { failure = Some((s.order, error.clone())); }
                        }
                        Some(Ok(_)) => {},
                        None => { pending = true; listen(&mut s, cx); }
                    }
                }
                if failure.is_some() || !pending { Poll::Ready(failure) } else { Poll::Pending }
            }).await;
            if let Some((_, error)) = failure { fail(&error, None); }
            let mut values = Vec::with_capacity(tasks.len());
            for task in tasks { values.push(task.result().await); }
            values
        })
    }
    pub(super) fn race<T: 'static>(tasks: Vec<Task<T>>) -> Task<T> {
        for t in &tasks { t.state.lock().unwrap().observed = true; }
        spawn(move || async move {
            let winner = ::std::future::poll_fn(|cx| {
                let mut winner = None;
                for (index, task) in tasks.iter().enumerate() {
                    let mut s = task.state.lock().unwrap();
                    if s.value.is_some() {
                        if winner.map_or(true, |(_, order)| s.order < order) { winner = Some((index, s.order)); }
                    } else { listen(&mut s, cx); }
                }
                match winner { Some((index, _)) => Poll::Ready(index), None => Poll::Pending }
            }).await;
            tasks.into_iter().nth(winner).unwrap().result().await
        })
    }
    pub(super) fn spawn_future<T: 'static, F: Future<Output = T> + 'static>(future: F) -> Task<T> {
        spawn(move || future)
    }
    pub(super) fn spawn_fn<T: 'static, F: FnOnce() -> T + 'static>(body: F) -> Task<T> {
        spawn(move || async move { body() })
    }
    pub(super) fn thread_fn<T: Send + 'static, F: FnOnce() -> T + Send + 'static>(body: F) -> Task<T> {
        thread(move || async move { body() })
    }
    pub(super) fn thread<T, F, Fut>(body: F) -> Task<T>
    where T: Send + 'static, F: FnOnce() -> Fut + Send + 'static, Fut: Future<Output = T> {
        let task = receipt();
        let state = task.state.clone();
        ::std::thread::spawn(move || { complete(state, execute(catch_future(body()))); });
        task
    }
    pub(super) fn run_tasks<F: Future<Output = ()>>(main: F) {
        run(|| {});
        let result = execute(catch_future(main));
        while ACTIVE.load(Ordering::SeqCst) != 0 { ::std::thread::sleep(::std::time::Duration::from_millis(1)); }
        if let Err(error) = result {
            eprintln!("limitación: {}", message(error.as_ref()));
            ::std::process::exit(1);
        }
    }
    pub(super) fn spawn<T: 'static, F, Fut>(body: F) -> Task<T>
    where F: FnOnce() -> Fut + 'static, Fut: Future<Output = T> + 'static {
        let task = receipt();
        let state = task.state.clone();
        ::tokio::task::spawn_local(async move { complete(state, catch_future(body()).await); });
        task
    }
    fn execute<F: Future>(future: F) -> F::Output {
        let runtime = ::tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let local = ::tokio::task::LocalSet::new();
        let value = local.block_on(&runtime, future);
        runtime.block_on(local);
        value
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
        let origin = PANIC_ORIGIN.with(|p| p.get());
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(action)) {
            Err(error) if !original_failure => *result = Err(error),
            _ => { if original_failure || result.is_err() { PANIC_ORIGIN.with(|p| p.set(origin)); } }
        }
    }
}

fn double(n: i8) -> i8 {
    let __zr_origin_8 = crate::zr_rt::Origin::enter(None);
    return n * 2i8;
}

fn __zr_checked_0(n: i8, __zr_origin_param_1: u64) -> i8 {
    let __zr_origin_9 = crate::zr_rt::Origin::enter(Some(__zr_origin_param_1));
    return n * 2i8;
}

fn indirect(n: i8) -> i8 {
    let __zr_origin_10 = crate::zr_rt::Origin::enter(None);
    return double(n);
}

fn __zr_checked_2(n: i8, __zr_origin_param_3: u64) -> i8 {
    let __zr_origin_11 = crate::zr_rt::Origin::enter(Some(__zr_origin_param_3));
    return double(n);
}

fn one() -> i32 {
    let __zr_origin_12 = crate::zr_rt::Origin::enter(None);
    return 1;
}

fn __zr_checked_4(__zr_origin_param_5: u64) -> i32 {
    let __zr_origin_13 = crate::zr_rt::Origin::enter(Some(__zr_origin_param_5));
    return 1;
}

fn quiet() {
    let __zr_origin_14 = crate::zr_rt::Origin::enter(None);
}

fn __zr_checked_6(__zr_origin_param_7: u64) {
    let __zr_origin_15 = crate::zr_rt::Origin::enter(Some(__zr_origin_param_7));
}

fn pair() -> (Option<i32>, Option<ZrError>) {
    let __zr_origin_16 = crate::zr_rt::Origin::enter(None);
    return (Some(2), None);
}

fn fallback() -> String {
    let __zr_origin_17 = crate::zr_rt::Origin::enter(None);
    println!("fallback");
    return String::from("other");
}

fn close() {
    let __zr_origin_18 = crate::zr_rt::Origin::enter(None);
    println!("closed");
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let __zr_origin_19 = crate::zr_rt::Origin::enter(None);
    let withDefer: i32 = {
        '__zr_blk_20: {
            let mut __zr_pending_25: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
            enum __zr_flow_26<Value, Exit0> {
                Value(Value),
                Exit0(Exit0),
            }
            let __zr_once_29 = crate::zr_rt::Once;
            let mut __zr_result_30 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_26<(), i32> {
                ::std::mem::drop(__zr_once_29);
                __zr_flow_26::Value({
                    let __zr_defer_origin_21 = None;
                    __zr_pending_25 = ::std::option::Option::Some((__zr_defer_origin_21,));
                    return __zr_flow_26::Exit0(2);
                })
            }));
            let __zr_failed_31 = __zr_result_30.is_err();
            let mut __zr_cleanup_result_32: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some((mut __zr_deferred_22,)) = __zr_pending_25.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_32, __zr_failed_31, || {
                    let mut __zr_deferred_22 = __zr_deferred_22;
                    let __zr_origin_33 = crate::zr_rt::Origin::enter(__zr_deferred_22);
                    {
                        {
                            crate::zr_rt::spawn(move || async move {
                                match crate::zr_rt::catch_future(async {
                                    '__zr_blk_35: {
                                        break '__zr_blk_35 one();
                                    }
                                }).await {
                                    Ok(__zr_tmp_36) => {
                                        __zr_tmp_36
                                    },
                                    Err(__zr_tmp_37) => {
                                        let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_37.as_ref()) };
                                        '__zr_blk_35: {
                                            break '__zr_blk_35 1;
                                        }
                                    },
                                }
                            })
                        }
                    };
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_38) = __zr_cleanup_result_32 { __zr_result_30 = ::std::result::Result::Err(__zr_cleanup_failure_38); }
            match __zr_result_30 {
                Ok(__zr_flow_26::Value(__zr_tmp_27)) => {
                    unreachable!()
                },
                Ok(__zr_flow_26::Exit0(__zr_tmp_27)) => {
                    break '__zr_blk_20 __zr_tmp_27;
                },
                Err(__zr_tmp_28) => {
                    ::std::panic::resume_unwind(__zr_tmp_28)
                },
            }
        }
    };
    println!("{}", withDefer);
    let (partial, partialErr) = {
        let __zr_origin_39 = crate::zr_rt::origin();
        match crate::zr_rt::catch_future(async {
            let __zr_origin_41 = crate::zr_rt::Origin::enter(Some(__zr_origin_39));
            match crate::zr_rt::catch_future(async {
                '__zr_blk_43: {
                    break '__zr_blk_43 Some(__zr_checked_0(100i8, __zr_origin_39));
                    break '__zr_blk_43 None;
                }
            }).await {
                Ok(__zr_tmp_44) => {
                    __zr_tmp_44
                },
                Err(__zr_tmp_45) => {
                    let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_45.as_ref()) };
                    '__zr_blk_43: {
                        break '__zr_blk_43 None;
                    }
                },
            }
        }).await {
            Ok(__zr_tmp_46) => {
                (__zr_tmp_46, None)
            },
            Err(__zr_tmp_47) => {
                if !crate::zr_rt::is_origin(__zr_tmp_47.as_ref(), __zr_origin_39) { ::std::panic::resume_unwind(__zr_tmp_47); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_47.as_ref()) }))
            },
        }
    };
    println!("{} {}", (partial).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (partialErr).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (quietValue, quietErr) = {
        let __zr_origin_48 = crate::zr_rt::origin();
        match crate::zr_rt::catch_future(async {
            let __zr_origin_50 = crate::zr_rt::Origin::enter(Some(__zr_origin_48));
            '__zr_blk_51: {
                __zr_checked_6(__zr_origin_48);
                break '__zr_blk_51 None::<()>;
            }
        }).await {
            Ok(__zr_tmp_52) => {
                (__zr_tmp_52, None)
            },
            Err(__zr_tmp_53) => {
                if !crate::zr_rt::is_origin(__zr_tmp_53.as_ref(), __zr_origin_48) { ::std::panic::resume_unwind(__zr_tmp_53); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_53.as_ref()) }))
            },
        }
    };
    println!("{}", (quietErr).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (n, e) = {
        let __zr_origin_54 = crate::zr_rt::origin();
        match crate::zr_rt::catch_future(async {
            let __zr_origin_56 = crate::zr_rt::Origin::enter(Some(__zr_origin_54));
            '__zr_blk_57: {
                break '__zr_blk_57 __zr_checked_0(100i8, __zr_origin_54);
            }
        }).await {
            Ok(__zr_tmp_58) => {
                (Some(__zr_tmp_58), None)
            },
            Err(__zr_tmp_59) => {
                if !crate::zr_rt::is_origin(__zr_tmp_59.as_ref(), __zr_origin_54) { ::std::panic::resume_unwind(__zr_tmp_59); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_59.as_ref()) }))
            },
        }
    };
    println!("{} {}", (n).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (e).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    {
        match crate::zr_rt::catch_future(async {
            '__zr_blk_61: {
                let (a, b) = {
                    let __zr_origin_62 = crate::zr_rt::origin();
                    match crate::zr_rt::catch_future(async {
                        let __zr_origin_64 = crate::zr_rt::Origin::enter(Some(__zr_origin_62));
                        '__zr_blk_65: {
                            break '__zr_blk_65 double(100i8);
                        }
                    }).await {
                        Ok(__zr_tmp_66) => {
                            (Some(__zr_tmp_66), None)
                        },
                        Err(__zr_tmp_67) => {
                            if !crate::zr_rt::is_origin(__zr_tmp_67.as_ref(), __zr_origin_62) { ::std::panic::resume_unwind(__zr_tmp_67); }
                            (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_67.as_ref()) }))
                        },
                    }
                };
                println!("{}", (a).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
                println!("{}", (b).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
            }
        }).await {
            Ok(__zr_tmp_68) => {
                __zr_tmp_68
            },
            Err(__zr_tmp_69) => {
                let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_69.as_ref()) };
                '__zr_blk_61: {
                    println!("expression escaped");
                }
            },
        }
    };
    {
        match crate::zr_rt::catch_future(async {
            '__zr_blk_71: {
                let (a, b) = {
                    let __zr_origin_72 = crate::zr_rt::origin();
                    match crate::zr_rt::catch_future(async {
                        let __zr_origin_74 = crate::zr_rt::Origin::enter(Some(__zr_origin_72));
                        '__zr_blk_75: {
                            break '__zr_blk_75 __zr_checked_2(100i8, __zr_origin_72);
                        }
                    }).await {
                        Ok(__zr_tmp_76) => {
                            (Some(__zr_tmp_76), None)
                        },
                        Err(__zr_tmp_77) => {
                            if !crate::zr_rt::is_origin(__zr_tmp_77.as_ref(), __zr_origin_72) { ::std::panic::resume_unwind(__zr_tmp_77); }
                            (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_77.as_ref()) }))
                        },
                    }
                };
                println!("{}", (a).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
                println!("{}", (b).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
            }
        }).await {
            Ok(__zr_tmp_78) => {
                __zr_tmp_78
            },
            Err(__zr_tmp_79) => {
                let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_79.as_ref()) };
                '__zr_blk_71: {
                    println!("callee escaped");
                }
            },
        }
    };
    let (rescued, re) = {
        let __zr_origin_80 = crate::zr_rt::origin();
        match crate::zr_rt::catch_future(async {
            let __zr_origin_82 = crate::zr_rt::Origin::enter(Some(__zr_origin_80));
            match crate::zr_rt::catch_future(async {
                '__zr_blk_84: {
                    break '__zr_blk_84 __zr_checked_0(100i8, __zr_origin_80);
                }
            }).await {
                Ok(__zr_tmp_85) => {
                    __zr_tmp_85
                },
                Err(__zr_tmp_86) => {
                    let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_86.as_ref()) };
                    '__zr_blk_84: {
                        break '__zr_blk_84 8i8;
                    }
                },
            }
        }).await {
            Ok(__zr_tmp_87) => {
                (Some(__zr_tmp_87), None)
            },
            Err(__zr_tmp_88) => {
                if !crate::zr_rt::is_origin(__zr_tmp_88.as_ref(), __zr_origin_80) { ::std::panic::resume_unwind(__zr_tmp_88); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_88.as_ref()) }))
            },
        }
    };
    println!("{} {}", (rescued).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (re).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (v, ve) = {
        let __zr_origin_89 = crate::zr_rt::origin();
        match crate::zr_rt::catch_future(async {
            let __zr_origin_91 = crate::zr_rt::Origin::enter(Some(__zr_origin_89));
            '__zr_blk_92: {
                break '__zr_blk_92 Some(__zr_checked_4(__zr_origin_89));
            }
        }).await {
            Ok(__zr_tmp_93) => {
                (__zr_tmp_93, None)
            },
            Err(__zr_tmp_94) => {
                if !crate::zr_rt::is_origin(__zr_tmp_94.as_ref(), __zr_origin_89) { ::std::panic::resume_unwind(__zr_tmp_94); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_94.as_ref()) }))
            },
        }
    };
    println!("{} {}", (v).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (ve).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let t: crate::zr_rt::Task<Option<i32>> = {
        {
            crate::zr_rt::spawn(move || async move {
                return Some(one());
            })
        }
    };
    println!("{}", ((t).result().await).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (p, pe) = pair();
    if !(pe).is_some() {
        println!("{}", (p).unwrap() + 1);
    }
    let present: Option<String> = Some(String::from("first"));
    let absent: Option<String> = None;
    println!("{}", (match present { Some(__zr_tmp_95) => __zr_tmp_95, None => fallback() }));
    println!("{}", (match (*(&absent)).clone() { Some(__zr_tmp_96) => __zr_tmp_96, None => fallback() }));
    let maybe: Option<String> = None;
    println!("{}", ((match absent { Some(__zr_tmp_97) => Some(__zr_tmp_97), None => maybe })).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    {
        '__zr_blk_98: {
            let mut __zr_pending_103: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
            let __zr_once_107 = crate::zr_rt::Once;
            let mut __zr_result_108 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_107);
                let __zr_defer_origin_99 = None;
                __zr_pending_103 = ::std::option::Option::Some((__zr_defer_origin_99,));
                println!("before");
            }));
            let __zr_failed_109 = __zr_result_108.is_err();
            let mut __zr_cleanup_result_110: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some((mut __zr_deferred_100,)) = __zr_pending_103.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_110, __zr_failed_109, || {
                    let mut __zr_deferred_100 = __zr_deferred_100;
                    let __zr_origin_111 = crate::zr_rt::Origin::enter(__zr_deferred_100);
                    close();
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_112) = __zr_cleanup_result_110 { __zr_result_108 = ::std::result::Result::Err(__zr_cleanup_failure_112); }
            match __zr_result_108 {
                Ok(__zr_tmp_105) => {
                    __zr_tmp_105
                },
                Err(__zr_tmp_106) => {
                    ::std::panic::resume_unwind(__zr_tmp_106)
                },
            }
        }
    };
    {
        '__zr_blk_113: {
            let mut __zr_pending_118: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
            let __zr_once_122 = crate::zr_rt::Once;
            let mut __zr_result_123 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_122);
                let __zr_defer_origin_114 = None;
                __zr_pending_118 = ::std::option::Option::Some((__zr_defer_origin_114,));
                println!("before async");
            }));
            let __zr_failed_124 = __zr_result_123.is_err();
            let mut __zr_cleanup_result_125: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some((mut __zr_deferred_115,)) = __zr_pending_118.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_125, __zr_failed_124, || {
                    let mut __zr_deferred_115 = __zr_deferred_115;
                    let __zr_origin_126 = crate::zr_rt::Origin::enter(__zr_deferred_115);
                    {
                        crate::zr_rt::spawn_fn(close)
                    };
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_127) = __zr_cleanup_result_125 { __zr_result_123 = ::std::result::Result::Err(__zr_cleanup_failure_127); }
            match __zr_result_123 {
                Ok(__zr_tmp_120) => {
                    __zr_tmp_120
                },
                Err(__zr_tmp_121) => {
                    ::std::panic::resume_unwind(__zr_tmp_121)
                },
            }
        }
    };
    let nested: crate::zr_rt::Task<()> = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_128: {
                let mut __zr_pending_133: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                let __zr_once_137 = crate::zr_rt::Once;
                let mut __zr_result_138 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    ::std::mem::drop(__zr_once_137);
                    let __zr_defer_origin_129 = None;
                    __zr_pending_133 = ::std::option::Option::Some((__zr_defer_origin_129,));
                }));
                let __zr_failed_139 = __zr_result_138.is_err();
                let mut __zr_cleanup_result_140: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some((mut __zr_deferred_130,)) = __zr_pending_133.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_140, __zr_failed_139, || {
                        let mut __zr_deferred_130 = __zr_deferred_130;
                        let __zr_origin_141 = crate::zr_rt::Origin::enter(__zr_deferred_130);
                        close();
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_142) = __zr_cleanup_result_140 { __zr_result_138 = ::std::result::Result::Err(__zr_cleanup_failure_142); }
                match __zr_result_138 {
                    Ok(__zr_tmp_135) => {
                        __zr_tmp_135
                    },
                    Err(__zr_tmp_136) => {
                        ::std::panic::resume_unwind(__zr_tmp_136)
                    },
                }
            }
        })
    };
    (nested).wait().await;
    let a: crate::zr_rt::Task<i32> = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_143: {
                break '__zr_blk_143 one();
            }
        })
    };
    println!("{}", (a).result().await);
    let b: crate::zr_rt::Task<i32> = {
        crate::zr_rt::thread(move || async move {
            '__zr_blk_144: {
                break '__zr_blk_144 one();
            }
        })
    };
    println!("{}", (b).result().await);
    let chain: crate::zr_rt::Task<i32> = {
        crate::zr_rt::thread(move || async move {
            '__zr_blk_145: {
                '__zr_blk_146: loop {
                    {
                        let __zr_origin_147 = crate::zr_rt::origin();
                        enum __zr_flow_148<Value, Exit0> {
                            Value(Value),
                            Exit0(Exit0),
                        }
                        match crate::zr_rt::catch_future(async {
                            __zr_flow_148::<(), i32>::Value({
                                let __zr_origin_149 = crate::zr_rt::Origin::enter(Some(__zr_origin_147));
                                '__zr_blk_150: {
                                    return __zr_flow_148::Exit0(8);
                                }
                            })
                        }).await {
                            Ok(__zr_flow_148::Value(__zr_tmp_151)) => {
                                (Some(__zr_tmp_151), None)
                            },
                            Ok(__zr_flow_148::Exit0(__zr_tmp_151)) => {
                                break '__zr_blk_145 __zr_tmp_151;
                            },
                            Err(__zr_tmp_152) => {
                                if !crate::zr_rt::is_origin(__zr_tmp_152.as_ref(), __zr_origin_147) { ::std::panic::resume_unwind(__zr_tmp_152); }
                                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_152.as_ref()) }))
                            },
                        }
                    };
                }
            }
        })
    };
    println!("{}", (chain).result().await);
}
