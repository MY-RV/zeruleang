#![forbid(unsafe_code)]
// Generado por zer desde v0_s14_tasks.zr. No editar.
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
    use ::std::collections::{HashMap, VecDeque};
    use ::std::future::Future;
    use ::std::pin::Pin;
    use ::std::task::{Context, Poll, Waker};
    use ::std::sync::{Arc, Mutex, OnceLock};
    use ::std::sync::atomic::{AtomicBool, AtomicUsize, AtomicU64, Ordering};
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
        for waker in wakers { waker.wake(); }
        if let Err(error) = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| drop(state))) {
            eprintln!("tarea huérfana: {}", message(error.as_ref()));
        }
        if ACTIVE.fetch_sub(1, Ordering::SeqCst) == 1 {
            if let Some(main) = MAIN_THREAD.get() { main.unpark(); }
        }
    }
    fn listen<T>(s: &mut State<T>, cx: &Context<'_>) {
        if !s.wakers.iter().any(|w| w.will_wake(cx.waker())) { s.wakers.push(cx.waker().clone()); }
    }
    // A result can arrive on another worker between two receipt reads. Retry that
    // scan before choosing a winner from an inconsistent completion snapshot.
    fn scan_changed(epoch: u64, cx: &Context<'_>) -> bool {
        if FINISHED.load(Ordering::SeqCst) == epoch { return false; }
        cx.waker().wake_by_ref();
        true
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
    pub(super) fn all<T: Send + 'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<Vec<T>> {
        for t in &tasks { t.state.lock().unwrap().observed = true; }
        spawn(move || async move {
            let failure = ::std::future::poll_fn(|cx| {
                let epoch = FINISHED.load(Ordering::SeqCst);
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
                if scan_changed(epoch, cx) { return Poll::Pending; }
                if failure.is_some() || !pending { Poll::Ready(failure) } else { Poll::Pending }
            }).await;
            if let Some((_, error)) = failure { fail(&error); }
            let mut values = Vec::with_capacity(tasks.len());
            for task in tasks { values.push(task.poll_result(extract).await.unwrap_or_else(|error| fail(&error.msg))); }
            values
        })
    }
    pub(super) fn allSettled<T: Send + 'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<Vec<Result<T, super::ZrError>>> {
        for task in &tasks { task.state.lock().unwrap().observed = true; }
        spawn(move || async move {
            let mut values = Vec::with_capacity(tasks.len());
            for task in tasks { values.push(task.poll_result(extract).await); }
            values
        })
    }
    pub(super) fn race<T: Send + 'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<T> {
        for t in &tasks { t.state.lock().unwrap().observed = true; }
        spawn(move || async move {
            let winner = ::std::future::poll_fn(|cx| {
                let epoch = FINISHED.load(Ordering::SeqCst);
                let mut winner = None;
                for (index, task) in tasks.iter().enumerate() {
                    let mut s = task.state.lock().unwrap();
                    if s.value.is_some() {
                        if winner.map_or(true, |(_, order)| s.order < order) { winner = Some((index, s.order)); }
                    } else { listen(&mut s, cx); }
                }
                if scan_changed(epoch, cx) { return Poll::Pending; }
                match winner { Some((index, _)) => Poll::Ready(index), None => Poll::Pending }
            }).await;
            tasks.into_iter().nth(winner).unwrap().poll_result(extract).await.unwrap_or_else(|error| fail(&error.msg))
        })
    }
    pub(super) fn any<T: Send + 'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<T> {
        for task in &tasks { task.state.lock().unwrap().observed = true; }
        spawn(move || async move {
            let winner = ::std::future::poll_fn(|cx| {
                let epoch = FINISHED.load(Ordering::SeqCst);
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
                if scan_changed(epoch, cx) { return Poll::Pending; }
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
    pub(super) fn thread<T, F, Fut>(body: F) -> Task<T>
    where T: Send + 'static, F: FnOnce() -> Fut + Send + 'static, Fut: Future<Output = T> {
        let task = receipt();
        let state = task.state.clone();
        ::std::thread::spawn(move || { complete(state, execute(catch_future(body()))); });
        task
    }
    pub(super) fn run_tasks<F: Future<Output = ()>>(main: F) {
        run(|| {});
        MAIN_THREAD.set(::std::thread::current()).unwrap();
        let result = execute(catch_future(main));
        while ACTIVE.load(Ordering::SeqCst) != 0 { ::std::thread::park(); }
        if let Some(pool) = WORKERS.get() { pool.stop(); }
        if let Err(error) = result {
            eprintln!("limitación: {}", message(error.as_ref()));
            ::std::process::exit(1);
        }
    }

    // A job transfers its captures and receipt before creating its future. Each
    // worker then polls its own futures, including futures holding local views.
    type LocalFuture = Pin<Box<dyn Future<Output = ()>>>;
    type Job = Box<dyn FnOnce() -> LocalFuture + Send>;
    static WORK: Mutex<Work> = Mutex::new(Work { jobs: VecDeque::new(), idle: Vec::new() });
    static WORKERS: OnceLock<WorkerPool> = OnceLock::new();
    static MAIN_THREAD: OnceLock<::std::thread::Thread> = OnceLock::new();
    static STOP_WORKERS: AtomicBool = AtomicBool::new(false);
    struct Work {
        jobs: VecDeque<Job>,
        idle: Vec<::std::thread::Thread>,
    }
    struct WorkerPool {
        threads: Vec<::std::thread::Thread>,
        join: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    }
    impl WorkerPool {
        fn stop(&self) {
            STOP_WORKERS.store(true, Ordering::Release);
            for thread in &self.threads { thread.unpark(); }
            let join = self.join.lock().unwrap().take().unwrap();
            join();
        }
    }
    fn park_worker() {
        let thread = ::std::thread::current();
        {
            let mut work = WORK.lock().unwrap();
            if !work.jobs.is_empty() || STOP_WORKERS.load(Ordering::Acquire) { return; }
            work.idle.push(thread.clone());
        }
        ::std::thread::park();
        let mut work = WORK.lock().unwrap();
        if let Some(index) = work.idle.iter().position(|t| t.id() == thread.id()) {
            work.idle.swap_remove(index);
        }
    }

    struct Ready {
        thread: ::std::thread::Thread,
        queue: Mutex<VecDeque<u64>>,
    }
    struct JobWake {
        id: u64,
        ready: Arc<Ready>,
        queued: AtomicBool,
    }
    impl ::std::task::Wake for JobWake {
        fn wake(self: Arc<Self>) { self.wake_by_ref(); }
        fn wake_by_ref(self: &Arc<Self>) {
            if !self.queued.swap(true, Ordering::AcqRel) {
                self.ready.queue.lock().unwrap().push_back(self.id);
                self.ready.thread.unpark();
            }
        }
    }
    struct Worker {
        ready: Arc<Ready>,
        next_id: u64,
        jobs: HashMap<u64, (LocalFuture, Arc<JobWake>)>,
    }
    ::std::thread_local! {
        static WORKER: ::std::cell::RefCell<Option<Worker>> = const { ::std::cell::RefCell::new(None) };
    }
    fn poll_work() -> bool {
        let job = WORK.lock().unwrap().jobs.pop_front();
        if let Some(job) = job {
            let future = job();
            WORKER.with(|slot| {
                let mut slot = slot.borrow_mut();
                let worker = slot.as_mut().unwrap();
                let id = worker.next_id;
                worker.next_id += 1;
                let signal = Arc::new(JobWake { id, ready: worker.ready.clone(), queued: AtomicBool::new(false) });
                Waker::from(signal.clone()).wake();
                worker.jobs.insert(id, (future, signal));
            });
        }
        let next = WORKER.with(|slot| {
            let mut slot = slot.borrow_mut();
            let worker = slot.as_mut().unwrap();
            let mut queue = worker.ready.queue.lock().unwrap();
            while let Some(id) = queue.pop_front() {
                if let Some(job) = worker.jobs.remove(&id) { return Some(job); }
            }
            None
        });
        let Some((mut future, signal)) = next else { return false; };
        signal.queued.store(false, Ordering::Release);
        let waker = Waker::from(signal.clone());
        if future.as_mut().poll(&mut Context::from_waker(&waker)).is_pending() {
            WORKER.with(|slot| slot.borrow_mut().as_mut().unwrap().jobs.insert(signal.id, (future, signal)));
        }
        true
    }

    fn run_worker(started: ::std::sync::mpsc::Sender<::std::thread::Thread>) {
        let thread = ::std::thread::current();
        WORKER.with(|slot| {
            *slot.borrow_mut() = Some(Worker {
                ready: Arc::new(Ready { thread: thread.clone(), queue: Mutex::new(VecDeque::new()) }),
                next_id: 0,
                jobs: HashMap::new(),
            });
        });
        started.send(thread).unwrap();
        while !STOP_WORKERS.load(Ordering::Acquire) {
            if !poll_work() { park_worker(); }
        }
    }
    fn worker_count() -> usize {
        ::std::thread::available_parallelism().map_or(2, |n| n.get().max(2))
    }
    pub(super) fn spawn<T, F, Fut>(body: F) -> Task<T>
    where T: Send + 'static, F: FnOnce() -> Fut + Send + 'static, Fut: Future<Output = T> + 'static {
        WORKERS.get_or_init(start_workers);
        let task = receipt();
        let state = task.state.clone();
        let worker = {
            let mut work = WORK.lock().unwrap();
            work.jobs.push_back(Box::new(move || Box::pin(async move {
                complete(state, catch_future(body()).await);
            })));
            work.idle.pop()
        };
        if let Some(thread) = worker { thread.unpark(); }
        task
    }

    struct ThreadWake(::std::thread::Thread);
    impl ::std::task::Wake for ThreadWake {
        fn wake(self: Arc<Self>) { self.0.unpark(); }
        fn wake_by_ref(self: &Arc<Self>) { self.0.unpark(); }
    }
    pub(super) fn execute<F: Future>(future: F) -> F::Output {
        let mut future = Box::pin(future);
        let waker = Waker::from(Arc::new(ThreadWake(::std::thread::current())));
        let mut cx = Context::from_waker(&waker);
        let worker = WORKER.with(|slot| slot.borrow().is_some());
        loop {
            if let Poll::Ready(value) = future.as_mut().poll(&mut cx) { return value; }
            if worker {
                if !poll_work() { park_worker(); }
            } else {
                ::std::thread::park();
            }
        }
    }
    fn start_workers() -> WorkerPool {
        let count = worker_count();
        // Tokio owns the OS workers. Each blocking worker services many lightweight
        // futures and joins after all emitted tasks have completed.
        let runtime = ::tokio::runtime::Builder::new_multi_thread().worker_threads(2).max_blocking_threads(count).build().unwrap();
        let (started, workers) = ::std::sync::mpsc::channel();
        let handles: Vec<_> = (0..count).map(|_| {
            let started = started.clone();
            runtime.spawn_blocking(move || run_worker(started))
        }).collect();
        let threads = workers.iter().take(count).collect();
        let join = move || {
            for handle in handles { runtime.block_on(handle).unwrap(); }
        };
        WorkerPool { threads, join: Mutex::new(Some(Box::new(join))) }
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
                '__zr_blk_1: for n in (&(vec![1, 2])).iter() {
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
            '__zr_blk_2: {
                '__zr_blk_3: for n in (&(vec![1, 2])).iter() {
                    if (*n) > 1 {
                        break '__zr_blk_2 Some((*n));
                    }
                }
                break '__zr_blk_2 None;
            }
        })
    };
    let (bValue, _bErr) = (match (b).wait().await { ::std::result::Result::Ok(__zr_value_4) => (Some(__zr_value_4), None), ::std::result::Result::Err(__zr_error_5) => (None, Some(__zr_error_5)) });
    println!("{}", (bValue).as_ref().and_then(|v| v.as_ref()).map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let c: crate::zr_rt::Task<i32> = {
        crate::zr_rt::thread(move || async move {
            '__zr_blk_6: {
                if true {
                    break '__zr_blk_6 3;
                } else {
                    break '__zr_blk_6 4;
                }
            }
        })
    };
    let (cValue, _cErr) = (match (c).wait_copy().await { ::std::result::Result::Ok(__zr_value_7) => (Some(__zr_value_7), None), ::std::result::Result::Err(__zr_error_8) => (None, Some(__zr_error_8)) });
    println!("{}", (cValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let partial: crate::zr_rt::Task<Option<i32>> = {
        crate::zr_rt::thread(move || async move {
            '__zr_blk_9: {
                if false {
                    break '__zr_blk_9 Some(9);
                }
                break '__zr_blk_9 None;
            }
        })
    };
    let (partialValue, _partialErr) = (match (partial).wait().await { ::std::result::Result::Ok(__zr_value_10) => (Some(__zr_value_10), None), ::std::result::Result::Err(__zr_error_11) => (None, Some(__zr_error_11)) });
    println!("{}", (partialValue).as_ref().and_then(|v| v.as_ref()).map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let found: crate::zr_rt::Task<Option<i32>> = {
        crate::zr_rt::thread(move || async move {
            '__zr_blk_12: {
                '__zr_blk_13: for n in (&(vec![1, 2])).iter() {
                    if (*n) > 1 {
                        break '__zr_blk_12 Some((*n));
                    }
                }
                break '__zr_blk_12 None;
            }
        })
    };
    let (foundValue, _foundErr) = (match (found).wait().await { ::std::result::Result::Ok(__zr_value_14) => (Some(__zr_value_14), None), ::std::result::Result::Err(__zr_error_15) => (None, Some(__zr_error_15)) });
    println!("{}", (foundValue).as_ref().and_then(|v| v.as_ref()).map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let missing: crate::zr_rt::Task<Option<i32>> = {
        crate::zr_rt::thread(move || async move {
            '__zr_blk_16: {
                '__zr_blk_17: for n in (&(vec![1, 2])).iter() {
                    if (*n) > 9 {
                        break '__zr_blk_16 Some((*n));
                    }
                }
                break '__zr_blk_16 None;
            }
        })
    };
    let (missingValue, _missingErr) = (match (missing).wait().await { ::std::result::Result::Ok(__zr_value_18) => (Some(__zr_value_18), None), ::std::result::Result::Err(__zr_error_19) => (None, Some(__zr_error_19)) });
    println!("{}", (missingValue).as_ref().and_then(|v| v.as_ref()).map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let cloned: crate::zr_rt::Task<i32> = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_20: {
                break '__zr_blk_20 value();
            }
        })
    };
    let receipt: crate::zr_rt::Task<i32> = (*(&cloned)).clone();
    let _ = (receipt).wait_copy().await;
    inspect(&{
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_21: {
                break '__zr_blk_21 value();
            }
        })
    });
    let mut old: crate::zr_rt::Task<i32> = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_22: {
                break '__zr_blk_22 value();
            }
        })
    };
    old = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_23: {
                break '__zr_blk_23 value();
            }
        })
    };
    let _ = (old).wait_copy().await;
    let original: crate::zr_rt::Task<i32> = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_24: {
                break '__zr_blk_24 value();
            }
        })
    };
    let alias: crate::zr_rt::Task<i32> = original;
    let _ = (alias).wait_copy().await;
    let ignored: crate::zr_rt::Task<i32> = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_25: {
                break '__zr_blk_25 value();
            }
        })
    };
    inspect(&ignored);
    let child: crate::zr_rt::Task<i32> = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_26: {
                break '__zr_blk_26 value();
            }
        })
    };
    let parent: crate::zr_rt::Task<()> = {
        let mut __zr_capture_27 = child;
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_28: {
                let _ = (__zr_capture_27).wait_copy().await;
            }
        })
    };
    let _ = (parent).wait().await;
    let handled: crate::zr_rt::Task<i32> = {
        crate::zr_rt::spawn(move || async move {
            match crate::zr_rt::catch_future(async {
                '__zr_blk_30: {
                    break '__zr_blk_30 value();
                }
            }).await {
                Ok(__zr_tmp_31) => {
                    __zr_tmp_31
                },
                Err(__zr_tmp_32) => {
                    let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_32.as_ref()) };
                    '__zr_blk_30: {
                        break '__zr_blk_30 0;
                    }
                },
            }
        })
    };
    inspect(&handled);
}
