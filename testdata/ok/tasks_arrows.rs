#![forbid(unsafe_code)]
// Generado por zer desde tasks_arrows.zr. No editar.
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

fn launch(f: impl FnOnce() -> String + Send + Sync + 'static) -> crate::zr_rt::Task<String> {
    return {
        let mut __zr_capture_0 = ::std::boxed::Box::new(f);
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_1: {
                break '__zr_blk_1 (__zr_capture_0)();
            }
        })
    };
}

fn failValue() -> i32 {
    crate::zr_rt::fail(&("value failure").to_string());
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let recovered: ::std::boxed::Box<dyn Fn() -> i32 + Send + Sync + '_> = (::std::boxed::Box::new(move || {
        enum __zr_flow_2<Value, Exit0> {
            Value(Value),
            Exit0(Exit0),
        }
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_2<(), i32> {
            __zr_flow_2::Value({
                return __zr_flow_2::Exit0(failValue());
            })
        })) {
            Ok(__zr_flow_2::Value(__zr_tmp_3)) => {
                unreachable!()
            },
            Ok(__zr_flow_2::Exit0(__zr_tmp_3)) => {
                return __zr_tmp_3;
            },
            Err(__zr_tmp_4) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_4.as_ref()) };
                return 21;
            },
        }
    }) as ::std::boxed::Box<dyn Fn() -> i32 + Send + Sync>);
    let recovery: crate::zr_rt::Task<i32> = {
        let mut __zr_capture_5 = recovered;
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_6: {
                break '__zr_blk_6 (__zr_capture_5)();
            }
        })
    };
    let (recoveryValue, _recoveryErr) = (match (recovery).wait_copy().await { ::std::result::Result::Ok(__zr_value_7) => (Some(__zr_value_7), None), ::std::result::Result::Err(__zr_error_8) => (None, Some(__zr_error_8)) });
    println!("{}", (recoveryValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let safe: ::std::boxed::Box<dyn Fn() -> () + Send + Sync + '_> = (::std::boxed::Box::new(move || {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            crate::zr_rt::fail(&("handled arrow").to_string());
        })) {
            Ok(__zr_tmp_10) => {
                __zr_tmp_10
            },
            Err(__zr_tmp_11) => {
                let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_11.as_ref()) };
            },
        }
    }) as ::std::boxed::Box<dyn Fn() -> () + Send + Sync>);
    {
        let mut __zr_capture_12 = safe;
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_13: {
                (__zr_capture_12)();
                break '__zr_blk_13;
            }
        })
    };
    let orphan: ::std::boxed::Box<dyn Fn() -> () + Send + Sync + '_> = (::std::boxed::Box::new(move || {
    }) as ::std::boxed::Box<dyn Fn() -> () + Send + Sync>);
    {
        let mut __zr_capture_14 = orphan;
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_15: {
                (__zr_capture_14)();
                break '__zr_blk_15;
            }
        })
    };
    let seed: i32 = 20;
    let start: ::std::boxed::Box<dyn Fn() -> crate::zr_rt::Task<i32> + Send + Sync + '_> = ::std::boxed::Box::new(|| {
        let mut __zr_capture_16 = seed;
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_17: {
                break '__zr_blk_17 __zr_capture_16;
            }
        })
    });
    let first: crate::zr_rt::Task<i32> = (start)();
    let second: crate::zr_rt::Task<i32> = (start)();
    let (firstValue, firstErr) = (match (first).wait_copy().await { ::std::result::Result::Ok(__zr_value_18) => (Some(__zr_value_18), None), ::std::result::Result::Err(__zr_error_19) => (None, Some(__zr_error_19)) });
    let (secondValue, secondErr) = (match (second).wait_copy().await { ::std::result::Result::Ok(__zr_value_20) => (Some(__zr_value_20), None), ::std::result::Result::Err(__zr_error_21) => (None, Some(__zr_error_21)) });
    if !(firstErr).is_some() && !(secondErr).is_some() {
        println!("{}", (firstValue).unwrap() + (secondValue).unwrap());
    }
    let g: ::std::boxed::Box<dyn Fn(i32) -> i32 + Send + Sync + '_> = (::std::boxed::Box::new(move |x: i32| x + 1) as ::std::boxed::Box<dyn Fn(i32) -> i32 + Send + Sync>);
    let t: crate::zr_rt::Task<i32> = {
        let mut __zr_capture_22 = g;
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_23: {
                break '__zr_blk_23 (__zr_capture_22)(1);
            }
        })
    };
    let (tValue, _tErr) = (match (t).wait_copy().await { ::std::result::Result::Ok(__zr_value_24) => (Some(__zr_value_24), None), ::std::result::Result::Err(__zr_error_25) => (None, Some(__zr_error_25)) });
    println!("{}", (tValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let content: String = String::from("owned");
    let read: ::std::boxed::Box<dyn Fn() -> () + Send + Sync + '_> = (::std::boxed::Box::new(move || {
        println!("{}", content);
    }) as ::std::boxed::Box<dyn Fn() -> () + Send + Sync>);
    let literal: crate::zr_rt::Task<i32> = {
        let mut __zr_capture_26 = read;
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_27: {
                (__zr_capture_26)();
                break '__zr_blk_27 3;
            }
        })
    };
    let (literalValue, _literalErr) = (match (literal).wait_copy().await { ::std::result::Result::Ok(__zr_value_28) => (Some(__zr_value_28), None), ::std::result::Result::Err(__zr_error_29) => (None, Some(__zr_error_29)) });
    println!("{}", (literalValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let other: String = String::from("direct");
    let consume: ::std::boxed::Box<dyn FnOnce() -> String + Send + Sync + '_> = (::std::boxed::Box::new(move || other) as ::std::boxed::Box<dyn FnOnce() -> String + Send + Sync>);
    let once: crate::zr_rt::Task<String> = {
        let mut __zr_capture_30 = consume;
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_31: {
                break '__zr_blk_31 (__zr_capture_30)();
            }
        })
    };
    let (onceValue, _onceErr) = (match (once).wait().await { ::std::result::Result::Ok(__zr_value_32) => (Some(__zr_value_32), None), ::std::result::Result::Err(__zr_error_33) => (None, Some(__zr_error_33)) });
    println!("{}", (onceValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let token: String = String::from("parameter");
    let take: ::std::boxed::Box<dyn FnOnce() -> String + Send + Sync + '_> = (::std::boxed::Box::new(move || token) as ::std::boxed::Box<dyn FnOnce() -> String + Send + Sync>);
    let passed: crate::zr_rt::Task<String> = launch(take);
    let (passedValue, _passedErr) = (match (passed).wait().await { ::std::result::Result::Ok(__zr_value_34) => (Some(__zr_value_34), None), ::std::result::Result::Err(__zr_error_35) => (None, Some(__zr_error_35)) });
    println!("{}", (passedValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let mut n: i32 = 4;
    let mut mutate: ::std::boxed::Box<dyn FnMut() -> i32 + Send + Sync + '_> = (::std::boxed::Box::new(move || {
        n += 1;
        return n;
    }) as ::std::boxed::Box<dyn FnMut() -> i32 + Send + Sync>);
    let change: crate::zr_rt::Task<i32> = {
        let mut __zr_capture_36 = mutate;
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_37: {
                break '__zr_blk_37 (__zr_capture_36)();
            }
        })
    };
    let (changeValue, _changeErr) = (match (change).wait_copy().await { ::std::result::Result::Ok(__zr_value_38) => (Some(__zr_value_38), None), ::std::result::Result::Err(__zr_error_39) => (None, Some(__zr_error_39)) });
    println!("{}", (changeValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let maker: crate::zr_rt::Task<::std::boxed::Box<dyn Fn(i32) -> i32 + Send + Sync>> = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_40: {
                let base: i32 = 6;
                break '__zr_blk_40 (::std::boxed::Box::new(move |x: i32| x + base) as ::std::boxed::Box<dyn Fn(i32) -> i32 + Send + Sync>);
            }
        })
    };
    let (add, makeErr) = (match (maker).wait().await { ::std::result::Result::Ok(__zr_value_41) => (Some(__zr_value_41), None), ::std::result::Result::Err(__zr_error_42) => (None, Some(__zr_error_42)) });
    if !(makeErr).is_some() {
        println!("{}", ((add).as_ref().unwrap())(1));
    }
    let nested: crate::zr_rt::Task<::std::boxed::Box<dyn Fn() -> () + Send + Sync>> = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_43: {
                let child: crate::zr_rt::Task<::std::boxed::Box<dyn Fn() -> () + Send + Sync>> = {
                    crate::zr_rt::spawn(move || async move {
                        '__zr_blk_44: {
                            let prefix: String = String::from("nested");
                            break '__zr_blk_44 (::std::boxed::Box::new(move || {
                                println!("{}", prefix);
                            }) as ::std::boxed::Box<dyn Fn() -> () + Send + Sync>);
                        }
                    })
                };
                let (joined, joinErr) = (match (child).wait().await { ::std::result::Result::Ok(__zr_value_45) => (Some(__zr_value_45), None), ::std::result::Result::Err(__zr_error_46) => (None, Some(__zr_error_46)) });
                if (joinErr).is_some() {
                    crate::zr_rt::fail(&((joinErr).as_ref().unwrap()).to_string());
                }
                break '__zr_blk_43 (joined).unwrap();
            }
        })
    };
    let (show, showErr) = (match (nested).wait().await { ::std::result::Result::Ok(__zr_value_47) => (Some(__zr_value_47), None), ::std::result::Result::Err(__zr_error_48) => (None, Some(__zr_error_48)) });
    if !(showErr).is_some() {
        ((show).as_ref().unwrap())();
    }
    let scope: crate::zr_rt::Task<i32> = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_49: {
                let f: ::std::boxed::Box<dyn Fn() -> i32 + Send + Sync + '_> = ::std::boxed::Box::new(|| {
                    let mut __zr_pending_52: ::std::option::Option<()> = ::std::option::Option::None;
                    enum __zr_flow_53<Value, Exit0> {
                        Value(Value),
                        Exit0(Exit0),
                    }
                    let __zr_once_56 = crate::zr_rt::Once;
                    let mut __zr_result_57 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_53<(), i32> {
                        ::std::mem::drop(__zr_once_56);
                        __zr_flow_53::Value({
                            __zr_pending_52 = ::std::option::Option::Some(());
                            return __zr_flow_53::Exit0(8);
                        })
                    }));
                    let __zr_failed_58 = __zr_result_57.is_err();
                    let mut __zr_cleanup_result_59: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                    if let ::std::option::Option::Some(()) = __zr_pending_52.take() {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_59, __zr_failed_58, || {
                            println!("arrow defer");
                        });
                    }
                    if let ::std::result::Result::Err(__zr_cleanup_failure_60) = __zr_cleanup_result_59 { __zr_result_57 = ::std::result::Result::Err(__zr_cleanup_failure_60); }
                    match __zr_result_57 {
                        Ok(__zr_flow_53::Value(__zr_tmp_54)) => {
                            unreachable!()
                        },
                        Ok(__zr_flow_53::Exit0(__zr_tmp_54)) => {
                            return __zr_tmp_54;
                        },
                        Err(__zr_tmp_55) => {
                            ::std::panic::resume_unwind(__zr_tmp_55)
                        },
                    }
                });
                break '__zr_blk_49 (f)();
            }
        })
    };
    let (scopeValue, _scopeErr) = (match (scope).wait_copy().await { ::std::result::Result::Ok(__zr_value_61) => (Some(__zr_value_61), None), ::std::result::Result::Err(__zr_error_62) => (None, Some(__zr_error_62)) });
    println!("{}", (scopeValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}
