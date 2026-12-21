#![forbid(unsafe_code)]
// Generado por zer desde v0_s04_variadic_functions.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

pub(crate) trait ZrErrorTrait: 'static + Send + Sync {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait>;
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait;
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait;
    fn errmsg(&self) -> String;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn ZrErrorTrait> {
    fn clone(&self) -> Self { self.__zr_clone_error() }
}
impl ZrErrorTrait for ::std::boxed::Box<dyn ZrErrorTrait> {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait> { ZrErrorTrait::__zr_clone_error(&**self) }
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait { &**self }
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait { &mut **self }
    fn errmsg(&self) -> String { ZrErrorTrait::errmsg(&**self) }
}
pub(crate) type ZrError = ::std::boxed::Box<dyn ZrErrorTrait>;
#[derive(Clone)]
struct ZrBasicError(String);
impl ZrErrorTrait for ZrBasicError {
    fn __zr_clone_error(&self) -> ZrError { ::std::boxed::Box::new(self.clone()) }
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait { self }
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait { self }
    fn errmsg(&self) -> String { self.0.clone() }
}
impl ::std::convert::From<String> for ZrError {
    fn from(message: String) -> Self { ::std::boxed::Box::new(ZrBasicError(message)) }
}
impl ::std::fmt::Display for dyn ZrErrorTrait {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { f.write_str(&self.errmsg()) }
}
impl ::std::fmt::Debug for dyn ZrErrorTrait {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { ::std::fmt::Display::fmt(self, f) }
}

mod zr_rt {
    pub(super) struct Failure { pub message: ::std::string::String }
    pub(super) fn fail(message: &str) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string() })
    }
    pub(super) fn raise(error: super::ZrError) -> ! { ::std::panic::panic_any(error) }
    pub(super) fn caught_error(payload: ::std::boxed::Box<dyn ::std::any::Any + Send>) -> super::ZrError {
        let payload = match payload.downcast::<super::ZrError>() { Ok(error) => return *error, Err(payload) => payload };
        super::ZrError::from(message(payload.as_ref()))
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
        if let Some(e) = payload.downcast_ref::<super::ZrError>() { return e.to_string(); }
        let message = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap_or("fallo de la máquina");
        if message.contains("overflow") { "overflow entero".to_string() }
        else if message.contains("divide by zero") || message.contains("divisor of zero") { "división entera por cero".to_string() }
        else if message.contains("index out of bounds") { "índice fuera de rango".to_string() }
        else if message.contains("Option::unwrap()") { "valor vacío: revisa si es nil".to_string() }
        else { message.to_string() }
    }
    use ::std::collections::VecDeque;
    use ::std::future::Future;
    use ::std::pin::Pin;
    use ::std::task::{Context, Poll, Waker};
    use ::std::sync::{Arc, Mutex, OnceLock};
    use ::std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    static FINISHED: AtomicU64 = AtomicU64::new(1);
    struct State<T> {
        value: Option<Result<Option<T>, super::ZrError>>,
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
                let error = s.value.as_ref().and_then(|value| value.as_ref().err()).cloned();
                drop(s);
                if let Some(error) = error { eprintln!("tarea huérfana: {}", error); }
            }
        }
    }
    fn receipt<T>() -> Task<T> { Task { state: Arc::new(Mutex::new(State { value: None, order: 0, observed: false, handles: 1, wakers: Vec::new() })) } }
    fn complete<T>(state: Arc<Mutex<State<T>>>, value: Result<T, Box<dyn ::std::any::Any + Send>>) {
        let value = value.map(Some).map_err(caught_error);
        let (orphan, wakers) = {
            let mut s = state.lock().unwrap();
            let orphan = if s.handles == 0 && !s.observed { value.as_ref().err().cloned() } else { None };
            s.order = FINISHED.fetch_add(1, Ordering::SeqCst);
            s.value = Some(value);
            (orphan, ::std::mem::take(&mut s.wakers))
        };
        for waker in wakers { waker.wake(); }
        if let Some(error) = orphan { eprintln!("tarea huérfana: {}", error); }
        if let Err(error) = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| drop(state))) {
            eprintln!("tarea huérfana: {}", message(error.as_ref()));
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
                    Some(Ok(value)) => Poll::Ready(extract(value).ok_or_else(|| super::ZrError::from("el resultado de la tarea ya fue retirado".to_owned()))),
                    Some(Err(error)) => Poll::Ready(Err(error.clone())),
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
            if let Some((_, error)) = failure { raise(error); }
            let mut values = Vec::with_capacity(tasks.len());
            for task in tasks { values.push(task.poll_result(extract).await.unwrap_or_else(|error| raise(error))); }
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
            tasks.into_iter().nth(winner).unwrap().poll_result(extract).await.unwrap_or_else(|error| raise(error))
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
                else { Poll::Ready(Err(last_error.map_or_else(|| super::ZrError::from("Async:any necesita al menos una tarea".to_owned()), |(_, error)| error))) }
            }).await;
            match winner {
                Ok(index) => tasks.into_iter().nth(index).unwrap().poll_result(extract).await.unwrap_or_else(|error| raise(error)),
                Err(error) => raise(error),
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
        let result = execute(catch_future(main));
        if let Err(error) = result {
            eprintln!("limitación: {}", message(error.as_ref()));
            ::std::process::exit(1);
        }
    }

    // Pool jobs finish one poll or run one thread-confined future. Only Send
    // futures can be woken onto a different worker after their first poll.
    type Job = Box<dyn FnOnce() + Send>;
    type SendFuture = Pin<Box<dyn Future<Output = ()> + Send>>;
    struct Runnable {
        state: Mutex<RunState>,
    }
    struct RunState {
        future: Option<SendFuture>,
        notified: bool,
    }
    impl Runnable {
        fn poll(self: Arc<Self>) {
            let mut future = {
                let mut state = self.state.lock().unwrap();
                state.notified = false;
                state.future.take().unwrap()
            };
            let waker = Waker::from(self.clone());
            if future.as_mut().poll(&mut Context::from_waker(&waker)).is_pending() {
                let mut state = self.state.lock().unwrap();
                state.future = Some(future);
                if state.notified {
                    let task = self.clone();
                    enqueue(Box::new(move || task.poll()));
                }
            }
        }
    }
    impl ::std::task::Wake for Runnable {
        fn wake(self: Arc<Self>) { self.wake_by_ref(); }
        fn wake_by_ref(self: &Arc<Self>) {
            let mut state = self.state.lock().unwrap();
            if !state.notified {
                state.notified = true;
                if state.future.is_some() {
                    let task = self.clone();
                    enqueue(Box::new(move || task.poll()));
                }
            }
        }
    }

    struct Work {
        jobs: VecDeque<Job>,
        idle: Vec<::std::thread::Thread>,
        blocked: usize,
        replacements: usize,
    }
    static WORK: Mutex<Work> = Mutex::new(Work { jobs: VecDeque::new(), idle: Vec::new(), blocked: 0, replacements: 0 });
    static WORKERS: OnceLock<WorkerPool> = OnceLock::new();
    static STOP_WORKERS: AtomicBool = AtomicBool::new(false);
    pub(super) struct WorkerPool {
        join: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    }
    impl WorkerPool {
        fn stop(&self) {
            {
                let mut work = WORK.lock().unwrap();
                STOP_WORKERS.store(true, Ordering::Release);
                work.wake_all();
            }
            let join = self.join.lock().unwrap().take().unwrap();
            join();
        }
    }

    impl Work {
        fn wake_all(&mut self) {
            for thread in self.idle.drain(..) { thread.unpark(); }
        }
        fn compensate(&mut self) {
            if self.jobs.len() > self.idle.len() && self.replacements < self.blocked {
                self.replacements += 1;
                ::std::thread::spawn(|| service_queue(true));
            }
        }
    }
    fn enqueue(job: Job) {
        let mut work = WORK.lock().unwrap();
        work.jobs.push_back(job);
        work.compensate();
        if let Some(thread) = work.idle.pop() { thread.unpark(); }
    }

    ::std::thread_local! {
        static ON_POOL: ::std::cell::Cell<bool> = const { ::std::cell::Cell::new(false) };
    }
    struct BlockedWorker;
    impl BlockedWorker {
        fn enter() -> Option<Self> {
            if !ON_POOL.with(|pool| pool.replace(false)) { return None; }
            let mut work = WORK.lock().unwrap();
            work.blocked += 1;
            work.compensate();
            Some(Self)
        }
    }
    impl Drop for BlockedWorker {
        fn drop(&mut self) {
            let mut work = WORK.lock().unwrap();
            work.blocked -= 1;
            ON_POOL.with(|pool| pool.set(true));
            if work.replacements > work.blocked { work.wake_all(); }
        }
    }
    fn service_queue(replacement: bool) {
        ON_POOL.with(|pool| pool.set(true));
        let thread = ::std::thread::current();
        let mut work = WORK.lock().unwrap();
        loop {
            if STOP_WORKERS.load(Ordering::Acquire) || replacement && work.replacements > work.blocked {
                if replacement { work.replacements -= 1; }
                if !work.jobs.is_empty() {
                    if let Some(thread) = work.idle.pop() { thread.unpark(); }
                }
                return;
            }
            let local = if WorkerPool::SYNC_CALLBACKS { None } else { take_local() };
            let job = work.jobs.pop_front();
            if local.is_some() || job.is_some() {
                drop(work);
                if let Some((future, signal)) = local { poll_local(future, signal); }
                if let Some(job) = job { job(); }
                work = WORK.lock().unwrap();
            } else {
                work.idle.push(thread.clone());
                drop(work);
                ::std::thread::park();
                work = WORK.lock().unwrap();
                if let Some(i) = work.idle.iter().position(|t| t.id() == thread.id()) {
                    work.idle.swap_remove(i);
                }
            }
        }
    }
    fn run_worker(started: ::std::sync::mpsc::Sender<()>) {
        started.send(()).unwrap();
        service_queue(false);
    }
    fn worker_count() -> usize {
        ::std::thread::available_parallelism().map_or(2, |n| n.get().max(2))
    }

    fn queue_task<T: Send + 'static>(make_job: impl FnOnce(Arc<Mutex<State<T>>>) -> Job) -> Task<T> {
        WORKERS.get_or_init(start_workers);
        let task = receipt();
        enqueue(make_job(task.state.clone()));
        task
    }
    fn spawn<T, F, Fut>(body: F) -> Task<T>
    where T: Send + 'static, F: FnOnce() -> Fut + Send + 'static, Fut: Future<Output = T> + Send + 'static {
        queue_task(|state| Box::new(move || {
            let future = Box::pin(async move { complete(state, catch_future(body()).await); });
            Arc::new(Runnable { state: Mutex::new(RunState { future: Some(future), notified: false }) }).poll();
        }))
    }

    type LocalFuture = Pin<Box<dyn Future<Output = ()>>>;
    struct LocalWake {
        id: u64,
        thread: ::std::thread::Thread,
        ready: Arc<Mutex<VecDeque<u64>>>,
        queued: AtomicBool,
    }
    impl ::std::task::Wake for LocalWake {
        fn wake(self: Arc<Self>) { self.wake_by_ref(); }
        fn wake_by_ref(self: &Arc<Self>) {
            if !self.queued.swap(true, Ordering::AcqRel) {
                self.ready.lock().unwrap().push_back(self.id);
                self.thread.unpark();
            }
        }
    }
    #[derive(Default)]
    struct LocalJobs {
        next_id: u64,
        ready: Arc<Mutex<VecDeque<u64>>>,
        jobs: ::std::collections::HashMap<u64, (LocalFuture, Arc<LocalWake>)>,
    }
    ::std::thread_local! { static LOCAL: ::std::cell::RefCell<LocalJobs> = Default::default(); }
    fn start_local(future: LocalFuture) {
        let signal = LOCAL.with(|slot| {
            let mut local = slot.borrow_mut();
            let id = local.next_id;
            local.next_id += 1;
            Arc::new(LocalWake { id, thread: ::std::thread::current(), ready: local.ready.clone(), queued: AtomicBool::new(false) })
        });
        poll_local(future, signal);
    }
    fn poll_local(mut future: LocalFuture, signal: Arc<LocalWake>) {
        signal.queued.store(false, Ordering::Release);
        let waker = Waker::from(signal.clone());
        if future.as_mut().poll(&mut Context::from_waker(&waker)).is_pending() {
            LOCAL.with(|slot| slot.borrow_mut().jobs.insert(signal.id, (future, signal)));
        }
    }
    fn take_local() -> Option<(LocalFuture, Arc<LocalWake>)> {
        LOCAL.with(|slot| {
            let mut local = slot.borrow_mut();
            loop {
                let id = local.ready.lock().unwrap().pop_front()?;
                if let Some(job) = local.jobs.remove(&id) { return Some(job); }
            }
        })
    }

    // Select at the concrete launch site, where Rust knows whether the future is
    // Send. By-value method lookup wins over the borrowed fallback for local views.
    pub(super) struct Launch<Fut>(::std::marker::PhantomData<fn() -> Fut>);
    pub(super) fn launch_type<F, Fut>(_: &F) -> Launch<Fut> where F: FnOnce() -> Fut {
        Launch(::std::marker::PhantomData)
    }
    pub(super) trait LaunchTask<Fut: Future> {
        fn launch(self, body: impl FnOnce() -> Fut + Send + 'static) -> Task<Fut::Output>;
    }
    impl<Fut: Future + Send + 'static> LaunchTask<Fut> for Launch<Fut> where Fut::Output: Send + 'static {
        fn launch(self, body: impl FnOnce() -> Fut + Send + 'static) -> Task<Fut::Output> { spawn(body) }
    }
    impl<Fut: Future + 'static> LaunchTask<Fut> for &Launch<Fut> where Fut::Output: Send + 'static {
        fn launch(self, body: impl FnOnce() -> Fut + Send + 'static) -> Task<Fut::Output> {
            queue_task(|state| Box::new(move || {
                let future = async move { complete(state, catch_future(body()).await); };
                if WorkerPool::SYNC_CALLBACKS {
                    // A synchronous wait must never strand a sibling on this thread.
                    execute(future);
                } else {
                    start_local(Box::pin(future));
                }
            }))
        }
    }
    macro_rules! launch_task {
        ($body:expr) => {{
            use $crate::zr_rt::LaunchTask as _;
            let body = $body;
            $crate::zr_rt::launch_type(&body).launch(body)
        }};
    }
    pub(super) use launch_task;

    struct ThreadWake { thread: ::std::thread::Thread, ready: AtomicBool }
    impl ::std::task::Wake for ThreadWake {
        fn wake(self: Arc<Self>) { self.wake_by_ref(); }
        fn wake_by_ref(self: &Arc<Self>) {
            self.ready.store(true, Ordering::Release);
            self.thread.unpark();
        }
    }
    pub(super) fn execute<F: Future>(future: F) -> F::Output {
        let mut future = Box::pin(future);
        let signal = Arc::new(ThreadWake { thread: ::std::thread::current(), ready: AtomicBool::new(false) });
        let waker = Waker::from(signal.clone());
        let mut cx = Context::from_waker(&waker);
        let mut blocked = None;
        loop {
            if let Poll::Ready(value) = future.as_mut().poll(&mut cx) { return value; }
            if blocked.is_none() { blocked = BlockedWorker::enter(); }
            while !signal.ready.swap(false, Ordering::AcqRel) { ::std::thread::park(); }
        }
    }
    fn start_workers() -> WorkerPool {
        let count = worker_count();
        // Tokio owns the OS workers. Each blocking worker services many lightweight
        // futures until the process ends.
        let runtime = ::tokio::runtime::Builder::new_multi_thread().worker_threads(2).max_blocking_threads(count).build().unwrap();
        let (started, workers) = ::std::sync::mpsc::channel();
        let handles: Vec<_> = (0..count).map(|_| {
            let started = started.clone();
            runtime.spawn_blocking(move || run_worker(started))
        }).collect();
        for _ in 0..count { workers.recv().unwrap(); }
        let join = move || {
            for handle in handles { runtime.block_on(handle).unwrap(); }
        };
        WorkerPool { join: Mutex::new(Some(Box::new(join))) }
    }
}

#[derive(Clone, Copy)]
struct Logger {
    id: i32,
}

impl Logger {
    fn log(&self, items: &[&str]) {
        for item in (items).iter().copied() {
            println!("{}:{}", self.id, item);
        }
    }
}

fn show<T: ::std::clone::Clone + 'static + Send + Sync + ::std::fmt::Display>(items: &[&T]) {
    for item in (items).iter().copied() {
        println!("{}", item);
    }
}

fn first<T: ::std::clone::Clone + 'static + Send + Sync>(items: &[&T]) -> T {
    return ((items)[(0) as usize]).clone();
}

fn invoke(output: &(impl Fn(&[i32]) -> () + Send + Sync)) {
    { let __zr_callable_0 = &(output); let __zr_variadic_87: i32 = 12; let __zr_variadic_88: i32 = 13; let __zr_tmp_1: &[i32] = &[__zr_variadic_87, __zr_variadic_88]; (__zr_callable_0)(__zr_tmp_1) };
}

fn invokeText(output: &(impl Fn(&[&str]) -> () + Send + Sync)) {
    { let __zr_callable_2 = &(output); let __zr_variadic_90: &str = "ref-a"; let __zr_variadic_91: &str = "ref-b"; let __zr_tmp_3: &[&str] = &[__zr_variadic_90, __zr_variadic_91]; (__zr_callable_2)(__zr_tmp_3) };
}

fn genericReference<T: ::std::clone::Clone + 'static + Send + Sync + ::std::fmt::Display>(value: &T) {
    let output: ::std::boxed::Box<dyn Fn(&[&T]) -> () + Send + Sync + '_> = ::std::boxed::Box::new(__zr_variadic_ref_11::<T>);
    { let __zr_callable_4 = &(output); let __zr_variadic_93: &T = value; let __zr_tmp_5: &[&T] = &[__zr_variadic_93]; (__zr_callable_4)(__zr_tmp_5) };
}

fn length<T: ::std::clone::Clone + 'static + Send + Sync>(items: &[&T]) -> usize {
    return ((items).len());
}

fn nestedReference<T: ::std::clone::Clone + 'static + Send + Sync>(value: &[T]) -> usize {
    let output: ::std::boxed::Box<dyn Fn(&[&[T]]) -> usize + Send + Sync + '_> = ::std::boxed::Box::new(__zr_variadic_ref_15::<T>);
    return { let __zr_callable_6 = &(output); let __zr_variadic_96: &[T] = value; let __zr_tmp_7: &[&[T]] = &[__zr_variadic_96]; (__zr_callable_6)(__zr_tmp_7) };
}

fn tupleReference<T: ::std::clone::Clone + 'static + Send + Sync>(value: &(T, i32)) -> usize {
    let output: ::std::boxed::Box<dyn Fn(&[&(T, i32)]) -> usize + Send + Sync + '_> = ::std::boxed::Box::new(__zr_variadic_ref_18::<T>);
    return { let __zr_callable_8 = &(output); let __zr_variadic_98: &(T, i32) = value; let __zr_tmp_9: &[&(T, i32)] = &[__zr_variadic_98]; (__zr_callable_8)(__zr_tmp_9) };
}

async fn wait(items: &[&str]) -> usize {
    let task: crate::zr_rt::Task<i32> = {
        crate::zr_rt::launch_task!(move || async move {
            '__zr_blk_10: {
                break '__zr_blk_10 1;
            }
        })
    };
    let _ = (task).wait_copy().await;
    return ((items).len());
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    show::<i32>(&[]);
    { let __zr_variadic_103: &i32 = &(1); let __zr_variadic_104: &i32 = &(2); let __zr_tmp_11: &[&i32] = &[__zr_variadic_103, __zr_variadic_104]; show::<i32>(__zr_tmp_11) };
    { let __zr_variadic_105: &String = &(("a").to_string()); let __zr_variadic_106: &String = &(("b").to_string()); let __zr_tmp_12: &[&String] = &[__zr_variadic_105, __zr_variadic_106]; show::<String>(__zr_tmp_12) };
    let xs: Vec<i32> = vec![3, 4];
    { let __zr_variadic_107: &[i32] = &(xs); let __zr_tmp_15: &[&i32] = &({ let mut __zr_tmp_13: ::std::vec::Vec<&i32> = ::std::vec::Vec::new(); for __zr_tmp_14 in (__zr_variadic_107).iter() { __zr_tmp_13.push(__zr_tmp_14); } __zr_tmp_13 })[..]; show::<i32>(__zr_tmp_15) };
    { let __zr_variadic_108: &i32 = &(5); let __zr_variadic_109: &[i32] = &(xs); let __zr_variadic_110: &i32 = &(6); let __zr_tmp_18: &[&i32] = &({ let mut __zr_tmp_16: ::std::vec::Vec<&i32> = ::std::vec::Vec::new(); __zr_tmp_16.push(__zr_variadic_108); for __zr_tmp_17 in (__zr_variadic_109).iter() { __zr_tmp_16.push(__zr_tmp_17); } __zr_tmp_16.push(__zr_variadic_110); __zr_tmp_16 })[..]; show::<i32>(__zr_tmp_18) };
    println!("{}", { let __zr_variadic_111: &i32 = &(7); let __zr_variadic_112: &i32 = &(8); let __zr_tmp_19: &[&i32] = &[__zr_variadic_111, __zr_variadic_112]; first::<i32>(__zr_tmp_19) });
    let logger: Logger = Logger { id: 9 };
    { let __zr_receiver_20 = &logger; let __zr_variadic_113: &str = "c"; let __zr_variadic_114: &str = "d"; let __zr_tmp_21: &[&str] = &[__zr_variadic_113, __zr_variadic_114]; __zr_receiver_20.log(__zr_tmp_21) };
    let count: ::std::boxed::Box<dyn Fn(&[i32]) -> usize + Send + Sync + '_> = (::std::boxed::Box::new(move |items: &[i32]| ((items).len())) as ::std::boxed::Box<dyn Fn(&[i32]) -> usize + Send + Sync>);
    println!("{}", (count)(&[]));
    println!("{}", { let __zr_callable_22 = &(count); let __zr_variadic_115: i32 = 1; let __zr_variadic_116: &[i32] = &(xs); let __zr_variadic_117: i32 = 2; let __zr_tmp_25: &[i32] = &({ let mut __zr_tmp_23: ::std::vec::Vec<i32> = ::std::vec::Vec::new(); __zr_tmp_23.push(__zr_variadic_115); for __zr_tmp_24 in (__zr_variadic_116).iter() { __zr_tmp_23.push(*__zr_tmp_24); } __zr_tmp_23.push(__zr_variadic_117); __zr_tmp_23 })[..]; (__zr_callable_22)(__zr_tmp_25) });
    let output: ::std::boxed::Box<dyn Fn(&[i32]) -> () + Send + Sync + '_> = (::std::boxed::Box::new(__zr_variadic_ref_39) as ::std::boxed::Box<dyn Fn(&[i32]) -> () + Send + Sync>);
    { let __zr_callable_26 = &(output); let __zr_variadic_118: i32 = 10; let __zr_variadic_119: i32 = 11; let __zr_tmp_27: &[i32] = &[__zr_variadic_118, __zr_variadic_119]; (__zr_callable_26)(__zr_tmp_27) };
    invoke(&(output));
    let textOutput: ::std::boxed::Box<dyn Fn(&[&str]) -> () + Send + Sync + '_> = (::std::boxed::Box::new(__zr_variadic_ref_42) as ::std::boxed::Box<dyn Fn(&[&str]) -> () + Send + Sync>);
    invokeText(&(textOutput));
    genericReference::<i32>(&(14));
    genericReference::<String>(&(("generic-ref").to_string()));
    println!("{}", nestedReference::<i32>(&(vec![15, 16])));
    println!("{}", tupleReference::<i32>(&(17, 18)));
    let display: ::std::boxed::Box<dyn Fn(&[&str]) -> () + Send + Sync + '_> = ::std::boxed::Box::new(|items: &[&str]| {
        for item in (items).iter().copied() {
            println!("{}", item);
        }
    });
    { let __zr_callable_28 = &(display); let __zr_variadic_122: &str = "arrow"; let __zr_variadic_123: &[String] = &(vec![String::from("spread")]); let __zr_tmp_31: &[&str] = &({ let mut __zr_tmp_29: ::std::vec::Vec<&str> = ::std::vec::Vec::new(); __zr_tmp_29.push(__zr_variadic_122); for __zr_tmp_30 in (__zr_variadic_123).iter() { __zr_tmp_29.push(__zr_tmp_30.as_str()); } __zr_tmp_29 })[..]; (__zr_callable_28)(__zr_tmp_31) };
    let mut total: i32 = 0;
    let mut accumulate: ::std::boxed::Box<dyn FnMut(&[i32]) -> i32 + Send + Sync + '_> = ::std::boxed::Box::new(|items: &[i32]| {
        for item in (items).iter() {
            total += (*item);
        }
        return total;
    });
    println!("{}", { let __zr_callable_32 = &mut (accumulate); let __zr_variadic_126: i32 = 1; let __zr_variadic_127: i32 = 2; let __zr_tmp_33: &[i32] = &[__zr_variadic_126, __zr_variadic_127]; (__zr_callable_32)(__zr_tmp_33) });
    println!("{}", { let __zr_callable_34 = &mut (accumulate); let __zr_variadic_128: &[i32] = &(xs); let __zr_variadic_129: i32 = 5; let __zr_tmp_37: &[i32] = &({ let mut __zr_tmp_35: ::std::vec::Vec<i32> = ::std::vec::Vec::new(); for __zr_tmp_36 in (__zr_variadic_128).iter() { __zr_tmp_35.push(*__zr_tmp_36); } __zr_tmp_35.push(__zr_variadic_129); __zr_tmp_35 })[..]; (__zr_callable_34)(__zr_tmp_37) });
    let owned: String = String::from("consumed");
    let consume: ::std::boxed::Box<dyn FnOnce(&[i32]) -> String + Send + Sync + '_> = (::std::boxed::Box::new(move |items: &[i32]| {
        println!("{}", ((items).len()));
        return owned;
    }) as ::std::boxed::Box<dyn FnOnce(&[i32]) -> String + Send + Sync>);
    println!("{}", { let __zr_callable_38 = (consume); let __zr_variadic_131: i32 = 1; let __zr_variadic_132: i32 = 2; let __zr_tmp_39: &[i32] = &[__zr_variadic_131, __zr_variadic_132]; (__zr_callable_38)(__zr_tmp_39) });
    let launched: crate::zr_rt::Task<usize> = {
        let mut __zr_capture_40 = count;
        let mut __zr_capture_41 = xs;
        crate::zr_rt::launch_task!(move || async move {
            '__zr_blk_42: {
                break '__zr_blk_42 ({ let __zr_callable_43 = &(__zr_capture_40); let __zr_variadic_135: i32 = 1; let __zr_variadic_136: &[i32] = &(__zr_capture_41); let __zr_variadic_137: i32 = 2; let __zr_tmp_46: &[i32] = &({ let mut __zr_tmp_44: ::std::vec::Vec<i32> = ::std::vec::Vec::new(); __zr_tmp_44.push(__zr_variadic_135); for __zr_tmp_45 in (__zr_variadic_136).iter() { __zr_tmp_44.push(*__zr_tmp_45); } __zr_tmp_44.push(__zr_variadic_137); __zr_tmp_44 })[..]; (__zr_callable_43)(__zr_tmp_46) });
            }
        })
    };
    let (launchedValue, _launchedErr) = (match (launched).wait_copy().await { ::std::result::Result::Ok(__zr_value_47) => (Some(__zr_value_47), None), ::std::result::Result::Err(__zr_error_48) => (None, Some(__zr_error_48)) });
    println!("{}", (launchedValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let threaded: crate::zr_rt::Task<i32> = {
        crate::zr_rt::thread(move || async move {
            '__zr_blk_49: {
                break '__zr_blk_49 ({ let __zr_variadic_140: &i32 = &(9); let __zr_variadic_141: &i32 = &(10); let __zr_tmp_50: &[&i32] = &[__zr_variadic_140, __zr_variadic_141]; first::<i32>(__zr_tmp_50) });
            }
        })
    };
    let (threadedValue, _threadedErr) = (match (threaded).wait_copy().await { ::std::result::Result::Ok(__zr_value_51) => (Some(__zr_value_51), None), ::std::result::Result::Err(__zr_error_52) => (None, Some(__zr_error_52)) });
    println!("{}", (threadedValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let emptyCount: ::std::boxed::Box<dyn Fn(&[i32]) -> usize + Send + Sync + '_> = (::std::boxed::Box::new(move |items: &[i32]| ((items).len())) as ::std::boxed::Box<dyn Fn(&[i32]) -> usize + Send + Sync>);
    let zero: crate::zr_rt::Task<usize> = {
        let mut __zr_capture_53 = emptyCount;
        crate::zr_rt::launch_task!(move || async move {
            '__zr_blk_54: {
                break '__zr_blk_54 (__zr_capture_53)(&[]);
            }
        })
    };
    let (zeroValue, _zeroErr) = (match (zero).wait_copy().await { ::std::result::Result::Ok(__zr_value_55) => (Some(__zr_value_55), None), ::std::result::Result::Err(__zr_error_56) => (None, Some(__zr_error_56)) });
    println!("{}", (zeroValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let captured: String = String::from("task-consumed");
    let finish: ::std::boxed::Box<dyn FnOnce(&[i32]) -> String + Send + Sync + '_> = (::std::boxed::Box::new(move |items: &[i32]| {
        println!("{}", ((items).len()));
        return captured;
    }) as ::std::boxed::Box<dyn FnOnce(&[i32]) -> String + Send + Sync>);
    let task: crate::zr_rt::Task<String> = {
        let mut __zr_capture_57 = finish;
        crate::zr_rt::launch_task!(move || async move {
            '__zr_blk_58: {
                break '__zr_blk_58 ({ let __zr_callable_59 = (__zr_capture_57); let __zr_variadic_147: i32 = 1; let __zr_tmp_60: &[i32] = &[__zr_variadic_147]; (__zr_callable_59)(__zr_tmp_60) });
            }
        })
    };
    let (taskValue, _taskErr) = (match (task).wait().await { ::std::result::Result::Ok(__zr_value_61) => (Some(__zr_value_61), None), ::std::result::Result::Err(__zr_error_62) => (None, Some(__zr_error_62)) });
    println!("{}", (taskValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", { let __zr_variadic_148: &str = "wait"; let __zr_variadic_149: &str = "done"; let __zr_tmp_63: &[&str] = &[__zr_variadic_148, __zr_variadic_149]; ::std::boxed::Box::pin(wait(__zr_tmp_63)).await });
}

pub(crate) fn __zr_variadic_ref_11<T: ::std::clone::Clone + 'static + Send + Sync + ::std::fmt::Display>(items: &[&T]) {
    for item in (items).iter().copied() {
        println!("{}", item);
    }
}

pub(crate) fn __zr_variadic_ref_15<T: ::std::clone::Clone + 'static + Send + Sync>(items: &[&[T]]) -> usize {
    return ((items).len());
}

pub(crate) fn __zr_variadic_ref_18<T: ::std::clone::Clone + 'static + Send + Sync>(items: &[&(T, i32)]) -> usize {
    return ((items).len());
}

pub(crate) fn __zr_variadic_ref_39(items: &[i32]) {
    for item in (items).iter() {
        println!("{}", (*item));
    }
}

pub(crate) fn __zr_variadic_ref_42(items: &[&str]) {
    for item in (items).iter().copied() {
        println!("{}", item);
    }
}

impl crate::zr_rt::WorkerPool { const SYNC_CALLBACKS: bool = false; }
