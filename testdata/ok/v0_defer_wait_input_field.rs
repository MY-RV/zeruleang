#![forbid(unsafe_code)]
// Generado por zer desde v0_defer_wait_input_field.zr. No editar.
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
    pub(super) struct Failure { pub message: ::std::string::String }
    pub(super) fn fail(message: &str) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string() })
    }
    pub(super) fn read_line() -> Option<::std::string::String> {
        let mut line = ::std::string::String::new();
        match ::std::io::stdin().read_line(&mut line) {
            Ok(0) => None,
            Ok(_) => { if line.ends_with('\n') { line.pop(); if line.ends_with('\r') { line.pop(); } } Some(line) },
            Err(error) => fail(&error.to_string()),
        }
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
        async fn poll_result(&self, extract: fn(&mut Option<T>) -> Option<T>) -> Result<T, super::ZrError> {
            ::std::future::poll_fn(|cx| {
                let mut s = self.state.lock().unwrap();
                s.observed = true;
                match &mut s.value {
                    Some(Ok(value)) => Poll::Ready(extract(value).ok_or_else(|| super::ZrError {
                        msg: "el resultado de la tarea ya fue retirado".to_owned(),
                    })),
                    Some(Err(error)) => Poll::Ready(Err(super::ZrError { msg: error.clone() })),
                    None => { listen(&mut s, cx); Poll::Pending }
                }
            }).await
        }
        pub(crate) async fn wait(self) -> Result<T, super::ZrError> {
            self.poll_result(Option::take).await
        }
        pub(crate) async fn wait_copy(&self) -> Result<T, super::ZrError> where T: Copy {
            self.poll_result(|value| *value).await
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
    pub(super) fn all<T: 'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<Vec<T>> {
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
            if let Some((_, error)) = failure { fail(&error); }
            let mut values = Vec::with_capacity(tasks.len());
            for task in tasks { values.push(task.poll_result(extract).await.unwrap_or_else(|error| fail(&error.msg))); }
            values
        })
    }
    pub(super) fn allSettled<T: 'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<Vec<Result<T, super::ZrError>>> {
        for task in &tasks { task.state.lock().unwrap().observed = true; }
        spawn(move || async move {
            let mut values = Vec::with_capacity(tasks.len());
            for task in tasks { values.push(task.poll_result(extract).await); }
            values
        })
    }
    pub(super) fn race<T: 'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<T> {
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
            tasks.into_iter().nth(winner).unwrap().poll_result(extract).await.unwrap_or_else(|error| fail(&error.msg))
        })
    }
    pub(super) fn any<T: 'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<T> {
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
                Ok(index) => tasks.into_iter().nth(index).unwrap().poll_result(extract).await.unwrap_or_else(|error| fail(&error.msg)),
                Err(error) => fail(&error),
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
    pub(super) async fn cleanup_async<T>(result: &mut Result<T, Box<dyn ::std::any::Any + Send>>, original_failure: bool, action: impl Future<Output = ()>) {
        match catch_future(action).await {
            Err(error) if !original_failure => *result = Err(error),
            _ => {}
        }
    }
}

#[derive(Clone)]
struct State {
    items: Vec<i32>,
}

#[derive(Clone)]
struct Holder {
    state: State,
}

impl State {
    fn grow(&mut self) {
        { let __zr_tmp_0 = 3; let __zr_tmp_1 = &mut (self.items); __zr_tmp_1.push(__zr_tmp_0);  };
    }
}

fn append(items: &mut Vec<i32>) {
    { let __zr_tmp_2 = 2; let __zr_tmp_3 = &mut (*(items)); __zr_tmp_3.push(__zr_tmp_2);  };
}

async fn direct() {
    let mut __zr_live_5: crate::zr_rt::Live<crate::zr_rt::Task<Vec<i32>>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_pending_8: ::std::option::Option<(crate::zr_rt::Task<Vec<i32>>,)> = ::std::option::Option::None;
    let mut __zr_result_13 = crate::zr_rt::catch_future(async {
        __zr_live_5.0 = ::std::option::Option::Some({
            crate::zr_rt::spawn(move || async move {
                '__zr_blk_10: {
                    println!("direct task");
                    break '__zr_blk_10 vec![2];
                }
            })
        });
        let mut __zr_task_arg_5 = __zr_live_5.0.take().unwrap();
        __zr_pending_8 = ::std::option::Option::Some((__zr_task_arg_5,));
        println!("direct body");
    }).await;
    let __zr_failed_14 = __zr_result_13.is_err();
    let mut __zr_cleanup_result_15: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some((mut __zr_deferred_4,)) = __zr_pending_8.take() {
        crate::zr_rt::cleanup_async(&mut __zr_cleanup_result_15, __zr_failed_14, async {
            let mut __zr_deferred_4 = __zr_deferred_4;
            let _ = (__zr_deferred_4).wait().await;
        }).await;
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_16) = __zr_cleanup_result_15 { __zr_result_13 = ::std::result::Result::Err(__zr_cleanup_failure_16); }
    match __zr_result_13 {
        Ok(__zr_tmp_11) => {
            __zr_tmp_11
        },
        Err(__zr_tmp_12) => {
            ::std::panic::resume_unwind(__zr_tmp_12)
        },
    }
}

async fn block() {
    match crate::zr_rt::catch_future(async {
        let mut __zr_live_18: crate::zr_rt::Live<crate::zr_rt::Task<i32>> = crate::zr_rt::Live(::std::option::Option::None);
        let mut __zr_pending_21: ::std::option::Option<()> = ::std::option::Option::None;
        let mut __zr_result_26 = crate::zr_rt::catch_future(async {
            __zr_live_18.0 = ::std::option::Option::Some({
                crate::zr_rt::spawn(move || async move {
                    '__zr_blk_23: {
                        println!("block task");
                        break '__zr_blk_23 3;
                    }
                })
            });
            __zr_pending_21 = ::std::option::Option::Some(());
            crate::zr_rt::fail(&("original").to_string());
        }).await;
        let __zr_failed_27 = __zr_result_26.is_err();
        let mut __zr_cleanup_result_28: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
        if let ::std::option::Option::Some(()) = __zr_pending_21.take() {
            crate::zr_rt::cleanup_async(&mut __zr_cleanup_result_28, __zr_failed_27, async {
                let _ = ((*__zr_live_18)).wait_copy().await;
            }).await;
        }
        if let ::std::result::Result::Err(__zr_cleanup_failure_29) = __zr_cleanup_result_28 { __zr_result_26 = ::std::result::Result::Err(__zr_cleanup_failure_29); }
        match __zr_result_26 {
            Ok(__zr_tmp_24) => {
                __zr_tmp_24
            },
            Err(__zr_tmp_25) => {
                ::std::panic::resume_unwind(__zr_tmp_25)
            },
        }
    }).await {
        Ok(__zr_tmp_30) => {
            __zr_tmp_30
        },
        Err(__zr_tmp_31) => {
            let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_31.as_ref()) };
            println!("{}", e);
        },
    }
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let mut __zr_live_32: crate::zr_rt::Live<Holder> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_pending_35: ::std::option::Option<()> = ::std::option::Option::None;
    let mut __zr_scope_36 = crate::zr_rt::Scope::new((__zr_pending_35,), |__zr_state_37, __zr_original_failure_38| {
        let mut __zr_cleanup_result_39: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
        if let ::std::option::Option::Some(()) = __zr_state_37.0.take() {
            crate::zr_rt::cleanup(&mut __zr_cleanup_result_39, __zr_original_failure_38, || {
                crate::zr_rt::read_line();
            });
        }
        __zr_cleanup_result_39.err()
    });
    let mut __zr_result_67 = crate::zr_rt::catch_future(async {
        __zr_scope_36.state.0 = ::std::option::Option::Some(());
        __zr_live_32.0 = ::std::option::Option::Some(Holder { state: State { items: vec![1] } });
        {
            '__zr_blk_41: {
                let mut __zr_pending_44: ::std::option::Option<()> = ::std::option::Option::None;
                let mut __zr_pending_45: ::std::option::Option<()> = ::std::option::Option::None;
                let __zr_once_49 = crate::zr_rt::Once;
                let mut __zr_result_50 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    ::std::mem::drop(__zr_once_49);
                    __zr_pending_44 = ::std::option::Option::Some(());
                    __zr_pending_45 = ::std::option::Option::Some(());
                }));
                let __zr_failed_51 = __zr_result_50.is_err();
                let mut __zr_cleanup_result_52: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_45.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_52, __zr_failed_51, || {
                        (*__zr_live_32).state.grow();
                    });
                }
                if let ::std::option::Option::Some(()) = __zr_pending_44.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_52, __zr_failed_51, || {
                        append(&mut (*__zr_live_32).state.items);
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_53) = __zr_cleanup_result_52 { __zr_result_50 = ::std::result::Result::Err(__zr_cleanup_failure_53); }
                match __zr_result_50 {
                    Ok(__zr_tmp_47) => {
                        __zr_tmp_47
                    },
                    Err(__zr_tmp_48) => {
                        ::std::panic::resume_unwind(__zr_tmp_48)
                    },
                }
            }
        };
        println!("{}", (((*__zr_live_32).state.items).len()));
        {
            '__zr_blk_54: {
                let mut __zr_pending_57: ::std::option::Option<()> = ::std::option::Option::None;
                let mut __zr_result_61 = crate::zr_rt::catch_future(async {
                    __zr_pending_57 = ::std::option::Option::Some(());
                }).await;
                let __zr_failed_62 = __zr_result_61.is_err();
                let mut __zr_cleanup_result_63: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_57.take() {
                    crate::zr_rt::cleanup_async(&mut __zr_cleanup_result_63, __zr_failed_62, async {
                        ::std::boxed::Box::pin(direct()).await;
                    }).await;
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_64) = __zr_cleanup_result_63 { __zr_result_61 = ::std::result::Result::Err(__zr_cleanup_failure_64); }
                match __zr_result_61 {
                    Ok(__zr_tmp_59) => {
                        __zr_tmp_59
                    },
                    Err(__zr_tmp_60) => {
                        ::std::panic::resume_unwind(__zr_tmp_60)
                    },
                }
            }
        };
        ::std::boxed::Box::pin(block()).await;
    }).await;
    let __zr_failed_68 = __zr_result_67.is_err();
    if let ::std::option::Option::Some(__zr_cleanup_failure_69) = __zr_scope_36.finish(__zr_failed_68) { __zr_result_67 = ::std::result::Result::Err(__zr_cleanup_failure_69); }
    match __zr_result_67 {
        Ok(__zr_tmp_65) => {
            __zr_tmp_65
        },
        Err(__zr_tmp_66) => {
            ::std::panic::resume_unwind(__zr_tmp_66)
        },
    }
}
