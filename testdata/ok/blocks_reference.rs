#![forbid(unsafe_code)]
// Generado por zer desde blocks_reference.zr. No editar.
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

fn dobla(n: i8) -> i8 {
    let __zr_origin_2 = crate::zr_rt::Origin::enter(None);
    return n * 2i8;
}

fn __zr_checked_0(n: i8, __zr_origin_param_1: u64) -> i8 {
    let __zr_origin_3 = crate::zr_rt::Origin::enter(Some(__zr_origin_param_1));
    return n * 2i8;
}

fn zero() -> i32 {
    let __zr_origin_4 = crate::zr_rt::Origin::enter(None);
    return 0;
}

fn answer() -> i32 {
    let __zr_origin_5 = crate::zr_rt::Origin::enter(None);
    return 42;
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let __zr_origin_6 = crate::zr_rt::Origin::enter(None);
    let mut __zr_live_9: crate::zr_rt::Live<Vec<Vec<i32>>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_10: crate::zr_rt::Live<bool> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_11: crate::zr_rt::Live<bool> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_12: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_13: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_14: crate::zr_rt::Live<String> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_15: crate::zr_rt::Live<Option<String>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_16: crate::zr_rt::Live<Option<i64>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_17: crate::zr_rt::Live<i32> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_18: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_19: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_20: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_21: crate::zr_rt::Live<Option<ZrError>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_22: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_23: crate::zr_rt::Live<Option<ZrError>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_24: crate::zr_rt::Live<Option<i8>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_25: crate::zr_rt::Live<Option<ZrError>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_26: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_27: crate::zr_rt::Live<Option<ZrError>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_28: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_29: crate::zr_rt::Live<crate::zr_rt::Task<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_30: crate::zr_rt::Live<crate::zr_rt::Task<Option<i32>>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_31: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_32: crate::zr_rt::Live<crate::zr_rt::Task<()>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_pending_35: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
    let mut __zr_scope_36 = crate::zr_rt::Scope::new((__zr_pending_35,), |__zr_state_37, __zr_original_failure_38| {
        let mut __zr_cleanup_result_39: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
        if let ::std::option::Option::Some((mut __zr_deferred_8,)) = __zr_state_37.0.take() {
            crate::zr_rt::cleanup(&mut __zr_cleanup_result_39, __zr_original_failure_38, || {
                let mut __zr_deferred_8 = __zr_deferred_8;
                let __zr_origin_40 = crate::zr_rt::Origin::enter(__zr_deferred_8);
                {
                    crate::zr_rt::spawn_fn(answer)
                };
            });
        }
        __zr_cleanup_result_39.err()
    });
    let mut __zr_result_114 = crate::zr_rt::catch_future(async {
        __zr_live_9.0 = ::std::option::Option::Some(vec![vec![1, 2], vec![3, 4]]);
        __zr_live_10.0 = ::std::option::Option::Some((match {
            '__zr_blk_43: {
                '__zr_blk_44: for r in (&((*__zr_live_9))).iter() {
                    '__zr_blk_45: for c in (r).iter() {
                        if (*c) == 3 {
                            break '__zr_blk_43 Some(true);
                        }
                    }
                }
                break '__zr_blk_43 None;
            }
        } { Some(__zr_tmp_42) => __zr_tmp_42, None => false }));
        __zr_live_11.0 = ::std::option::Option::Some((match {
            '__zr_blk_47: {
                '__zr_blk_48: for r in (&((*__zr_live_9))).iter() {
                    break '__zr_blk_47 ({
                        '__zr_blk_49: {
                            '__zr_blk_50: for c in (r).iter() {
                                break '__zr_blk_49 ({
                                    '__zr_blk_51: {
                                        if (*c) == 3 {
                                            break '__zr_blk_51 Some(true);
                                        }
                                        break '__zr_blk_51 None;
                                    }
                                });
                            }
                            break '__zr_blk_49 None;
                        }
                    });
                }
                break '__zr_blk_47 None;
            }
        } { Some(__zr_tmp_46) => __zr_tmp_46, None => false }));
        println!("{} {}", (*__zr_live_10), (*__zr_live_11));
        __zr_live_12.0 = ::std::option::Option::Some({
            '__zr_blk_52: {
                '__zr_blk_53: for v in (&(vec![1, 8, 9])).iter() {
                    if (*v) > 5 {
                        break '__zr_blk_52 Some((*v));
                    }
                }
                break '__zr_blk_52 None;
            }
        });
        __zr_live_13.0 = ::std::option::Option::Some({
            '__zr_blk_54: {
                '__zr_blk_55: for v in (&(vec![1, 2])).iter() {
                    if (*v) == 1 {
                        break '__zr_blk_55;
                    }
                    break '__zr_blk_54 Some((*v));
                }
                break '__zr_blk_54 None;
            }
        });
        println!("{} {}", ((*__zr_live_12)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), ((*__zr_live_13)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        __zr_live_14.0 = ::std::option::Option::Some({
            '__zr_blk_56: {
                if true {
                    break '__zr_blk_56 String::from("yes");
                } else {
                    break '__zr_blk_56 String::from("no");
                }
            }
        });
        __zr_live_15.0 = ::std::option::Option::Some({
            '__zr_blk_57: {
                if false {
                    break '__zr_blk_57 Some(String::from("yes"));
                }
                break '__zr_blk_57 None;
            }
        });
        println!("{} {}", (*__zr_live_14), ((*__zr_live_15)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        __zr_live_16.0 = ::std::option::Option::Some({
            '__zr_blk_58: {
                '__zr_blk_59: for n in (&(vec![1])).iter() {
                    if true {
                        break '__zr_blk_58 Some(7i64);
                    } else {
                        break '__zr_blk_58 Some(8i64);
                    }
                }
                break '__zr_blk_58 None;
            }
        });
        println!("{}", ((*__zr_live_16)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        __zr_live_17.0 = ::std::option::Option::Some({
            '__zr_blk_60: {
                '__zr_blk_61: loop {
                    break '__zr_blk_60 6;
                }
            }
        });
        println!("{}", (*__zr_live_17) + 1);
        __zr_live_18.0 = ::std::option::Option::Some({
            '__zr_blk_62: {
                if true {
                    break '__zr_blk_62 Some(answer());
                }
                break '__zr_blk_62 None;
            }
        });
        println!("{}", ((*__zr_live_18)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        __zr_live_19.0 = ::std::option::Option::Some({
            match crate::zr_rt::catch_future(async {
                '__zr_blk_64: {
                    if true {
                        break '__zr_blk_64 Some(10 / zero());
                    }
                    break '__zr_blk_64 None;
                }
            }).await {
                Ok(__zr_tmp_65) => {
                    __zr_tmp_65
                },
                Err(__zr_tmp_66) => {
                    let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_66.as_ref()) };
                    '__zr_blk_64: {
                        break '__zr_blk_64 Some(9);
                    }
                },
            }
        });
        println!("{}", ((*__zr_live_19)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        let (__zr_tmp_67, __zr_tmp_68) = {
            match crate::zr_rt::catch_future(async {
                '__zr_blk_70: {
                    if true {
                        break '__zr_blk_70 (Some(10 / zero()), None);
                    } else {
                        break '__zr_blk_70 (None, Some(ZrError { msg: ("no match").to_string() }));
                    }
                }
            }).await {
                Ok(__zr_tmp_71) => {
                    __zr_tmp_71
                },
                Err(__zr_tmp_72) => {
                    let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_72.as_ref()) };
                    '__zr_blk_70: {
                        break '__zr_blk_70 (None, Some(ZrError { msg: ("division").to_string() }));
                    }
                },
            }
        };
        __zr_live_20.0 = ::std::option::Option::Some(__zr_tmp_67);
        __zr_live_21.0 = ::std::option::Option::Some(__zr_tmp_68);
        if ((*__zr_live_21)).is_some() {
            println!("{}", ((*__zr_live_21)).as_ref().unwrap());
        } else {
            println!("{}", ((*__zr_live_20)).unwrap() + 1);
        }
        let (__zr_tmp_73, __zr_tmp_74) = {
            '__zr_blk_75: {
                if false {
                    break '__zr_blk_75 (Some(1), Some(ZrError { msg: ("x").to_string() }));
                }
                break '__zr_blk_75 (None, None);
            }
        };
        __zr_live_22.0 = ::std::option::Option::Some(__zr_tmp_73);
        __zr_live_23.0 = ::std::option::Option::Some(__zr_tmp_74);
        println!("{} {}", ((*__zr_live_22)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), ((*__zr_live_23)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        let (__zr_tmp_76, __zr_tmp_77) = {
            let __zr_origin_78 = crate::zr_rt::origin();
            match crate::zr_rt::catch_future(async {
                let __zr_origin_80 = crate::zr_rt::Origin::enter(Some(__zr_origin_78));
                '__zr_blk_81: {
                    break '__zr_blk_81 __zr_checked_0(100i8, __zr_origin_78);
                }
            }).await {
                Ok(__zr_tmp_82) => {
                    (Some(__zr_tmp_82), None)
                },
                Err(__zr_tmp_83) => {
                    if !crate::zr_rt::is_origin(__zr_tmp_83.as_ref(), __zr_origin_78) { ::std::panic::resume_unwind(__zr_tmp_83); }
                    (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_83.as_ref()) }))
                },
            }
        };
        __zr_live_24.0 = ::std::option::Option::Some(__zr_tmp_76);
        __zr_live_25.0 = ::std::option::Option::Some(__zr_tmp_77);
        println!("{} {}", ((*__zr_live_24)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), ((*__zr_live_25)).is_some());
        let (__zr_tmp_84, __zr_tmp_85) = {
            let __zr_origin_86 = crate::zr_rt::origin();
            match crate::zr_rt::catch_future(async {
                let __zr_origin_88 = crate::zr_rt::Origin::enter(Some(__zr_origin_86));
                '__zr_blk_89: {
                    break '__zr_blk_89 4;
                }
            }).await {
                Ok(__zr_tmp_90) => {
                    (Some(__zr_tmp_90), None)
                },
                Err(__zr_tmp_91) => {
                    if !crate::zr_rt::is_origin(__zr_tmp_91.as_ref(), __zr_origin_86) { ::std::panic::resume_unwind(__zr_tmp_91); }
                    (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_91.as_ref()) }))
                },
            }
        };
        __zr_live_26.0 = ::std::option::Option::Some(__zr_tmp_84);
        __zr_live_27.0 = ::std::option::Option::Some(__zr_tmp_85);
        println!("{} {}", ((*__zr_live_26)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), ((*__zr_live_27)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        __zr_live_28.0 = ::std::option::Option::Some(('__zr_blk_92: {
match 2 {
    1 => {
        break '__zr_blk_92 Some(10);
    },
    _ => {},
}
None
}));
        println!("{}", (match (*__zr_live_28) { Some(__zr_tmp_93) => __zr_tmp_93, None => 5 }));
        __zr_live_29.0 = ::std::option::Option::Some({
            crate::zr_rt::spawn(move || async move {
                '__zr_blk_94: {
                    break '__zr_blk_94 12;
                }
            })
        });
        println!("{}", (__zr_live_29.0.take().unwrap()).result().await);
        __zr_live_30.0 = ::std::option::Option::Some({
            crate::zr_rt::spawn(move || async move {
                '__zr_blk_95: {
                    if false {
                        break '__zr_blk_95 Some(7);
                    }
                    break '__zr_blk_95 None;
                }
            })
        });
        println!("{}", ((__zr_live_30.0.take().unwrap()).result().await).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        __zr_live_31.0 = ::std::option::Option::Some(None);
        println!("{}", ((match (*__zr_live_31) { Some(__zr_tmp_96) => Some(__zr_tmp_96), None => None })).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        let __zr_defer_origin_7 = None;
        __zr_scope_36.state.0 = ::std::option::Option::Some((__zr_defer_origin_7,));
        __zr_live_32.0 = ::std::option::Option::Some({
            crate::zr_rt::spawn(move || async move {
                '__zr_blk_97: {
                    let mut __zr_pending_102: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                    let __zr_once_106 = crate::zr_rt::Once;
                    let mut __zr_result_107 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        ::std::mem::drop(__zr_once_106);
                        let __zr_defer_origin_98 = None;
                        __zr_pending_102 = ::std::option::Option::Some((__zr_defer_origin_98,));
                    }));
                    let __zr_failed_108 = __zr_result_107.is_err();
                    let mut __zr_cleanup_result_109: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                    if let ::std::option::Option::Some((mut __zr_deferred_99,)) = __zr_pending_102.take() {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_109, __zr_failed_108, || {
                            let mut __zr_deferred_99 = __zr_deferred_99;
                            let __zr_origin_110 = crate::zr_rt::Origin::enter(__zr_deferred_99);
                            answer();
                        });
                    }
                    if let ::std::result::Result::Err(__zr_cleanup_failure_111) = __zr_cleanup_result_109 { __zr_result_107 = ::std::result::Result::Err(__zr_cleanup_failure_111); }
                    match __zr_result_107 {
                        Ok(__zr_tmp_104) => {
                            __zr_tmp_104
                        },
                        Err(__zr_tmp_105) => {
                            ::std::panic::resume_unwind(__zr_tmp_105)
                        },
                    }
                }
            })
        });
        ((*__zr_live_32)).wait().await;
    }).await;
    let __zr_failed_115 = __zr_result_114.is_err();
    if let ::std::option::Option::Some(__zr_cleanup_failure_116) = __zr_scope_36.finish(__zr_failed_115) { __zr_result_114 = ::std::result::Result::Err(__zr_cleanup_failure_116); }
    match __zr_result_114 {
        Ok(__zr_tmp_112) => {
            __zr_tmp_112
        },
        Err(__zr_tmp_113) => {
            ::std::panic::resume_unwind(__zr_tmp_113)
        },
    }
}
