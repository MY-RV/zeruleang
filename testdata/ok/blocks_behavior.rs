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
    ::std::thread_local! { static ARROW_ORIGIN: ::std::cell::Cell<Option<u64>> = const { ::std::cell::Cell::new(None) }; }
    pub(super) fn arrow_origin() -> Option<u64> { ARROW_ORIGIN.with(|c| c.take()) }
    pub(super) fn checked_arrow<T>(origin: u64, call: impl FnOnce() -> T) -> T {
        struct Restore(Option<u64>); impl Drop for Restore { fn drop(&mut self) { ARROW_ORIGIN.with(|c| c.set(self.0)); } }
        let _restore = Restore(ARROW_ORIGIN.with(|c| c.replace(Some(origin)))); call()
    }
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
        let origin = PANIC_ORIGIN.with(|p| p.get());
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(action)) {
            Err(error) if !original_failure => *result = Err(error),
            _ => { if original_failure || result.is_err() { PANIC_ORIGIN.with(|p| p.set(origin)); } }
        }
    }
}

fn double(n: i8) -> i8 {
    let __zr_call_origin_8 = crate::zr_rt::arrow_origin();
    let __zr_origin_9 = crate::zr_rt::Origin::enter(__zr_call_origin_8);
    return n * 2i8;
}

fn __zr_checked_0(n: i8, __zr_origin_param_1: u64) -> i8 {
    let __zr_call_origin_10 = Some(__zr_origin_param_1);
    let __zr_origin_11 = crate::zr_rt::Origin::enter(__zr_call_origin_10);
    return n * 2i8;
}

fn indirect(n: i8) -> i8 {
    let __zr_call_origin_12 = crate::zr_rt::arrow_origin();
    let __zr_origin_13 = crate::zr_rt::Origin::enter(__zr_call_origin_12);
    return double(n);
}

fn __zr_checked_2(n: i8, __zr_origin_param_3: u64) -> i8 {
    let __zr_call_origin_14 = Some(__zr_origin_param_3);
    let __zr_origin_15 = crate::zr_rt::Origin::enter(__zr_call_origin_14);
    return double(n);
}

fn one() -> i32 {
    let __zr_call_origin_16 = crate::zr_rt::arrow_origin();
    let __zr_origin_17 = crate::zr_rt::Origin::enter(__zr_call_origin_16);
    return 1;
}

fn __zr_checked_4(__zr_origin_param_5: u64) -> i32 {
    let __zr_call_origin_18 = Some(__zr_origin_param_5);
    let __zr_origin_19 = crate::zr_rt::Origin::enter(__zr_call_origin_18);
    return 1;
}

fn quiet() {
    let __zr_call_origin_20 = crate::zr_rt::arrow_origin();
    let __zr_origin_21 = crate::zr_rt::Origin::enter(__zr_call_origin_20);
}

fn __zr_checked_6(__zr_origin_param_7: u64) {
    let __zr_call_origin_22 = Some(__zr_origin_param_7);
    let __zr_origin_23 = crate::zr_rt::Origin::enter(__zr_call_origin_22);
}

fn pair() -> (Option<i32>, Option<ZrError>) {
    let __zr_call_origin_24 = crate::zr_rt::arrow_origin();
    let __zr_origin_25 = crate::zr_rt::Origin::enter(__zr_call_origin_24);
    return (Some(2), None);
}

fn fallback() -> String {
    let __zr_call_origin_26 = crate::zr_rt::arrow_origin();
    let __zr_origin_27 = crate::zr_rt::Origin::enter(__zr_call_origin_26);
    println!("fallback");
    return String::from("other");
}

fn close() {
    let __zr_call_origin_28 = crate::zr_rt::arrow_origin();
    let __zr_origin_29 = crate::zr_rt::Origin::enter(__zr_call_origin_28);
    println!("closed");
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let __zr_call_origin_30 = crate::zr_rt::arrow_origin();
    let __zr_origin_31 = crate::zr_rt::Origin::enter(__zr_call_origin_30);
    let withDefer: i32 = {
        '__zr_blk_32: {
            let mut __zr_pending_37: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
            enum __zr_flow_38<Value, Exit0> {
                Value(Value),
                Exit0(Exit0),
            }
            let __zr_once_41 = crate::zr_rt::Once;
            let mut __zr_result_42 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_38<(), i32> {
                ::std::mem::drop(__zr_once_41);
                __zr_flow_38::Value({
                    let __zr_defer_origin_33 = __zr_call_origin_30;
                    __zr_pending_37 = ::std::option::Option::Some((__zr_defer_origin_33,));
                    return __zr_flow_38::Exit0(2);
                })
            }));
            let __zr_failed_43 = __zr_result_42.is_err();
            let mut __zr_cleanup_result_44: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some((mut __zr_deferred_34,)) = __zr_pending_37.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_44, __zr_failed_43, || {
                    let mut __zr_deferred_34 = __zr_deferred_34;
                    let __zr_origin_45 = crate::zr_rt::Origin::enter(__zr_deferred_34);
                    {
                        {
                            crate::zr_rt::spawn(move || async move {
                                match crate::zr_rt::catch_future(async {
                                    '__zr_blk_47: {
                                        break '__zr_blk_47 one();
                                    }
                                }).await {
                                    Ok(__zr_tmp_48) => {
                                        __zr_tmp_48
                                    },
                                    Err(__zr_tmp_49) => {
                                        let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_49.as_ref()) };
                                        '__zr_blk_47: {
                                            break '__zr_blk_47 1;
                                        }
                                    },
                                }
                            })
                        }
                    };
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_50) = __zr_cleanup_result_44 { __zr_result_42 = ::std::result::Result::Err(__zr_cleanup_failure_50); }
            match __zr_result_42 {
                Ok(__zr_flow_38::Value(__zr_tmp_39)) => {
                    unreachable!()
                },
                Ok(__zr_flow_38::Exit0(__zr_tmp_39)) => {
                    break '__zr_blk_32 __zr_tmp_39;
                },
                Err(__zr_tmp_40) => {
                    ::std::panic::resume_unwind(__zr_tmp_40)
                },
            }
        }
    };
    println!("{}", withDefer);
    let (partial, partialErr) = {
        let __zr_origin_51 = crate::zr_rt::origin();
        match crate::zr_rt::catch_future(async {
            let __zr_origin_53 = crate::zr_rt::Origin::enter(Some(__zr_origin_51));
            match crate::zr_rt::catch_future(async {
                '__zr_blk_55: {
                    break '__zr_blk_55 Some(__zr_checked_0(100i8, __zr_origin_51));
                    break '__zr_blk_55 None;
                }
            }).await {
                Ok(__zr_tmp_56) => {
                    __zr_tmp_56
                },
                Err(__zr_tmp_57) => {
                    let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_57.as_ref()) };
                    '__zr_blk_55: {
                        break '__zr_blk_55 None;
                    }
                },
            }
        }).await {
            Ok(__zr_tmp_58) => {
                (__zr_tmp_58, None)
            },
            Err(__zr_tmp_59) => {
                if !crate::zr_rt::is_origin(__zr_tmp_59.as_ref(), __zr_origin_51) { ::std::panic::resume_unwind(__zr_tmp_59); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_59.as_ref()) }))
            },
        }
    };
    println!("{} {}", (partial).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (partialErr).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (quietValue, quietErr) = {
        let __zr_origin_60 = crate::zr_rt::origin();
        match crate::zr_rt::catch_future(async {
            let __zr_origin_62 = crate::zr_rt::Origin::enter(Some(__zr_origin_60));
            '__zr_blk_63: {
                __zr_checked_6(__zr_origin_60);
                break '__zr_blk_63 None::<()>;
            }
        }).await {
            Ok(__zr_tmp_64) => {
                (__zr_tmp_64, None)
            },
            Err(__zr_tmp_65) => {
                if !crate::zr_rt::is_origin(__zr_tmp_65.as_ref(), __zr_origin_60) { ::std::panic::resume_unwind(__zr_tmp_65); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_65.as_ref()) }))
            },
        }
    };
    println!("{}", (quietErr).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (n, e) = {
        let __zr_origin_66 = crate::zr_rt::origin();
        match crate::zr_rt::catch_future(async {
            let __zr_origin_68 = crate::zr_rt::Origin::enter(Some(__zr_origin_66));
            '__zr_blk_69: {
                break '__zr_blk_69 __zr_checked_0(100i8, __zr_origin_66);
            }
        }).await {
            Ok(__zr_tmp_70) => {
                (Some(__zr_tmp_70), None)
            },
            Err(__zr_tmp_71) => {
                if !crate::zr_rt::is_origin(__zr_tmp_71.as_ref(), __zr_origin_66) { ::std::panic::resume_unwind(__zr_tmp_71); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_71.as_ref()) }))
            },
        }
    };
    println!("{} {}", (n).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (e).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    {
        match crate::zr_rt::catch_future(async {
            '__zr_blk_73: {
                let (a, b) = {
                    let __zr_origin_74 = crate::zr_rt::origin();
                    match crate::zr_rt::catch_future(async {
                        let __zr_origin_76 = crate::zr_rt::Origin::enter(Some(__zr_origin_74));
                        '__zr_blk_77: {
                            break '__zr_blk_77 double(100i8);
                        }
                    }).await {
                        Ok(__zr_tmp_78) => {
                            (Some(__zr_tmp_78), None)
                        },
                        Err(__zr_tmp_79) => {
                            if !crate::zr_rt::is_origin(__zr_tmp_79.as_ref(), __zr_origin_74) { ::std::panic::resume_unwind(__zr_tmp_79); }
                            (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_79.as_ref()) }))
                        },
                    }
                };
                println!("{}", (a).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
                println!("{}", (b).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
            }
        }).await {
            Ok(__zr_tmp_80) => {
                __zr_tmp_80
            },
            Err(__zr_tmp_81) => {
                let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_81.as_ref()) };
                '__zr_blk_73: {
                    println!("expression escaped");
                }
            },
        }
    };
    {
        match crate::zr_rt::catch_future(async {
            '__zr_blk_83: {
                let (a, b) = {
                    let __zr_origin_84 = crate::zr_rt::origin();
                    match crate::zr_rt::catch_future(async {
                        let __zr_origin_86 = crate::zr_rt::Origin::enter(Some(__zr_origin_84));
                        '__zr_blk_87: {
                            break '__zr_blk_87 __zr_checked_2(100i8, __zr_origin_84);
                        }
                    }).await {
                        Ok(__zr_tmp_88) => {
                            (Some(__zr_tmp_88), None)
                        },
                        Err(__zr_tmp_89) => {
                            if !crate::zr_rt::is_origin(__zr_tmp_89.as_ref(), __zr_origin_84) { ::std::panic::resume_unwind(__zr_tmp_89); }
                            (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_89.as_ref()) }))
                        },
                    }
                };
                println!("{}", (a).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
                println!("{}", (b).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
            }
        }).await {
            Ok(__zr_tmp_90) => {
                __zr_tmp_90
            },
            Err(__zr_tmp_91) => {
                let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_91.as_ref()) };
                '__zr_blk_83: {
                    println!("callee escaped");
                }
            },
        }
    };
    let (rescued, re) = {
        let __zr_origin_92 = crate::zr_rt::origin();
        match crate::zr_rt::catch_future(async {
            let __zr_origin_94 = crate::zr_rt::Origin::enter(Some(__zr_origin_92));
            match crate::zr_rt::catch_future(async {
                '__zr_blk_96: {
                    break '__zr_blk_96 __zr_checked_0(100i8, __zr_origin_92);
                }
            }).await {
                Ok(__zr_tmp_97) => {
                    __zr_tmp_97
                },
                Err(__zr_tmp_98) => {
                    let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_98.as_ref()) };
                    '__zr_blk_96: {
                        break '__zr_blk_96 8i8;
                    }
                },
            }
        }).await {
            Ok(__zr_tmp_99) => {
                (Some(__zr_tmp_99), None)
            },
            Err(__zr_tmp_100) => {
                if !crate::zr_rt::is_origin(__zr_tmp_100.as_ref(), __zr_origin_92) { ::std::panic::resume_unwind(__zr_tmp_100); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_100.as_ref()) }))
            },
        }
    };
    println!("{} {}", (rescued).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (re).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (v, ve) = {
        let __zr_origin_101 = crate::zr_rt::origin();
        match crate::zr_rt::catch_future(async {
            let __zr_origin_103 = crate::zr_rt::Origin::enter(Some(__zr_origin_101));
            '__zr_blk_104: {
                break '__zr_blk_104 Some(__zr_checked_4(__zr_origin_101));
            }
        }).await {
            Ok(__zr_tmp_105) => {
                (__zr_tmp_105, None)
            },
            Err(__zr_tmp_106) => {
                if !crate::zr_rt::is_origin(__zr_tmp_106.as_ref(), __zr_origin_101) { ::std::panic::resume_unwind(__zr_tmp_106); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_106.as_ref()) }))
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
    println!("{}", (match present { Some(__zr_tmp_107) => __zr_tmp_107, None => fallback() }));
    println!("{}", (match (*(&absent)).clone() { Some(__zr_tmp_108) => __zr_tmp_108, None => fallback() }));
    let maybe: Option<String> = None;
    println!("{}", ((match absent { Some(__zr_tmp_109) => Some(__zr_tmp_109), None => maybe })).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    {
        '__zr_blk_110: {
            let mut __zr_pending_115: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
            let __zr_once_119 = crate::zr_rt::Once;
            let mut __zr_result_120 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_119);
                let __zr_defer_origin_111 = __zr_call_origin_30;
                __zr_pending_115 = ::std::option::Option::Some((__zr_defer_origin_111,));
                println!("before");
            }));
            let __zr_failed_121 = __zr_result_120.is_err();
            let mut __zr_cleanup_result_122: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some((mut __zr_deferred_112,)) = __zr_pending_115.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_122, __zr_failed_121, || {
                    let mut __zr_deferred_112 = __zr_deferred_112;
                    let __zr_origin_123 = crate::zr_rt::Origin::enter(__zr_deferred_112);
                    close();
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_124) = __zr_cleanup_result_122 { __zr_result_120 = ::std::result::Result::Err(__zr_cleanup_failure_124); }
            match __zr_result_120 {
                Ok(__zr_tmp_117) => {
                    __zr_tmp_117
                },
                Err(__zr_tmp_118) => {
                    ::std::panic::resume_unwind(__zr_tmp_118)
                },
            }
        }
    };
    {
        '__zr_blk_125: {
            let mut __zr_pending_130: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
            let __zr_once_134 = crate::zr_rt::Once;
            let mut __zr_result_135 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_134);
                let __zr_defer_origin_126 = __zr_call_origin_30;
                __zr_pending_130 = ::std::option::Option::Some((__zr_defer_origin_126,));
                println!("before async");
            }));
            let __zr_failed_136 = __zr_result_135.is_err();
            let mut __zr_cleanup_result_137: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some((mut __zr_deferred_127,)) = __zr_pending_130.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_137, __zr_failed_136, || {
                    let mut __zr_deferred_127 = __zr_deferred_127;
                    let __zr_origin_138 = crate::zr_rt::Origin::enter(__zr_deferred_127);
                    {
                        crate::zr_rt::spawn_fn(close)
                    };
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_139) = __zr_cleanup_result_137 { __zr_result_135 = ::std::result::Result::Err(__zr_cleanup_failure_139); }
            match __zr_result_135 {
                Ok(__zr_tmp_132) => {
                    __zr_tmp_132
                },
                Err(__zr_tmp_133) => {
                    ::std::panic::resume_unwind(__zr_tmp_133)
                },
            }
        }
    };
    let nested: crate::zr_rt::Task<()> = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_140: {
                let mut __zr_pending_145: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                let __zr_once_149 = crate::zr_rt::Once;
                let mut __zr_result_150 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    ::std::mem::drop(__zr_once_149);
                    let __zr_defer_origin_141 = None;
                    __zr_pending_145 = ::std::option::Option::Some((__zr_defer_origin_141,));
                }));
                let __zr_failed_151 = __zr_result_150.is_err();
                let mut __zr_cleanup_result_152: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some((mut __zr_deferred_142,)) = __zr_pending_145.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_152, __zr_failed_151, || {
                        let mut __zr_deferred_142 = __zr_deferred_142;
                        let __zr_origin_153 = crate::zr_rt::Origin::enter(__zr_deferred_142);
                        close();
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_154) = __zr_cleanup_result_152 { __zr_result_150 = ::std::result::Result::Err(__zr_cleanup_failure_154); }
                match __zr_result_150 {
                    Ok(__zr_tmp_147) => {
                        __zr_tmp_147
                    },
                    Err(__zr_tmp_148) => {
                        ::std::panic::resume_unwind(__zr_tmp_148)
                    },
                }
            }
        })
    };
    (nested).wait().await;
    let a: crate::zr_rt::Task<i32> = {
        crate::zr_rt::spawn_fn(one)
    };
    println!("{}", (a).result().await);
    let b: crate::zr_rt::Task<i32> = {
        crate::zr_rt::thread_fn(one)
    };
    println!("{}", (b).result().await);
    let chain: crate::zr_rt::Task<i32> = {
        crate::zr_rt::thread(move || async move {
            '__zr_blk_155: {
                '__zr_blk_156: loop {
                    {
                        let __zr_origin_157 = crate::zr_rt::origin();
                        enum __zr_flow_158<Value, Exit0> {
                            Value(Value),
                            Exit0(Exit0),
                        }
                        match crate::zr_rt::catch_future(async {
                            __zr_flow_158::<(), i32>::Value({
                                let __zr_origin_159 = crate::zr_rt::Origin::enter(Some(__zr_origin_157));
                                '__zr_blk_160: {
                                    return __zr_flow_158::Exit0(8);
                                }
                            })
                        }).await {
                            Ok(__zr_flow_158::Value(__zr_tmp_161)) => {
                                (Some(__zr_tmp_161), None)
                            },
                            Ok(__zr_flow_158::Exit0(__zr_tmp_161)) => {
                                break '__zr_blk_155 __zr_tmp_161;
                            },
                            Err(__zr_tmp_162) => {
                                if !crate::zr_rt::is_origin(__zr_tmp_162.as_ref(), __zr_origin_157) { ::std::panic::resume_unwind(__zr_tmp_162); }
                                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_162.as_ref()) }))
                            },
                        }
                    };
                }
            }
        })
    };
    println!("{}", (chain).result().await);
}
