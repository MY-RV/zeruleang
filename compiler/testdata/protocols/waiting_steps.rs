#![forbid(unsafe_code)]
// Generado por zer desde waiting_steps.zr. No editar.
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
    struct YieldSlot<T> { value: Option<T> }
    pub(crate) struct YieldSender<T> { slot: Arc<Mutex<YieldSlot<T>>> }
    impl<T> YieldSender<T> {
        pub(crate) async fn emit(&self, value: T) {
            let mut value = Some(value);
            let mut offered = false;
            ::std::future::poll_fn(|_| {
                let mut slot = self.slot.lock().unwrap_or_else(|error| error.into_inner());
                if !offered { slot.value = value.take(); offered = true; Poll::Pending }
                else if slot.value.is_none() { Poll::Ready(()) }
                else { Poll::Pending }
            }).await
        }
    }
    trait YieldCursor<T>: Send + Sync {
        fn poll_next(&self, cx: &mut ::std::task::Context<'_>) -> Poll<Option<T>>;
    }
    struct YieldState<T, F> {
        slot: Arc<Mutex<YieldSlot<T>>>,
        future: Mutex<Option<Pin<Box<F>>>>,
    }
    impl<T, F> YieldCursor<T> for YieldState<T, F>
    where T: Send, F: Future<Output = Result<(), Box<dyn ::std::any::Any + Send>>> + Send {
        fn poll_next(&self, cx: &mut ::std::task::Context<'_>) -> Poll<Option<T>> {
            let mut future = self.future.lock().unwrap_or_else(|error| error.into_inner());
            let Some(producer) = future.as_mut() else { return Poll::Ready(None); };
            let result = producer.as_mut().poll(cx);
            if let Some(value) = self.slot.lock().unwrap_or_else(|error| error.into_inner()).value.take() { return Poll::Ready(Some(value)); }
            match result {
                Poll::Pending => Poll::Pending,
                Poll::Ready(result) => {
                    future.take();
                    match result { Ok(()) => Poll::Ready(None), Err(error) => ::std::panic::resume_unwind(error) }
                }
            }
        }
    }
    pub(crate) struct Yield<'a, T>(Box<dyn YieldCursor<T> + 'a>);
    impl<'a, T: 'a> Yield<'a, T> {
        pub(crate) fn new<F, Fut>(body: F) -> Self where T: Send, F: FnOnce(YieldSender<T>) -> Fut, Fut: Future<Output = ()> + Send + 'a {
            let slot = Arc::new(Mutex::new(YieldSlot { value: None }));
            let future = catch_future(body(YieldSender { slot: slot.clone() }));
            Self(Box::new(YieldState { slot, future: Mutex::new(Some(Box::pin(future))) }))
        }
        pub(crate) async fn next(&self) -> Option<T> {
            ::std::future::poll_fn(|cx| self.0.poll_next(cx)).await
        }
    }
}

pub(crate) trait __ZrNext: ::std::iter::Iterator {
    fn zr_step(&mut self) -> (Self::Item, bool);
}
trait __ZrCursor<T>: 'static + Send + Sync {
    fn step_cursor(&mut self) -> (T, bool);
    fn copy_cursor(&self) -> ::std::boxed::Box<dyn __ZrCursor<T>>;
}
impl<T: 'static, I: __ZrNext<Item = T> + ::std::clone::Clone + 'static + Send + Sync> __ZrCursor<T> for I {
    fn step_cursor(&mut self) -> (T, bool) { self.zr_step() }
    fn copy_cursor(&self) -> ::std::boxed::Box<dyn __ZrCursor<T>> { ::std::boxed::Box::new(self.clone()) }
}
pub(crate) struct __ZrIterator<T: 'static>(::std::boxed::Box<dyn __ZrCursor<T>>);
impl<T: 'static> ::std::clone::Clone for __ZrIterator<T> { fn clone(&self) -> Self { Self(self.0.copy_cursor()) } }
impl<T: 'static> ::std::iter::Iterator for __ZrIterator<T> {
    type Item = T;
    fn next(&mut self) -> ::std::option::Option<T> {
        let (value, done) = self.zr_step();
        if done { ::std::option::Option::None } else { ::std::option::Option::Some(value) }
    }
}
impl<T: 'static> __ZrNext for __ZrIterator<T> {
    fn zr_step(&mut self) -> (T, bool) { self.0.step_cursor() }
}
trait __ZrNativeCursor<T>: 'static + Send + Sync {
    fn step_native(&mut self) -> ::std::option::Option<T>;
    fn copy_native(&self) -> ::std::boxed::Box<dyn __ZrNativeCursor<T>>;
}
impl<T: 'static, I: ::std::iter::Iterator<Item = T> + ::std::clone::Clone + 'static + Send + Sync> __ZrNativeCursor<T> for I {
    fn step_native(&mut self) -> ::std::option::Option<T> { ::std::iter::Iterator::next(self) }
    fn copy_native(&self) -> ::std::boxed::Box<dyn __ZrNativeCursor<T>> { ::std::boxed::Box::new(self.clone()) }
}
pub(crate) struct __ZrTraversal<T: 'static>(::std::boxed::Box<dyn __ZrNativeCursor<T>>);
impl<T: 'static> ::std::clone::Clone for __ZrTraversal<T> { fn clone(&self) -> Self { Self(self.0.copy_native()) } }
impl<T: 'static> ::std::iter::Iterator for __ZrTraversal<T> {
    type Item = T;
    fn next(&mut self) -> ::std::option::Option<T> { self.0.step_native() }
}
pub(crate) trait __ZrIterableTrait<T: 'static> { fn zr_iterator(&self) -> __ZrTraversal<T>; }
pub(crate) struct __ZrIterable<T: 'static>(::std::sync::Arc<dyn ::std::ops::Fn() -> __ZrTraversal<T> + Send + Sync>);
impl<T: 'static> ::std::clone::Clone for __ZrIterable<T> { fn clone(&self) -> Self { Self(self.0.clone()) } }
impl<T: 'static> __ZrIterableTrait<T> for __ZrIterable<T> { fn zr_iterator(&self) -> __ZrTraversal<T> { (self.0)() } }
impl<T: ::std::marker::Copy + 'static + Send + Sync> __ZrIterableTrait<T> for ::std::vec::Vec<T> { fn zr_iterator(&self) -> __ZrTraversal<T> { __ZrTraversal(::std::boxed::Box::new(self.iter().copied().collect::<::std::vec::Vec<_>>().into_iter())) } }

#[derive(Clone, Copy)]
struct Cursor {
    left: i32,
}

#[derive(Clone, Copy)]
struct Source {
    n: i32,
}

#[derive(Clone, Copy)]
struct Lazy {
    n: i32,
}

impl Cursor {
    async fn next(&mut self) -> (Option<i32>, bool) {
        ::std::boxed::Box::pin(pause()).await;
        if self.left == 0 {
            return (Some(42), true);
        }
        self.left -= 1;
        if self.left == 1 {
            return (None, false);
        }
        return (Some(self.left), false);
    }
}

impl Source {
    async fn __zr_iterator(&self) -> Cursor {
        ::std::boxed::Box::pin(pause()).await;
        return Cursor { left: self.n };
    }

    async fn next(&self) -> i32 {
        ::std::boxed::Box::pin(pause()).await;
        return self.n;
    }
}

impl Lazy {
    fn __zr_iterator2<'zr>(&'zr self) -> crate::zr_rt::Yield<'zr, Option<i32>> {
        return {
            let __zr_capture_0 = self;
            crate::zr_rt::Yield::new(move |__zr_yield_1| async move {
                '__zr_blk_2: {
                    ::std::boxed::Box::pin(pause()).await;
                    __zr_yield_1.emit(Some(__zr_capture_0.n)).await;
                    __zr_yield_1.emit(None).await;
                }
            })
        };
    }
}

async fn pause() {
    let _: Option<ZrError> = (({
        crate::zr_rt::launch_task!(move || async move {
            '__zr_blk_3: {
            }
        })
    }).wait().await).err();
}

fn read<T: ::std::clone::Clone + 'static + Send + Sync + crate::__ZrIterableTrait<Option<i32>>>(x: &T) {
    for (i, item) in (crate::__ZrIterableTrait::zr_iterator(x)).enumerate() {
        println!("{} {}", i, (item).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    }
    println!("{}", (({ let mut __zr_tmp_4 = crate::__ZrIterableTrait::zr_iterator(x); let __zr_tmp_6 = &(::std::boxed::Box::new(|item: &Option<i32>| !(item).is_some())); let mut __zr_tmp_7 = ::std::vec::Vec::new(); while let Some(__zr_tmp_5) = ::std::iter::Iterator::next(&mut __zr_tmp_4) { __zr_tmp_7.push((__zr_tmp_6)(&__zr_tmp_5)); } __zr_tmp_7 }).len()));
    let mut __zr_found_54: bool = false;
    let primero: Option<i32> = { let mut __zr_tmp_9 = crate::__ZrIterableTrait::zr_iterator(x); let __zr_tmp_11 = 0usize; let mut __zr_tmp_12 = None; let mut __zr_tmp_13: usize = 0; while let Some(__zr_tmp_10) = ::std::iter::Iterator::next(&mut __zr_tmp_9) { if __zr_tmp_13 == __zr_tmp_11 { __zr_tmp_12 = __zr_tmp_10; __zr_found_54 = true; break; } __zr_tmp_13 += 1; } __zr_tmp_12 };
    let _: Option<ZrError> = (if __zr_found_54 { None } else { Some(ZrError::from(String::from("no hay un elemento en esa posición"))) });
    println!("{}", (primero).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}

fn forward<T: ::std::clone::Clone + 'static + Send + Sync + crate::__ZrIterableTrait<Option<i32>>>(x: &T) {
    read::<T>(x);
}

fn step<T: ::std::clone::Clone + 'static + Send + Sync + crate::__ZrNext<Item = Option<i32>>>(x: &mut T) {
    let (item, done) = crate::__ZrNext::zr_step(x);
    println!("{} {}", (item).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), done);
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let source: Source = Source { n: 3 };
    println!("{}", ::std::boxed::Box::pin(source.next()).await);
    let mut cursor: Cursor = ::std::boxed::Box::pin(source.__zr_iterator()).await;
    ::std::boxed::Box::pin(__zr_concrete_58(&mut cursor)).await;
    {
        match cursor { mut __zr_cursor_14 => {
            while let Some(item) = match ::std::boxed::Box::pin(__zr_cursor_14.next()).await { (__zr_tmp_15, false) => Some(__zr_tmp_15), _ => None } {
                println!("{}", (item).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
            }
        } }
    }
    ::std::boxed::Box::pin(__zr_concrete_60(&source)).await;
    let lazy: Lazy = Lazy { n: 7 };
    {
        match lazy.__zr_iterator2() { __zr_cursor_16 => {
            while let Some(item) = __zr_cursor_16.next().await {
                println!("{}", (item).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
            }
        } }
    }
    ::std::boxed::Box::pin(__zr_concrete_12(&lazy)).await;
    let xs: Vec<Option<i32>> = vec![Some(9)];
    __zr_concrete_13(&(xs));
}

pub(crate) async fn __zr_concrete_12(x: &Lazy) {
    ::std::boxed::Box::pin(__zr_concrete_21(x)).await;
}

pub(crate) fn __zr_concrete_13(x: &[Option<i32>]) {
    for (i, item) in (x).iter().enumerate() {
        println!("{} {}", i, (item).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    }
    println!("{}", (({ let __zr_tmp_19 = x; let mut __zr_tmp_17 = __zr_tmp_19.iter(); let __zr_tmp_20 = &(::std::boxed::Box::new(|item: &Option<i32>| !(item).is_some())); let mut __zr_tmp_21 = ::std::vec::Vec::new(); while let Some(__zr_tmp_18) = ::std::iter::Iterator::next(&mut __zr_tmp_17) { __zr_tmp_21.push((__zr_tmp_20)(__zr_tmp_18)); } __zr_tmp_21 }).len()));
    let mut __zr_found_72: bool = false;
    let primero = (x).get(0usize).inspect(|_| __zr_found_72 = true).and_then(|v| v.as_ref());
    let _: Option<ZrError> = (if __zr_found_72 { None } else { Some(ZrError::from(String::from("no hay un elemento en esa posición"))) });
    println!("{}", (primero).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}

pub(crate) async fn __zr_concrete_21(x: &Lazy) {
    {
        match x.__zr_iterator2() { __zr_cursor_23 => {
            let mut __zr_index_24: usize = 0;
            while let Some(item) = __zr_cursor_23.next().await {
                let i: usize = __zr_index_24;
                __zr_index_24 += 1;
                println!("{} {}", i, (item).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
            }
        } }
    }
    println!("{}", (({ match x.__zr_iterator2() { mut __zr_tmp_25 => { let __zr_tmp_27 = &(::std::boxed::Box::new(|item: &Option<i32>| !(item).is_some())); let mut __zr_tmp_28 = ::std::vec::Vec::new(); while let Some(__zr_tmp_26) = __zr_tmp_25.next().await { __zr_tmp_28.push((__zr_tmp_27)(&__zr_tmp_26)); } __zr_tmp_28 } } }).len()));
    let mut __zr_found_74: bool = false;
    let primero: Option<i32> = { match x.__zr_iterator2() { mut __zr_tmp_30 => { let __zr_tmp_32 = 0usize; let mut __zr_tmp_33 = None; let mut __zr_tmp_34: usize = 0; while let Some(__zr_tmp_31) = __zr_tmp_30.next().await { if __zr_tmp_34 == __zr_tmp_32 { __zr_tmp_33 = __zr_tmp_31; __zr_found_74 = true; break; } __zr_tmp_34 += 1; } __zr_tmp_33 } } };
    let _: Option<ZrError> = (if __zr_found_74 { None } else { Some(ZrError::from(String::from("no hay un elemento en esa posición"))) });
    println!("{}", (primero).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}

pub(crate) async fn __zr_concrete_58(x: &mut Cursor) {
    let (item, done) = ::std::boxed::Box::pin(x.next()).await;
    println!("{} {}", (item).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), done);
}

pub(crate) async fn __zr_concrete_60(x: &Source) {
    {
        match ::std::boxed::Box::pin(x.__zr_iterator()).await { mut __zr_cursor_35 => {
            let mut __zr_index_36: usize = 0;
            while let Some(item) = match ::std::boxed::Box::pin(__zr_cursor_35.next()).await { (__zr_tmp_37, false) => Some(__zr_tmp_37), _ => None } {
                let i: usize = __zr_index_36;
                __zr_index_36 += 1;
                println!("{} {}", i, (item).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
            }
        } }
    }
    println!("{}", (({ let mut __zr_tmp_38 = ::std::boxed::Box::pin(x.__zr_iterator()).await; let __zr_tmp_40 = &(::std::boxed::Box::new(|item: &Option<i32>| !(item).is_some())); let mut __zr_tmp_41 = ::std::vec::Vec::new(); while let Some(__zr_tmp_39) = match ::std::boxed::Box::pin(__zr_tmp_38.next()).await { (__zr_tmp_43, false) => Some(__zr_tmp_43), _ => None } { __zr_tmp_41.push((__zr_tmp_40)(&__zr_tmp_39)); } __zr_tmp_41 }).len()));
    let mut __zr_found_77: bool = false;
    let primero: Option<i32> = { let mut __zr_tmp_44 = ::std::boxed::Box::pin(x.__zr_iterator()).await; let __zr_tmp_46 = 0usize; let mut __zr_tmp_47 = None; let mut __zr_tmp_48: usize = 0; while let Some(__zr_tmp_45) = match ::std::boxed::Box::pin(__zr_tmp_44.next()).await { (__zr_tmp_49, false) => Some(__zr_tmp_49), _ => None } { if __zr_tmp_48 == __zr_tmp_46 { __zr_tmp_47 = __zr_tmp_45; __zr_found_77 = true; break; } __zr_tmp_48 += 1; } __zr_tmp_47 };
    let _: Option<ZrError> = (if __zr_found_77 { None } else { Some(ZrError::from(String::from("no hay un elemento en esa posición"))) });
    println!("{}", (primero).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}

impl crate::zr_rt::WorkerPool { const SYNC_CALLBACKS: bool = false; }
