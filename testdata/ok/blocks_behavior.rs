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

fn double(n: i8) -> i8 {
    let __zr_call_origin_4 = crate::zr_rt::arrow_origin();
    let __zr_origin_5 = crate::zr_rt::Origin::enter(__zr_call_origin_4);
    return n * 2i8;
}

fn __zr_checked_0(n: i8, __zr_origin_param_1: u64) -> i8 {
    let __zr_call_origin_6 = Some(__zr_origin_param_1);
    let __zr_origin_7 = crate::zr_rt::Origin::enter(__zr_call_origin_6);
    return n * 2i8;
}

fn indirect(n: i8) -> i8 {
    let __zr_call_origin_8 = crate::zr_rt::arrow_origin();
    let __zr_origin_9 = crate::zr_rt::Origin::enter(__zr_call_origin_8);
    return double(n);
}

fn __zr_checked_2(n: i8, __zr_origin_param_3: u64) -> i8 {
    let __zr_call_origin_10 = Some(__zr_origin_param_3);
    let __zr_origin_11 = crate::zr_rt::Origin::enter(__zr_call_origin_10);
    return double(n);
}

fn one() -> i32 {
    let __zr_call_origin_12 = crate::zr_rt::arrow_origin();
    let __zr_origin_13 = crate::zr_rt::Origin::enter(__zr_call_origin_12);
    return 1;
}

fn quiet() -> Option<i32> {
    let __zr_call_origin_14 = crate::zr_rt::arrow_origin();
    let __zr_origin_15 = crate::zr_rt::Origin::enter(__zr_call_origin_14);
    return None;
}

fn pair() -> (Option<i32>, Option<ZrError>) {
    let __zr_call_origin_16 = crate::zr_rt::arrow_origin();
    let __zr_origin_17 = crate::zr_rt::Origin::enter(__zr_call_origin_16);
    return (Some(2), None);
}

fn fallback() -> String {
    let __zr_call_origin_18 = crate::zr_rt::arrow_origin();
    let __zr_origin_19 = crate::zr_rt::Origin::enter(__zr_call_origin_18);
    println!("fallback");
    return String::from("other");
}

fn close() {
    let __zr_call_origin_20 = crate::zr_rt::arrow_origin();
    let __zr_origin_21 = crate::zr_rt::Origin::enter(__zr_call_origin_20);
    println!("closed");
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let __zr_call_origin_22 = crate::zr_rt::arrow_origin();
    let __zr_origin_23 = crate::zr_rt::Origin::enter(__zr_call_origin_22);
    let withDefer: i32 = {
        '__zr_blk_24: {
            let mut __zr_pending_29: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
            enum __zr_flow_30<Value, Exit0> {
                Value(Value),
                Exit0(Exit0),
            }
            let __zr_once_33 = crate::zr_rt::Once;
            let mut __zr_result_34 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_30<(), i32> {
                ::std::mem::drop(__zr_once_33);
                __zr_flow_30::Value({
                    let __zr_defer_origin_25 = __zr_call_origin_22;
                    __zr_pending_29 = ::std::option::Option::Some((__zr_defer_origin_25,));
                    return __zr_flow_30::Exit0(2);
                })
            }));
            let __zr_failed_35 = __zr_result_34.is_err();
            let mut __zr_cleanup_result_36: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some((mut __zr_deferred_26,)) = __zr_pending_29.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_36, __zr_failed_35, || {
                    let mut __zr_deferred_26 = __zr_deferred_26;
                    let __zr_origin_37 = crate::zr_rt::Origin::enter(__zr_deferred_26);
                    {
                        crate::zr_rt::spawn(move || async move {
                            match crate::zr_rt::catch_future(async {
                                '__zr_blk_39: {
                                    break '__zr_blk_39 one();
                                }
                            }).await {
                                Ok(__zr_tmp_40) => {
                                    __zr_tmp_40
                                },
                                Err(__zr_tmp_41) => {
                                    let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_41.as_ref()) };
                                    '__zr_blk_39: {
                                        break '__zr_blk_39 1;
                                    }
                                },
                            }
                        })
                    };
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_42) = __zr_cleanup_result_36 { __zr_result_34 = ::std::result::Result::Err(__zr_cleanup_failure_42); }
            match __zr_result_34 {
                Ok(__zr_flow_30::Value(__zr_tmp_31)) => {
                    unreachable!()
                },
                Ok(__zr_flow_30::Exit0(__zr_tmp_31)) => {
                    break '__zr_blk_24 __zr_tmp_31;
                },
                Err(__zr_tmp_32) => {
                    ::std::panic::resume_unwind(__zr_tmp_32)
                },
            }
        }
    };
    println!("{}", withDefer);
    let (partial, partialErr) = (match {
        let __zr_origin_43 = crate::zr_rt::origin();
        match crate::zr_rt::catch_future(async {
            let __zr_origin_45 = crate::zr_rt::Origin::enter(Some(__zr_origin_43));
            match crate::zr_rt::catch_future(async {
                '__zr_blk_47: {
                    break '__zr_blk_47 Some(__zr_checked_0(100i8, __zr_origin_43));
                }
            }).await {
                Ok(__zr_tmp_48) => {
                    __zr_tmp_48
                },
                Err(__zr_tmp_49) => {
                    let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_49.as_ref()) };
                    '__zr_blk_47: {
                        break '__zr_blk_47 None;
                    }
                },
            }
        }).await {
            Ok(__zr_tmp_50) => {
                ::std::result::Result::Ok(__zr_tmp_50)
            },
            Err(__zr_tmp_51) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_51.as_ref(), __zr_origin_43) { ::std::panic::resume_unwind(__zr_tmp_51); }
                ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_51.as_ref()) })
            },
        }
    } { ::std::result::Result::Ok(__zr_value_52) => (Some(__zr_value_52), None), ::std::result::Result::Err(__zr_error_53) => (None, Some(__zr_error_53)) });
    if !(partialErr).is_some() {
        println!("{} {}", ((partial).unwrap()).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (partialErr).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    }
    let (quietValue, quietErr) = (match {
        let __zr_origin_54 = crate::zr_rt::origin();
        match crate::zr_rt::catch_future(async {
            let __zr_origin_56 = crate::zr_rt::Origin::enter(Some(__zr_origin_54));
            '__zr_blk_57: {
                break '__zr_blk_57 quiet();
            }
        }).await {
            Ok(__zr_tmp_58) => {
                ::std::result::Result::Ok(__zr_tmp_58)
            },
            Err(__zr_tmp_59) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_59.as_ref(), __zr_origin_54) { ::std::panic::resume_unwind(__zr_tmp_59); }
                ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_59.as_ref()) })
            },
        }
    } { ::std::result::Result::Ok(__zr_value_60) => (Some(__zr_value_60), None), ::std::result::Result::Err(__zr_error_61) => (None, Some(__zr_error_61)) });
    if !(quietErr).is_some() {
        println!("{}", ((quietValue).unwrap()).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    }
    let (n, e) = (match {
        let __zr_origin_62 = crate::zr_rt::origin();
        match crate::zr_rt::catch_future(async {
            let __zr_origin_64 = crate::zr_rt::Origin::enter(Some(__zr_origin_62));
            '__zr_blk_65: {
                break '__zr_blk_65 __zr_checked_0(100i8, __zr_origin_62);
            }
        }).await {
            Ok(__zr_tmp_66) => {
                ::std::result::Result::Ok(__zr_tmp_66)
            },
            Err(__zr_tmp_67) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_67.as_ref(), __zr_origin_62) { ::std::panic::resume_unwind(__zr_tmp_67); }
                ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_67.as_ref()) })
            },
        }
    } { ::std::result::Result::Ok(__zr_value_68) => (Some(__zr_value_68), None), ::std::result::Result::Err(__zr_error_69) => (None, Some(__zr_error_69)) });
    println!("{} {}", (n).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (e).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    {
        match crate::zr_rt::catch_future(async {
            '__zr_blk_71: {
                let (a, b) = (match {
                    let __zr_origin_72 = crate::zr_rt::origin();
                    match crate::zr_rt::catch_future(async {
                        let __zr_origin_74 = crate::zr_rt::Origin::enter(Some(__zr_origin_72));
                        '__zr_blk_75: {
                            break '__zr_blk_75 double(100i8);
                        }
                    }).await {
                        Ok(__zr_tmp_76) => {
                            ::std::result::Result::Ok(__zr_tmp_76)
                        },
                        Err(__zr_tmp_77) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_77.as_ref(), __zr_origin_72) { ::std::panic::resume_unwind(__zr_tmp_77); }
                            ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_77.as_ref()) })
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_78) => (Some(__zr_value_78), None), ::std::result::Result::Err(__zr_error_79) => (None, Some(__zr_error_79)) });
                println!("{}", (a).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
                println!("{}", (b).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
            }
        }).await {
            Ok(__zr_tmp_80) => {
                __zr_tmp_80
            },
            Err(__zr_tmp_81) => {
                let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_81.as_ref()) };
                '__zr_blk_71: {
                    println!("expression escaped");
                }
            },
        }
    };
    {
        match crate::zr_rt::catch_future(async {
            '__zr_blk_83: {
                let (a, b) = (match {
                    let __zr_origin_84 = crate::zr_rt::origin();
                    match crate::zr_rt::catch_future(async {
                        let __zr_origin_86 = crate::zr_rt::Origin::enter(Some(__zr_origin_84));
                        '__zr_blk_87: {
                            break '__zr_blk_87 __zr_checked_2(100i8, __zr_origin_84);
                        }
                    }).await {
                        Ok(__zr_tmp_88) => {
                            ::std::result::Result::Ok(__zr_tmp_88)
                        },
                        Err(__zr_tmp_89) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_89.as_ref(), __zr_origin_84) { ::std::panic::resume_unwind(__zr_tmp_89); }
                            ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_89.as_ref()) })
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_90) => (Some(__zr_value_90), None), ::std::result::Result::Err(__zr_error_91) => (None, Some(__zr_error_91)) });
                println!("{}", (a).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
                println!("{}", (b).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
            }
        }).await {
            Ok(__zr_tmp_92) => {
                __zr_tmp_92
            },
            Err(__zr_tmp_93) => {
                let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_93.as_ref()) };
                '__zr_blk_83: {
                    println!("callee escaped");
                }
            },
        }
    };
    let (rescued, re) = (match {
        let __zr_origin_94 = crate::zr_rt::origin();
        match crate::zr_rt::catch_future(async {
            let __zr_origin_96 = crate::zr_rt::Origin::enter(Some(__zr_origin_94));
            match crate::zr_rt::catch_future(async {
                '__zr_blk_98: {
                    break '__zr_blk_98 __zr_checked_0(100i8, __zr_origin_94);
                }
            }).await {
                Ok(__zr_tmp_99) => {
                    __zr_tmp_99
                },
                Err(__zr_tmp_100) => {
                    let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_100.as_ref()) };
                    '__zr_blk_98: {
                        break '__zr_blk_98 8i8;
                    }
                },
            }
        }).await {
            Ok(__zr_tmp_101) => {
                ::std::result::Result::Ok(__zr_tmp_101)
            },
            Err(__zr_tmp_102) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_102.as_ref(), __zr_origin_94) { ::std::panic::resume_unwind(__zr_tmp_102); }
                ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_102.as_ref()) })
            },
        }
    } { ::std::result::Result::Ok(__zr_value_103) => (Some(__zr_value_103), None), ::std::result::Result::Err(__zr_error_104) => (None, Some(__zr_error_104)) });
    println!("{} {}", (rescued).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (re).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (v, ve) = (match {
        let __zr_origin_105 = crate::zr_rt::origin();
        match crate::zr_rt::catch_future(async {
            let __zr_origin_107 = crate::zr_rt::Origin::enter(Some(__zr_origin_105));
            '__zr_blk_108: {
                break '__zr_blk_108 Some(one());
            }
        }).await {
            Ok(__zr_tmp_109) => {
                ::std::result::Result::Ok(__zr_tmp_109)
            },
            Err(__zr_tmp_110) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_110.as_ref(), __zr_origin_105) { ::std::panic::resume_unwind(__zr_tmp_110); }
                ::std::result::Result::Err(ZrError { msg: crate::zr_rt::message(__zr_tmp_110.as_ref()) })
            },
        }
    } { ::std::result::Result::Ok(__zr_value_111) => (Some(__zr_value_111), None), ::std::result::Result::Err(__zr_error_112) => (None, Some(__zr_error_112)) });
    if !(ve).is_some() {
        println!("{} {}", ((v).unwrap()).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (ve).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    }
    let t: crate::zr_rt::Task<Option<i32>> = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_113: {
                break '__zr_blk_113 Some(one());
            }
        })
    };
    let (tValue, _tErr) = (match (t).wait().await { ::std::result::Result::Ok(__zr_value_114) => (Some(__zr_value_114), None), ::std::result::Result::Err(__zr_error_115) => (None, Some(__zr_error_115)) });
    println!("{}", (tValue).as_ref().and_then(|v| v.as_ref()).map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (p, pe) = pair();
    if !(pe).is_some() {
        println!("{}", (p).unwrap() + 1);
    }
    let present: Option<String> = Some(String::from("first"));
    let absent: Option<String> = None;
    println!("{}", (match present { Some(__zr_tmp_116) => __zr_tmp_116, None => fallback() }));
    println!("{}", (match (*(&absent)).clone() { Some(__zr_tmp_117) => __zr_tmp_117, None => fallback() }));
    let maybe: Option<String> = None;
    println!("{}", ((match absent { Some(__zr_tmp_118) => Some(__zr_tmp_118), None => maybe })).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    {
        '__zr_blk_119: {
            let mut __zr_pending_124: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
            let __zr_once_128 = crate::zr_rt::Once;
            let mut __zr_result_129 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_128);
                let __zr_defer_origin_120 = __zr_call_origin_22;
                __zr_pending_124 = ::std::option::Option::Some((__zr_defer_origin_120,));
                println!("before");
            }));
            let __zr_failed_130 = __zr_result_129.is_err();
            let mut __zr_cleanup_result_131: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some((mut __zr_deferred_121,)) = __zr_pending_124.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_131, __zr_failed_130, || {
                    let mut __zr_deferred_121 = __zr_deferred_121;
                    let __zr_origin_132 = crate::zr_rt::Origin::enter(__zr_deferred_121);
                    close();
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_133) = __zr_cleanup_result_131 { __zr_result_129 = ::std::result::Result::Err(__zr_cleanup_failure_133); }
            match __zr_result_129 {
                Ok(__zr_tmp_126) => {
                    __zr_tmp_126
                },
                Err(__zr_tmp_127) => {
                    ::std::panic::resume_unwind(__zr_tmp_127)
                },
            }
        }
    };
    {
        '__zr_blk_134: {
            let mut __zr_pending_139: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
            let __zr_once_143 = crate::zr_rt::Once;
            let mut __zr_result_144 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_143);
                let __zr_defer_origin_135 = __zr_call_origin_22;
                __zr_pending_139 = ::std::option::Option::Some((__zr_defer_origin_135,));
                println!("before async");
            }));
            let __zr_failed_145 = __zr_result_144.is_err();
            let mut __zr_cleanup_result_146: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some((mut __zr_deferred_136,)) = __zr_pending_139.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_146, __zr_failed_145, || {
                    let mut __zr_deferred_136 = __zr_deferred_136;
                    let __zr_origin_147 = crate::zr_rt::Origin::enter(__zr_deferred_136);
                    {
                        crate::zr_rt::spawn(move || async move {
                            '__zr_blk_148: {
                                close();
                                break '__zr_blk_148;
                            }
                        })
                    };
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_149) = __zr_cleanup_result_146 { __zr_result_144 = ::std::result::Result::Err(__zr_cleanup_failure_149); }
            match __zr_result_144 {
                Ok(__zr_tmp_141) => {
                    __zr_tmp_141
                },
                Err(__zr_tmp_142) => {
                    ::std::panic::resume_unwind(__zr_tmp_142)
                },
            }
        }
    };
    let nested: crate::zr_rt::Task<()> = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_150: {
                let mut __zr_pending_155: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                let __zr_once_159 = crate::zr_rt::Once;
                let mut __zr_result_160 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    ::std::mem::drop(__zr_once_159);
                    let __zr_defer_origin_151 = None;
                    __zr_pending_155 = ::std::option::Option::Some((__zr_defer_origin_151,));
                }));
                let __zr_failed_161 = __zr_result_160.is_err();
                let mut __zr_cleanup_result_162: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some((mut __zr_deferred_152,)) = __zr_pending_155.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_162, __zr_failed_161, || {
                        let mut __zr_deferred_152 = __zr_deferred_152;
                        let __zr_origin_163 = crate::zr_rt::Origin::enter(__zr_deferred_152);
                        close();
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_164) = __zr_cleanup_result_162 { __zr_result_160 = ::std::result::Result::Err(__zr_cleanup_failure_164); }
                match __zr_result_160 {
                    Ok(__zr_tmp_157) => {
                        __zr_tmp_157
                    },
                    Err(__zr_tmp_158) => {
                        ::std::panic::resume_unwind(__zr_tmp_158)
                    },
                }
            }
        })
    };
    let _ = (nested).wait().await;
    let a: crate::zr_rt::Task<i32> = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_165: {
                break '__zr_blk_165 one();
            }
        })
    };
    let (aValue, _aErr) = (match (a).wait_copy().await { ::std::result::Result::Ok(__zr_value_166) => (Some(__zr_value_166), None), ::std::result::Result::Err(__zr_error_167) => (None, Some(__zr_error_167)) });
    println!("{}", (aValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let b: crate::zr_rt::Task<i32> = {
        crate::zr_rt::thread(move || async move {
            '__zr_blk_168: {
                break '__zr_blk_168 one();
            }
        })
    };
    let (bValue, _bErr) = (match (b).wait_copy().await { ::std::result::Result::Ok(__zr_value_169) => (Some(__zr_value_169), None), ::std::result::Result::Err(__zr_error_170) => (None, Some(__zr_error_170)) });
    println!("{}", (bValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let chain: crate::zr_rt::Task<i32> = {
        crate::zr_rt::thread(move || async move {
            '__zr_blk_171: {
                '__zr_blk_172: loop {
                    {
                        '__zr_blk_173: {
                            break '__zr_blk_171 8;
                        }
                    };
                }
            }
        })
    };
    let (chainValue, _chainErr) = (match (chain).wait_copy().await { ::std::result::Result::Ok(__zr_value_174) => (Some(__zr_value_174), None), ::std::result::Result::Err(__zr_error_175) => (None, Some(__zr_error_175)) });
    println!("{}", (chainValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}
