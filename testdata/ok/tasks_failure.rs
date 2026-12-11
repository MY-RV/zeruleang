#![forbid(unsafe_code)]
// Generado por zer desde tasks_failure.zr. No editar.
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
    pub(super) fn catch_future<F: Future>(future: F) -> Catch<F> { Catch { future: Some(Box::pin(future)), origin: None } }
    impl<F: Future> Future for Catch<F> {
        type Output = Result<F::Output, Box<dyn ::std::any::Any + Send>>;
        fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
            let this = self.get_mut();
            // SAVE_ORIGIN
            let value = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| this.future.as_mut().unwrap().as_mut().poll(cx)));
            let value = match value {
                Ok(Poll::Pending) => Poll::Pending,
                Ok(Poll::Ready(v)) => match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| drop(this.future.take()))) {
                    Ok(()) => Poll::Ready(Ok(v)), Err(e) => Poll::Ready(Err(e)),
                },
                Err(e) => {
                    // SAVE_PANIC
                    let _ = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| drop(this.future.take())));
                    // RESTORE_PANIC
                    Poll::Ready(Err(e))
                }
            };
            // RESTORE_ORIGIN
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
    pub(super) fn any<T: 'static>(tasks: Vec<Task<T>>) -> Task<T> {
        for task in &tasks { task.state.lock().unwrap().observed = true; }
        spawn(move || async move {
            let winner = ::std::future::poll_fn(|cx| {
                let mut winner = None;
                let mut last_error = None;
                let mut pending = false;
                for (index, task) in tasks.iter().enumerate() {
                    let mut state = task.state.lock().unwrap();
                    match &state.value {
                        Some(Ok(_)) => if winner.map_or(true, |(_, order)| state.order < order) { winner = Some((index, state.order)); },
                        Some(Err(error)) => if last_error.as_ref().map_or(true, |(order, _)| state.order > *order) { last_error = Some((state.order, error.clone())); },
                        None => { pending = true; listen(&mut state, cx); }
                    }
                }
                if let Some((index, _)) = winner { Poll::Ready(Ok(index)) }
                else if pending { Poll::Pending }
                else { Poll::Ready(Err(last_error.map_or_else(|| "Async:any necesita al menos una tarea".to_owned(), |(_, error)| error))) }
            }).await;
            match winner {
                Ok(index) => tasks.into_iter().nth(index).unwrap().result().await,
                Err(error) => fail(&error, None),
            }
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
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(action)) {
            Err(error) if !original_failure => *result = Err(error),
            _ => {}
        }
    }
}

fn failLater() -> i32 {
    crate::zr_rt::fail(&("falló").to_string(), None);
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let failed: crate::zr_rt::Task<i32> = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_0: {
                let mut __zr_pending_3: ::std::option::Option<()> = ::std::option::Option::None;
                enum __zr_flow_4<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                let __zr_once_7 = crate::zr_rt::Once;
                let mut __zr_result_8 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_4<(), i32> {
                    ::std::mem::drop(__zr_once_7);
                    __zr_flow_4::Value({
                        __zr_pending_3 = ::std::option::Option::Some(());
                        return __zr_flow_4::Exit0(failLater());
                    })
                }));
                let __zr_failed_9 = __zr_result_8.is_err();
                let mut __zr_cleanup_result_10: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_3.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_10, __zr_failed_9, || {
                        println!("limpieza fallida");
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_11) = __zr_cleanup_result_10 { __zr_result_8 = ::std::result::Result::Err(__zr_cleanup_failure_11); }
                match __zr_result_8 {
                    Ok(__zr_flow_4::Value(__zr_tmp_5)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_4::Exit0(__zr_tmp_5)) => {
                        break '__zr_blk_0 __zr_tmp_5;
                    },
                    Err(__zr_tmp_6) => {
                        ::std::panic::resume_unwind(__zr_tmp_6)
                    },
                }
            }
        })
    };
    println!("{}", ((failed).wait().await).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", ((failed).wait().await).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    {
        match crate::zr_rt::catch_future(async {
            '__zr_blk_13: {
                println!("{}", (failed).result().await);
            }
        }).await {
            Ok(__zr_tmp_14) => {
                __zr_tmp_14
            },
            Err(__zr_tmp_15) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_15.as_ref()) };
                '__zr_blk_13: {
                    println!("propagado: {}", e);
                }
            },
        }
    };
    let recovered: crate::zr_rt::Task<i32> = {
        crate::zr_rt::thread(move || async move {
            match crate::zr_rt::catch_future(async {
                '__zr_blk_17: {
                    let mut __zr_pending_20: ::std::option::Option<()> = ::std::option::Option::None;
                    let __zr_once_24 = crate::zr_rt::Once;
                    let mut __zr_result_25 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        ::std::mem::drop(__zr_once_24);
                        __zr_pending_20 = ::std::option::Option::Some(());
                        crate::zr_rt::fail(&("cpu").to_string(), None);
                    }));
                    let __zr_failed_26 = __zr_result_25.is_err();
                    let mut __zr_cleanup_result_27: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                    if let ::std::option::Option::Some(()) = __zr_pending_20.take() {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_27, __zr_failed_26, || {
                            println!("limpieza hilo");
                        });
                    }
                    if let ::std::result::Result::Err(__zr_cleanup_failure_28) = __zr_cleanup_result_27 { __zr_result_25 = ::std::result::Result::Err(__zr_cleanup_failure_28); }
                    match __zr_result_25 {
                        Ok(__zr_tmp_22) => {
                            unreachable!()
                        },
                        Err(__zr_tmp_23) => {
                            ::std::panic::resume_unwind(__zr_tmp_23)
                        },
                    }
                }
            }).await {
                Ok(__zr_tmp_29) => {
                    __zr_tmp_29
                },
                Err(__zr_tmp_30) => {
                    let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_30.as_ref()) };
                    '__zr_blk_17: {
                        println!("rescatado: {}", e);
                        break '__zr_blk_17 9;
                    }
                },
            }
        })
    };
    println!("{}", (recovered).result().await);
    let joined: crate::zr_rt::Task<i32> = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_31: {
                let mut __zr_live_32: crate::zr_rt::Live<crate::zr_rt::Task<i32>> = crate::zr_rt::Live(::std::option::Option::None);
                let mut __zr_pending_35: ::std::option::Option<()> = ::std::option::Option::None;
                let mut __zr_scope_36 = crate::zr_rt::Scope::new((__zr_pending_35,), |__zr_state_37, __zr_original_failure_38| {
                    let mut __zr_cleanup_result_39: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                    if let ::std::option::Option::Some(()) = __zr_state_37.0.take() {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_39, __zr_original_failure_38, || {
                            println!("limpieza espera");
                        });
                    }
                    __zr_cleanup_result_39.err()
                });
                enum __zr_flow_40<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                let mut __zr_result_44 = crate::zr_rt::catch_future(async {
                    __zr_flow_40::<(), i32>::Value({
                        __zr_live_32.0 = ::std::option::Option::Some({
                            crate::zr_rt::spawn(move || async move {
                                '__zr_blk_41: {
                                    break '__zr_blk_41 8;
                                }
                            })
                        });
                        __zr_scope_36.state.0 = ::std::option::Option::Some(());
                        return __zr_flow_40::Exit0((__zr_live_32.0.take().unwrap()).result().await);
                    })
                }).await;
                let __zr_failed_45 = __zr_result_44.is_err();
                if let ::std::option::Option::Some(__zr_cleanup_failure_46) = __zr_scope_36.finish(__zr_failed_45) { __zr_result_44 = ::std::result::Result::Err(__zr_cleanup_failure_46); }
                match __zr_result_44 {
                    Ok(__zr_flow_40::Value(__zr_tmp_42)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_40::Exit0(__zr_tmp_42)) => {
                        break '__zr_blk_31 __zr_tmp_42;
                    },
                    Err(__zr_tmp_43) => {
                        ::std::panic::resume_unwind(__zr_tmp_43)
                    },
                }
            }
        })
    };
    println!("{}", (joined).result().await);
    let nested: crate::zr_rt::Task<i32> = {
        crate::zr_rt::thread(move || async move {
            '__zr_blk_47: {
                let local: crate::zr_rt::Task<i32> = {
                    crate::zr_rt::spawn(move || async move {
                        '__zr_blk_48: {
                            break '__zr_blk_48 5;
                        }
                    })
                };
                break '__zr_blk_47 (local).result().await;
            }
        })
    };
    println!("{}", (nested).result().await);
    let native: crate::zr_rt::Task<i32> = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_49: {
                let zero: i32 = 0;
                break '__zr_blk_49 1 / zero;
            }
        })
    };
    println!("{}", ((native).wait().await).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let good: crate::zr_rt::Task<i32> = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_50: {
                break '__zr_blk_50 2;
            }
        })
    };
    let bad: crate::zr_rt::Task<i32> = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_51: {
                crate::zr_rt::fail(&("all").to_string(), None);
            }
        })
    };
    let combined: crate::zr_rt::Task<Vec<i32>> = crate::zr_rt::all(vec![good, bad]);
    println!("{}", ((combined).wait().await).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let raceBad: crate::zr_rt::Task<i32> = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_52: {
                crate::zr_rt::fail(&("race").to_string(), None);
            }
        })
    };
    println!("{}", ((raceBad).wait().await).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let loser: crate::zr_rt::Task<i32> = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_53: {
                break '__zr_blk_53 7;
            }
        })
    };
    let racing: crate::zr_rt::Task<i32> = crate::zr_rt::race(vec![raceBad, loser]);
    println!("{}", ((racing).wait().await).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let array: Vec<crate::zr_rt::Task<i32>> = vec![];
    let empty: Vec<i32> = (crate::zr_rt::all(array)).result().await;
    println!("{}", ((empty).len()));
}
