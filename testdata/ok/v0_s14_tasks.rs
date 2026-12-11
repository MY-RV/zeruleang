#![forbid(unsafe_code)]
// Generado por zer desde v0_s14_tasks.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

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
}

fn inspect(t: &crate::zr_rt::Task<i32>) {
}

fn value() -> i32 {
    return 4;
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let a: crate::zr_rt::Task<()> = {
        crate::zr_rt::thread(move || async move {
            '__zr_blk_0: {
                for n in (&(vec![1, 2])).iter() {
                    if (*n) > 1 {
                        println!("{}", (*n));
                    }
                }
            }
        })
    };
    let _ = (a).wait().await;
    let b: crate::zr_rt::Task<Option<i32>> = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_1: {
                for n in (&(vec![1, 2])).iter() {
                    if (*n) > 1 {
                        break '__zr_blk_1 Some((*n));
                    }
                }
                break '__zr_blk_1 None;
            }
        })
    };
    let (bValue, _bErr) = (match (b).wait().await { ::std::result::Result::Ok(__zr_value_2) => (Some(__zr_value_2), None), ::std::result::Result::Err(__zr_error_3) => (None, Some(__zr_error_3)) });
    println!("{}", (bValue).as_ref().and_then(|v| v.as_ref()).map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let c: crate::zr_rt::Task<i32> = {
        crate::zr_rt::thread(move || async move {
            '__zr_blk_4: {
                if true {
                    break '__zr_blk_4 3;
                } else {
                    break '__zr_blk_4 4;
                }
            }
        })
    };
    let (cValue, _cErr) = (match (c).wait_copy().await { ::std::result::Result::Ok(__zr_value_5) => (Some(__zr_value_5), None), ::std::result::Result::Err(__zr_error_6) => (None, Some(__zr_error_6)) });
    println!("{}", (cValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let partial: crate::zr_rt::Task<Option<i32>> = {
        crate::zr_rt::thread(move || async move {
            '__zr_blk_7: {
                if false {
                    break '__zr_blk_7 Some(9);
                }
                break '__zr_blk_7 None;
            }
        })
    };
    let (partialValue, _partialErr) = (match (partial).wait().await { ::std::result::Result::Ok(__zr_value_8) => (Some(__zr_value_8), None), ::std::result::Result::Err(__zr_error_9) => (None, Some(__zr_error_9)) });
    println!("{}", (partialValue).as_ref().and_then(|v| v.as_ref()).map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let found: crate::zr_rt::Task<Option<i32>> = {
        crate::zr_rt::thread(move || async move {
            '__zr_blk_10: {
                for n in (&(vec![1, 2])).iter() {
                    if (*n) > 1 {
                        break '__zr_blk_10 Some((*n));
                    }
                }
                break '__zr_blk_10 None;
            }
        })
    };
    let (foundValue, _foundErr) = (match (found).wait().await { ::std::result::Result::Ok(__zr_value_11) => (Some(__zr_value_11), None), ::std::result::Result::Err(__zr_error_12) => (None, Some(__zr_error_12)) });
    println!("{}", (foundValue).as_ref().and_then(|v| v.as_ref()).map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let missing: crate::zr_rt::Task<Option<i32>> = {
        crate::zr_rt::thread(move || async move {
            '__zr_blk_13: {
                for n in (&(vec![1, 2])).iter() {
                    if (*n) > 9 {
                        break '__zr_blk_13 Some((*n));
                    }
                }
                break '__zr_blk_13 None;
            }
        })
    };
    let (missingValue, _missingErr) = (match (missing).wait().await { ::std::result::Result::Ok(__zr_value_14) => (Some(__zr_value_14), None), ::std::result::Result::Err(__zr_error_15) => (None, Some(__zr_error_15)) });
    println!("{}", (missingValue).as_ref().and_then(|v| v.as_ref()).map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let cloned: crate::zr_rt::Task<i32> = {
        crate::zr_rt::spawn_fn(value)
    };
    let receipt: crate::zr_rt::Task<i32> = (*(&cloned)).clone();
    let _ = (receipt).wait_copy().await;
    inspect(&{
        crate::zr_rt::spawn_fn(value)
    });
    let mut old: crate::zr_rt::Task<i32> = {
        crate::zr_rt::spawn_fn(value)
    };
    old = {
        crate::zr_rt::spawn_fn(value)
    };
    let _ = (old).wait_copy().await;
    let original: crate::zr_rt::Task<i32> = {
        crate::zr_rt::spawn_fn(value)
    };
    let alias: crate::zr_rt::Task<i32> = original;
    let _ = (alias).wait_copy().await;
    let ignored: crate::zr_rt::Task<i32> = {
        crate::zr_rt::spawn_fn(value)
    };
    inspect(&ignored);
    let child: crate::zr_rt::Task<i32> = {
        crate::zr_rt::spawn_fn(value)
    };
    let parent: crate::zr_rt::Task<()> = {
        let mut __zr_capture_16 = child;
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_17: {
                let _ = (__zr_capture_16).wait_copy().await;
            }
        })
    };
    let _ = (parent).wait().await;
    let handled: crate::zr_rt::Task<i32> = {
        {
            crate::zr_rt::spawn(move || async move {
                match crate::zr_rt::catch_future(async {
                    '__zr_blk_19: {
                        break '__zr_blk_19 value();
                    }
                }).await {
                    Ok(__zr_tmp_20) => {
                        __zr_tmp_20
                    },
                    Err(__zr_tmp_21) => {
                        let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_21.as_ref()) };
                        '__zr_blk_19: {
                            break '__zr_blk_19 0;
                        }
                    },
                }
            })
        }
    };
    inspect(&handled);
}
