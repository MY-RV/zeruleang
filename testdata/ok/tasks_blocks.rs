#![forbid(unsafe_code)]
// Generado por zer desde tasks_blocks.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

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
}

fn flush() {
    let __zr_origin_0 = crate::zr_rt::Origin::enter(None);
    println!("flush");
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let __zr_origin_1 = crate::zr_rt::Origin::enter(None);
    let kind: String = String::from("llm");
    let choice: crate::zr_rt::Task<i32> = {
        let mut __zr_capture_2 = kind;
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_3: {
                break '__zr_blk_3 ('__zr_blk_4: {
    match __zr_capture_2.as_str() {
        "llm" => {
            break '__zr_blk_4 2;
        },
        _ => {
            break '__zr_blk_4 1;
        },
    }
});
            }
        })
    };
    println!("{}", (choice).result().await);
    let ready: bool = true;
    let conditional: crate::zr_rt::Task<i32> = {
        let mut __zr_capture_5 = ready;
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_6: {
                if __zr_capture_5 {
                    break '__zr_blk_6 3;
                } else {
                    break '__zr_blk_6 4;
                }
            }
        })
    };
    println!("{}", (conditional).result().await);
    let branch: crate::zr_rt::Task<i32> = {
        let mut __zr_capture_7 = ready;
        crate::zr_rt::thread(move || async move {
            '__zr_blk_8: {
                if __zr_capture_7 {
                    break '__zr_blk_8 5;
                } else {
                    break '__zr_blk_8 6;
                }
            }
        })
    };
    println!("{}", (branch).result().await);
    let effect: crate::zr_rt::Task<()> = {
        let mut __zr_capture_9 = ready;
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_10: {
                if __zr_capture_9 {
                    flush();
                }
            }
        })
    };
    (effect).wait().await;
    let arrow: crate::zr_rt::Task<()> = {
        let mut __zr_capture_11 = ready;
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_12: {
                if __zr_capture_11 {
                    flush();
                }
            }
        })
    };
    (arrow).wait().await;
    let print: crate::zr_rt::Task<()> = {
        let mut __zr_capture_13 = ready;
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_14: {
                if __zr_capture_13 {
                    println!("arrow");
                }
            }
        })
    };
    (print).wait().await;
    let jobs: Vec<i32> = vec![1, 2];
    let r#loop: crate::zr_rt::Task<()> = {
        let mut __zr_capture_15 = jobs;
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_16: {
                '__zr_blk_17: for j in (&(__zr_capture_15)).iter() {
                    println!("{}", (*j));
                }
            }
        })
    };
    (r#loop).wait().await;
    let none: crate::zr_rt::Task<()> = {
        crate::zr_rt::thread(move || async move {
            '__zr_blk_18: {
                '__zr_blk_19: for i in 0..0 {
                    println!("{}", i);
                }
            }
        })
    };
    (none).wait().await;
    let checkedTask: crate::zr_rt::Task<(Option<i32>, Option<ZrError>)> = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_20: {
                break '__zr_blk_20 ({
                    let __zr_origin_21 = crate::zr_rt::origin();
                    match crate::zr_rt::catch_future(async {
                        let __zr_origin_23 = crate::zr_rt::Origin::enter(Some(__zr_origin_21));
                        '__zr_blk_24: {
                            break '__zr_blk_24 8;
                        }
                    }).await {
                        Ok(__zr_tmp_25) => {
                            (Some(__zr_tmp_25), None)
                        },
                        Err(__zr_tmp_26) => {
                            if !crate::zr_rt::is_origin(__zr_tmp_26.as_ref(), __zr_origin_21) { ::std::panic::resume_unwind(__zr_tmp_26); }
                            (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_26.as_ref()) }))
                        },
                    }
                });
            }
        })
    };
    let (value, err) = (checkedTask).result().await;
    println!("{}", (value).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (err).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let named: crate::zr_rt::Task<i32> = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_27: {
                break '__zr_blk_27 ({
                    '__zr_blk_28: {
                        break '__zr_blk_28 9;
                    }
                });
            }
        })
    };
    println!("{}", (named).result().await);
    let labelledIf: crate::zr_rt::Task<i32> = {
        let mut __zr_capture_29 = ready;
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_30: {
                break '__zr_blk_30 ({
                    '__zr_blk_31: {
                        if __zr_capture_29 {
                            break '__zr_blk_31 10;
                        } else {
                            break '__zr_blk_31 11;
                        }
                    }
                });
            }
        })
    };
    println!("{}", (labelledIf).result().await);
    let control: crate::zr_rt::Task<()> = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_32: {
                'rows: for i in 0..4 {
                    if i == 0 {
                        continue 'rows;
                    }
                    if i == 2 {
                        break 'rows;
                    }
                    println!("{}", i);
                }
            }
        })
    };
    (control).wait().await;
    {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_33: {
                match crate::zr_rt::catch_future(async {
                    match 1 {
                        _ => {
                            crate::zr_rt::fail(&("switch rescued").to_string(), None);
                        },
                    }
                }).await {
                    Ok(__zr_tmp_35) => __zr_tmp_35,
                    Err(__zr_tmp_36) => {
                        let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_36.as_ref()) };
                        '__zr_blk_37: {
                        }
                    },
                }
            }
        })
    };
    {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_38: {
                '__zr_blk_39: for i in 0..1 {
                    match crate::zr_rt::catch_future(async {
                        crate::zr_rt::fail(&("for rescued").to_string(), None);
                    }).await {
                        Ok(__zr_tmp_41) => {
                            __zr_tmp_41
                        },
                        Err(__zr_tmp_42) => {
                            let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_42.as_ref()) };
                        },
                    }
                }
            }
        })
    };
}
