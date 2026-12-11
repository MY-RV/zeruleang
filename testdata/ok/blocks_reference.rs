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
    pub(super) fn is_arithmetic_origin(payload: &(dyn ::std::any::Any + Send), origin: u64) -> bool {
        let native = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied());
        PANIC_ORIGIN.with(|p| p.get()) == Some(origin) && native.is_some_and(|message| {
            message.starts_with("attempt to ") && (message.ends_with("with overflow") || message.ends_with("by zero") || message.ends_with("divisor of zero"))
        })
    }
    pub(super) struct Failure { pub message: ::std::string::String }
    pub(super) fn fail(message: &str) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string() })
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
        let origin = PANIC_ORIGIN.with(|p| p.get());
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(action)) {
            Err(error) if !original_failure => *result = Err(error),
            _ => { if original_failure || result.is_err() { PANIC_ORIGIN.with(|p| p.set(origin)); } }
        }
    }
    pub(super) async fn cleanup_async<T>(result: &mut Result<T, Box<dyn ::std::any::Any + Send>>, original_failure: bool, action: impl Future<Output = ()>) {
        let origin = PANIC_ORIGIN.with(|p| p.get());
        match catch_future(action).await {
            Err(error) if !original_failure => *result = Err(error),
            _ => { if original_failure || result.is_err() { PANIC_ORIGIN.with(|p| p.set(origin)); } }
        }
    }
}

fn dobla(n: i8) -> i8 {
    let __zr_call_origin_2 = crate::zr_rt::arrow_origin();
    let __zr_origin_3 = crate::zr_rt::Origin::enter(__zr_call_origin_2);
    return n * 2i8;
}

fn __zr_checked_0(n: i8, __zr_origin_param_1: u64) -> i8 {
    let __zr_call_origin_4 = Some(__zr_origin_param_1);
    let __zr_origin_5 = crate::zr_rt::Origin::enter(__zr_call_origin_4);
    return n * 2i8;
}

fn zero() -> i32 {
    let __zr_call_origin_6 = crate::zr_rt::arrow_origin();
    let __zr_origin_7 = crate::zr_rt::Origin::enter(__zr_call_origin_6);
    return 0;
}

fn answer() -> i32 {
    let __zr_call_origin_8 = crate::zr_rt::arrow_origin();
    let __zr_origin_9 = crate::zr_rt::Origin::enter(__zr_call_origin_8);
    return 42;
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let __zr_call_origin_10 = crate::zr_rt::arrow_origin();
    let __zr_origin_11 = crate::zr_rt::Origin::enter(__zr_call_origin_10);
    let mut __zr_live_14: crate::zr_rt::Live<Vec<Vec<i32>>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_15: crate::zr_rt::Live<bool> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_16: crate::zr_rt::Live<bool> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_17: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_18: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_19: crate::zr_rt::Live<String> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_20: crate::zr_rt::Live<Option<String>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_21: crate::zr_rt::Live<Option<i64>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_22: crate::zr_rt::Live<i32> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_23: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_24: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_25: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_26: crate::zr_rt::Live<Option<ZrError>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_27: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_28: crate::zr_rt::Live<Option<ZrError>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_29: crate::zr_rt::Live<Option<i8>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_30: crate::zr_rt::Live<Option<ZrError>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_31: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_32: crate::zr_rt::Live<Option<ZrError>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_33: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_34: crate::zr_rt::Live<crate::zr_rt::Task<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_35: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_36: crate::zr_rt::Live<Option<ZrError>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_37: crate::zr_rt::Live<crate::zr_rt::Task<Option<i32>>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_38: crate::zr_rt::Live<Option<Option<i32>>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_39: crate::zr_rt::Live<Option<ZrError>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_40: crate::zr_rt::Live<Option<i32>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_live_41: crate::zr_rt::Live<crate::zr_rt::Task<()>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_pending_44: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
    let mut __zr_scope_45 = crate::zr_rt::Scope::new((__zr_pending_44,), |__zr_state_46, __zr_original_failure_47| {
        let mut __zr_cleanup_result_48: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
        if let ::std::option::Option::Some((mut __zr_deferred_13,)) = __zr_state_46.0.take() {
            crate::zr_rt::cleanup(&mut __zr_cleanup_result_48, __zr_original_failure_47, || {
                let mut __zr_deferred_13 = __zr_deferred_13;
                let __zr_origin_49 = crate::zr_rt::Origin::enter(__zr_deferred_13);
                {
                    crate::zr_rt::spawn(move || async move {
                        '__zr_blk_50: {
                            break '__zr_blk_50 answer();
                        }
                    })
                };
            });
        }
        __zr_cleanup_result_48.err()
    });
    let mut __zr_result_139 = crate::zr_rt::catch_future(async {
        __zr_live_14.0 = ::std::option::Option::Some(vec![vec![1, 2], vec![3, 4]]);
        __zr_live_15.0 = ::std::option::Option::Some((match {
            '__zr_blk_53: {
                '__zr_blk_54: for r in (&((*__zr_live_14))).iter() {
                    '__zr_blk_55: for c in (r).iter() {
                        if (*c) == 3 {
                            break '__zr_blk_53 Some(true);
                        }
                    }
                }
                break '__zr_blk_53 None;
            }
        } { Some(__zr_tmp_52) => __zr_tmp_52, None => false }));
        __zr_live_16.0 = ::std::option::Option::Some((match {
            '__zr_blk_57: {
                '__zr_blk_58: for r in (&((*__zr_live_14))).iter() {
                    break '__zr_blk_57 ({
                        '__zr_blk_59: {
                            '__zr_blk_60: for c in (r).iter() {
                                break '__zr_blk_59 ({
                                    '__zr_blk_61: {
                                        if (*c) == 3 {
                                            break '__zr_blk_61 Some(true);
                                        }
                                        break '__zr_blk_61 None;
                                    }
                                });
                            }
                            break '__zr_blk_59 None;
                        }
                    });
                }
                break '__zr_blk_57 None;
            }
        } { Some(__zr_tmp_56) => __zr_tmp_56, None => false }));
        println!("{} {}", (*__zr_live_15), (*__zr_live_16));
        __zr_live_17.0 = ::std::option::Option::Some({
            '__zr_blk_62: {
                '__zr_blk_63: for v in (&(vec![1, 8, 9])).iter() {
                    if (*v) > 5 {
                        break '__zr_blk_62 Some((*v));
                    }
                }
                break '__zr_blk_62 None;
            }
        });
        __zr_live_18.0 = ::std::option::Option::Some({
            '__zr_blk_64: {
                '__zr_blk_65: for v in (&(vec![1, 2])).iter() {
                    if (*v) == 1 {
                        break '__zr_blk_65;
                    }
                    break '__zr_blk_64 Some((*v));
                }
                break '__zr_blk_64 None;
            }
        });
        println!("{} {}", ((*__zr_live_17)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), ((*__zr_live_18)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        __zr_live_19.0 = ::std::option::Option::Some({
            '__zr_blk_66: {
                if true {
                    break '__zr_blk_66 String::from("yes");
                } else {
                    break '__zr_blk_66 String::from("no");
                }
            }
        });
        __zr_live_20.0 = ::std::option::Option::Some({
            '__zr_blk_67: {
                if false {
                    break '__zr_blk_67 Some(String::from("yes"));
                }
                break '__zr_blk_67 None;
            }
        });
        println!("{} {}", (*__zr_live_19), ((*__zr_live_20)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        __zr_live_21.0 = ::std::option::Option::Some({
            '__zr_blk_68: {
                '__zr_blk_69: for n in (&(vec![1])).iter() {
                    if true {
                        break '__zr_blk_68 Some(7i64);
                    } else {
                        break '__zr_blk_68 Some(8i64);
                    }
                }
                break '__zr_blk_68 None;
            }
        });
        println!("{}", ((*__zr_live_21)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        __zr_live_22.0 = ::std::option::Option::Some({
            '__zr_blk_70: {
                '__zr_blk_71: loop {
                    break '__zr_blk_70 6;
                }
            }
        });
        println!("{}", (*__zr_live_22) + 1);
        __zr_live_23.0 = ::std::option::Option::Some({
            '__zr_blk_72: {
                if true {
                    break '__zr_blk_72 Some(answer());
                }
                break '__zr_blk_72 None;
            }
        });
        println!("{}", ((*__zr_live_23)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        __zr_live_24.0 = ::std::option::Option::Some({
            '__zr_blk_73: {
                if true {
                    enum __zr_flow_74<Value, Exit0> {
                        Value(Value),
                        Exit0(Exit0),
                    }
                    match crate::zr_rt::catch_future(async {
                        __zr_flow_74::<(), Option<i32>>::Value({
                            return __zr_flow_74::Exit0(Some(10 / zero()));
                        })
                    }).await {
                        Ok(__zr_flow_74::Value(__zr_tmp_75)) => {
                            unreachable!()
                        },
                        Ok(__zr_flow_74::Exit0(__zr_tmp_75)) => {
                            break '__zr_blk_73 __zr_tmp_75;
                        },
                        Err(__zr_tmp_76) => {
                            let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_76.as_ref()) };
                            break '__zr_blk_73 Some(9);
                        },
                    }
                }
                break '__zr_blk_73 None;
            }
        });
        println!("{}", ((*__zr_live_24)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        let (__zr_tmp_77, __zr_tmp_78) = {
            '__zr_blk_79: {
                if true {
                    enum __zr_flow_80<Value, Exit0> {
                        Value(Value),
                        Exit0(Exit0),
                    }
                    match crate::zr_rt::catch_future(async {
                        __zr_flow_80::<(), (Option<i32>, Option<ZrError>)>::Value({
                            return __zr_flow_80::Exit0((Some(10 / zero()), None));
                        })
                    }).await {
                        Ok(__zr_flow_80::Value(__zr_tmp_81)) => {
                            unreachable!()
                        },
                        Ok(__zr_flow_80::Exit0(__zr_tmp_81)) => {
                            break '__zr_blk_79 __zr_tmp_81;
                        },
                        Err(__zr_tmp_82) => {
                            let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_82.as_ref()) };
                            break '__zr_blk_79 (None, Some(ZrError { msg: ("division").to_string() }));
                        },
                    }
                } else {
                    enum __zr_flow_83<Value, Exit0> {
                        Value(Value),
                        Exit0(Exit0),
                    }
                    match crate::zr_rt::catch_future(async {
                        __zr_flow_83::<(), (Option<i32>, Option<ZrError>)>::Value({
                            return __zr_flow_83::Exit0((None, Some(ZrError { msg: ("no match").to_string() })));
                        })
                    }).await {
                        Ok(__zr_flow_83::Value(__zr_tmp_84)) => {
                            unreachable!()
                        },
                        Ok(__zr_flow_83::Exit0(__zr_tmp_84)) => {
                            break '__zr_blk_79 __zr_tmp_84;
                        },
                        Err(__zr_tmp_85) => {
                            let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_85.as_ref()) };
                            break '__zr_blk_79 (None, Some(ZrError { msg: ("division").to_string() }));
                        },
                    }
                }
            }
        };
        __zr_live_25.0 = ::std::option::Option::Some(__zr_tmp_77);
        __zr_live_26.0 = ::std::option::Option::Some(__zr_tmp_78);
        if ((*__zr_live_26)).is_some() {
            println!("{}", ((*__zr_live_26)).as_ref().unwrap());
        } else {
            println!("{}", ((*__zr_live_25)).unwrap() + 1);
        }
        let (__zr_tmp_86, __zr_tmp_87) = {
            '__zr_blk_88: {
                if false {
                    break '__zr_blk_88 (Some(1), Some(ZrError { msg: ("x").to_string() }));
                } else {
                    break '__zr_blk_88 (None, None);
                }
            }
        };
        __zr_live_27.0 = ::std::option::Option::Some(__zr_tmp_86);
        __zr_live_28.0 = ::std::option::Option::Some(__zr_tmp_87);
        println!("{} {}", ((*__zr_live_27)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), ((*__zr_live_28)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        let (__zr_tmp_89, __zr_tmp_90) = (match {
            let __zr_origin_91 = crate::zr_rt::origin();
            match crate::zr_rt::catch_future(async {
                let __zr_origin_93 = crate::zr_rt::Origin::enter(Some(__zr_origin_91));
                '__zr_blk_94: {
                    break '__zr_blk_94 __zr_checked_0(100i8, __zr_origin_91);
                }
            }).await {
                Ok(__zr_tmp_95) => {
                    ::std::result::Result::Ok(__zr_tmp_95)
                },
                Err(__zr_tmp_96) => {
                    if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_96.as_ref(), __zr_origin_91) { ::std::panic::resume_unwind(__zr_tmp_96); }
                    ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_96.as_ref()) })
                },
            }
        } { ::std::result::Result::Ok(__zr_value_97) => (Some(__zr_value_97), None), ::std::result::Result::Err(__zr_error_98) => (None, Some(__zr_error_98)) });
        __zr_live_29.0 = ::std::option::Option::Some(__zr_tmp_89);
        __zr_live_30.0 = ::std::option::Option::Some(__zr_tmp_90);
        println!("{} {}", ((*__zr_live_29)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), ((*__zr_live_30)).is_some());
        let (__zr_tmp_99, __zr_tmp_100) = (match {
            let __zr_origin_101 = crate::zr_rt::origin();
            match crate::zr_rt::catch_future(async {
                let __zr_origin_103 = crate::zr_rt::Origin::enter(Some(__zr_origin_101));
                '__zr_blk_104: {
                    break '__zr_blk_104 4;
                }
            }).await {
                Ok(__zr_tmp_105) => {
                    ::std::result::Result::Ok(__zr_tmp_105)
                },
                Err(__zr_tmp_106) => {
                    if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_106.as_ref(), __zr_origin_101) { ::std::panic::resume_unwind(__zr_tmp_106); }
                    ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_106.as_ref()) })
                },
            }
        } { ::std::result::Result::Ok(__zr_value_107) => (Some(__zr_value_107), None), ::std::result::Result::Err(__zr_error_108) => (None, Some(__zr_error_108)) });
        __zr_live_31.0 = ::std::option::Option::Some(__zr_tmp_99);
        __zr_live_32.0 = ::std::option::Option::Some(__zr_tmp_100);
        println!("{} {}", ((*__zr_live_31)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), ((*__zr_live_32)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        __zr_live_33.0 = ::std::option::Option::Some(('__zr_blk_109: {
match 2 {
    1 => {
        break '__zr_blk_109 Some(10);
    },
    _ => {
        break '__zr_blk_109 None;
    },
}
}));
        println!("{}", (match (*__zr_live_33) { Some(__zr_tmp_110) => __zr_tmp_110, None => 5 }));
        __zr_live_34.0 = ::std::option::Option::Some({
            crate::zr_rt::spawn(move || async move {
                '__zr_blk_111: {
                    break '__zr_blk_111 12;
                }
            })
        });
        let (__zr_tmp_112, __zr_tmp_113) = (match ((*__zr_live_34)).wait_copy().await { ::std::result::Result::Ok(__zr_value_114) => (Some(__zr_value_114), None), ::std::result::Result::Err(__zr_error_115) => (None, Some(__zr_error_115)) });
        __zr_live_35.0 = ::std::option::Option::Some(__zr_tmp_112);
        __zr_live_36.0 = ::std::option::Option::Some(__zr_tmp_113);
        println!("{}", ((*__zr_live_35)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        __zr_live_37.0 = ::std::option::Option::Some({
            crate::zr_rt::spawn(move || async move {
                '__zr_blk_116: {
                    if false {
                        break '__zr_blk_116 Some(7);
                    }
                    break '__zr_blk_116 None;
                }
            })
        });
        let (__zr_tmp_117, __zr_tmp_118) = (match (__zr_live_37.0.take().unwrap()).wait().await { ::std::result::Result::Ok(__zr_value_119) => (Some(__zr_value_119), None), ::std::result::Result::Err(__zr_error_120) => (None, Some(__zr_error_120)) });
        __zr_live_38.0 = ::std::option::Option::Some(__zr_tmp_117);
        __zr_live_39.0 = ::std::option::Option::Some(__zr_tmp_118);
        println!("{}", ((*__zr_live_38)).as_ref().and_then(|v| v.as_ref()).map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        __zr_live_40.0 = ::std::option::Option::Some(None);
        println!("{}", ((match (*__zr_live_40) { Some(__zr_tmp_121) => Some(__zr_tmp_121), None => None })).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        let __zr_defer_origin_12 = __zr_call_origin_10;
        __zr_scope_45.state.0 = ::std::option::Option::Some((__zr_defer_origin_12,));
        __zr_live_41.0 = ::std::option::Option::Some({
            crate::zr_rt::spawn(move || async move {
                '__zr_blk_122: {
                    let mut __zr_pending_127: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                    let __zr_once_131 = crate::zr_rt::Once;
                    let mut __zr_result_132 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        ::std::mem::drop(__zr_once_131);
                        let __zr_defer_origin_123 = None;
                        __zr_pending_127 = ::std::option::Option::Some((__zr_defer_origin_123,));
                    }));
                    let __zr_failed_133 = __zr_result_132.is_err();
                    let mut __zr_cleanup_result_134: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                    if let ::std::option::Option::Some((mut __zr_deferred_124,)) = __zr_pending_127.take() {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_134, __zr_failed_133, || {
                            let mut __zr_deferred_124 = __zr_deferred_124;
                            let __zr_origin_135 = crate::zr_rt::Origin::enter(__zr_deferred_124);
                            answer();
                        });
                    }
                    if let ::std::result::Result::Err(__zr_cleanup_failure_136) = __zr_cleanup_result_134 { __zr_result_132 = ::std::result::Result::Err(__zr_cleanup_failure_136); }
                    match __zr_result_132 {
                        Ok(__zr_tmp_129) => {
                            __zr_tmp_129
                        },
                        Err(__zr_tmp_130) => {
                            ::std::panic::resume_unwind(__zr_tmp_130)
                        },
                    }
                }
            })
        });
        let _ = (__zr_live_41.0.take().unwrap()).wait().await;
    }).await;
    let __zr_failed_140 = __zr_result_139.is_err();
    if let ::std::option::Option::Some(__zr_cleanup_failure_141) = __zr_scope_45.finish(__zr_failed_140) { __zr_result_139 = ::std::result::Result::Err(__zr_cleanup_failure_141); }
    match __zr_result_139 {
        Ok(__zr_tmp_137) => {
            __zr_tmp_137
        },
        Err(__zr_tmp_138) => {
            ::std::panic::resume_unwind(__zr_tmp_138)
        },
    }
}
