#![forbid(unsafe_code)]
// Generado por zer desde refs_access.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

pub(crate) trait ZrErrorTrait: 'static + Send + Sync {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait>;
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait;
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait;
    fn __zr_report(&self) -> ::std::string::String { self.errmsg() }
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
    #[derive(Clone)]
    struct ChainedError(super::ZrError, super::ZrError);
    impl super::ZrErrorTrait for ChainedError {
        fn __zr_clone_error(&self) -> super::ZrError { Box::new(self.clone()) }
        fn __zr_error_view(&self) -> &dyn super::ZrErrorTrait { self }
        fn __zr_error_view_mut(&mut self) -> &mut dyn super::ZrErrorTrait { self }
        fn errmsg(&self) -> String { self.0.errmsg() }
        fn __zr_report(&self) -> String { format!("{}\nfallo anterior: {}", self.0.as_ref().__zr_report(), self.1.as_ref().__zr_report()) }
    }
    pub(super) fn caught_error(payload: ::std::boxed::Box<dyn ::std::any::Any + Send>) -> super::ZrError {
        let payload = match payload.downcast::<FailureChain>() {
            Ok(chain) => return Box::new(ChainedError(caught_error(chain.latest), caught_error(chain.previous))),
            Err(payload) => payload,
        };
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
        if let Some(chain) = payload.downcast_ref::<FailureChain>() { return format!("{}\nfallo anterior: {}", message(chain.latest.as_ref()), message(chain.previous.as_ref())); }
        if let Some(e) = payload.downcast_ref::<Failure>() { return e.message.clone(); }
        if let Some(e) = payload.downcast_ref::<super::ZrError>() { return e.as_ref().__zr_report(); }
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
                if let Some(error) = error { eprintln!("tarea huérfana: {}", error.as_ref().__zr_report()); }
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
        if let Some(error) = orphan { eprintln!("tarea huérfana: {}", error.as_ref().__zr_report()); }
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
        ::std::thread::spawn(move || { complete(state, execute(::zrrt::task::__zr_task(catch_future(body())))); });
        task
    }
    pub(super) fn run_tasks<F: Future<Output = ()>>(main: F) {
        run(|| {});
        let result = execute(::zrrt::task::__zr_task(catch_future(main)));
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
            let future = Box::pin(async move { complete(state, ::zrrt::task::__zr_task(catch_future(body())).await); });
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
                let future = async move { complete(state, ::zrrt::task::__zr_task(catch_future(body())).await); };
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
    struct FailureChain { latest: CleanupFailure, previous: CleanupFailure }
    pub(super) fn cleanup_failed<T>(result: &mut Result<T, CleanupFailure>, error: CleanupFailure) {
        match result {
            Ok(_) => *result = Err(error),
            Err(current) => {
                let previous = ::std::mem::replace(current, Box::new(()));
                *current = Box::new(FailureChain { latest: error, previous });
            }
        }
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
            let unwinding = ::std::thread::panicking();
            if let Some(error) = self.finish(unwinding) { if !unwinding { ::std::panic::resume_unwind(error); } }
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
            Err(error) => cleanup_failed(result, error),
            _ => {}
        }
    }
    pub(super) async fn cleanup_async<T>(result: &mut Result<T, Box<dyn ::std::any::Any + Send>>, original_failure: bool, action: impl Future<Output = ()>) {
        match catch_future(action).await {
            Err(error) => cleanup_failed(result, error),
            _ => {}
        }
    }
}

#[derive(Clone)]
struct State {
    n: i32,
    items: Vec<i32>,
}

#[derive(Clone)]
struct Lease {
    id: i32,
}

#[derive(Clone)]
struct Leases {
    items: Vec<Lease>,
}

#[derive(Clone, Copy)]
struct Counter {
    n: i32,
}

impl Lease {
    fn __zr_dispose(&self) {
        println!("drop {}", self.id);
    }

    fn get(&self) -> i32 {
        return self.id;
    }
}

impl Counter {
    fn add(&mut self, n: i32) {
        self.n += n;
    }

    fn get(&self) -> i32 {
        return self.n;
    }
}

impl ::std::ops::Drop for Lease {
    fn drop(&mut self) { self.__zr_dispose(); }
}

fn inspect(items: &[Lease]) {
    println!("{}", ((items).len()));
}

fn echo(n: i32) -> i32 {
    return n;
}

async fn readLease(lease: &::zrrt::refs::Ref<Lease>) -> i32 {
    '__zr_acquire_0: {
        let __zr_port_2 = &(lease);
        let __zr_port_2 = __zr_port_2.__zr_read();
        let __zr_permit_3 = match __zr_port_2.__zr_lock_async().await { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_0 };
        let __zr_locked_1 = &*__zr_permit_3.__zr_get();
        {
            return (*__zr_locked_1).get();
        }
    };
    return 0;
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let r: ::zrrt::refs::Ref<State> = ::zrrt::refs::Ref::__zr_new(State { n: 2, items: vec![3] });
    '__zr_acquire_4: {
        let __zr_port_6 = &(r);
        let __zr_port_6 = __zr_port_6.__zr_write();
        let __zr_permit_7 = match __zr_port_6.__zr_lock_async().await { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_4 };
        let __zr_locked_5 = &mut *__zr_permit_7.__zr_get_mut();
        let __zr_permit_7_body = __zr_permit_7.__zr_body();
        {
            (*__zr_locked_5).n += (*__zr_locked_5).n;
            {
                let __zr_tmp_9 = (0) as usize;
                let _ = &(((*__zr_locked_5).items)[__zr_tmp_9]);
                let __zr_tmp_8 = ((*__zr_locked_5).items)[(0) as usize];
                ((*__zr_locked_5).items)[__zr_tmp_9] += __zr_tmp_8;
            }
            println!("{} {}", (*__zr_locked_5).n, ((*__zr_locked_5).items)[(0) as usize] + ((*__zr_locked_5).items)[(0) as usize]);
        }
    };
    let (snapshot, snapshotErr) = (match '__zr_acquire_10: {
        let __zr_port_12 = &(r);
        let __zr_port_12 = __zr_port_12.__zr_read();
        let __zr_permit_13 = match __zr_port_12.__zr_lock_async().await { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_10 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_11 = &*__zr_permit_13.__zr_get();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_14: {
                break '__zr_blk_14 (*__zr_locked_11).n;
            }
        })
    } { ::std::result::Result::Ok(__zr_value_15) => (Some(__zr_value_15), None), ::std::result::Result::Err(__zr_error_16) => (None, Some(__zr_error_16)) });
    if (snapshotErr).is_some() {
        crate::zr_rt::raise((*((snapshotErr).as_ref().unwrap())).clone());
    }
    let n: i32 = (match snapshot { Some(__zr_tmp_17) => __zr_tmp_17, None => 0 });
    let t: crate::zr_rt::Task<i32> = {
        let mut __zr_capture_18 = n;
        crate::zr_rt::launch_task!(move || async move {
            '__zr_blk_19: {
                break '__zr_blk_19 echo(__zr_capture_18);
            }
        })
    };
    '__zr_acquire_20: {
        let __zr_port_22 = &(r);
        let __zr_port_22 = __zr_port_22.__zr_write();
        let __zr_permit_23 = match __zr_port_22.__zr_lock_async().await { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_20 };
        let __zr_locked_21 = &mut *__zr_permit_23.__zr_get_mut();
        let __zr_permit_23_body = __zr_permit_23.__zr_body();
        {
            (*__zr_locked_21).n = 9;
        }
    };
    let (tValue, _tErr) = (match (t).wait_copy().await { ::std::result::Result::Ok(__zr_value_24) => (Some(__zr_value_24), None), ::std::result::Result::Err(__zr_error_25) => (None, Some(__zr_error_25)) });
    println!("{}", (tValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    '__zr_acquire_26: {
        let __zr_port_28 = &(r);
        let __zr_port_28 = __zr_port_28.__zr_read();
        let __zr_permit_29 = match __zr_port_28.__zr_lock_async().await { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_26 };
        let __zr_locked_27 = &*__zr_permit_29.__zr_get();
        {
            println!("{}", (*__zr_locked_27).n);
        }
    };
    let c: ::zrrt::refs::Ref<Counter> = ::zrrt::refs::Ref::__zr_new(Counter { n: 0 });
    '__zr_acquire_30: {
        let __zr_port_32 = &(c);
        let __zr_port_32 = __zr_port_32.__zr_write();
        let __zr_permit_33 = match __zr_port_32.__zr_lock_async().await { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_30 };
        let __zr_locked_31 = &mut *__zr_permit_33.__zr_get_mut();
        let __zr_permit_33_body = __zr_permit_33.__zr_body();
        {
            let mut __zr_pending_36: ::std::option::Option<()> = ::std::option::Option::None;
            let __zr_once_40 = crate::zr_rt::Once;
            let mut __zr_result_41 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_40);
                __zr_pending_36 = ::std::option::Option::Some(());
                (*__zr_locked_31).add(1);
            }));
            let __zr_failed_42 = __zr_result_41.is_err();
            let mut __zr_cleanup_result_43: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some(()) = __zr_pending_36.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_43, __zr_failed_42, || {
                    (*__zr_locked_31).add(2);
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_44) = __zr_cleanup_result_43 { crate::zr_rt::cleanup_failed(&mut __zr_result_41, __zr_cleanup_failure_44); }
            match __zr_result_41 {
                Ok(__zr_tmp_38) => {
                    __zr_tmp_38
                },
                Err(__zr_tmp_39) => {
                    ::std::panic::resume_unwind(__zr_tmp_39)
                },
            }
        }
    };
    '__zr_acquire_45: {
        let __zr_port_47 = &(c);
        let __zr_port_47 = __zr_port_47.__zr_read();
        let __zr_permit_48 = match __zr_port_47.__zr_lock_async().await { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_45 };
        let __zr_locked_46 = &*__zr_permit_48.__zr_get();
        {
            println!("{}", (*__zr_locked_46).get());
        }
    };
    '__zr_blk_49: for i in 0..4 {
        '__zr_acquire_50: {
            let __zr_port_52 = &(c);
            let __zr_port_52 = __zr_port_52.__zr_write();
            let __zr_permit_53 = match __zr_port_52.__zr_lock_async().await { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_50 };
            let __zr_locked_51 = &mut *__zr_permit_53.__zr_get_mut();
            let __zr_permit_53_body = __zr_permit_53.__zr_body();
            {
                (*__zr_locked_51).add(1);
                if i == 1 {
                    break '__zr_blk_49;
                }
            }
        };
    }
    '__zr_acquire_54: {
        let __zr_port_56 = &(c);
        let __zr_port_56 = __zr_port_56.__zr_write();
        let __zr_permit_57 = match __zr_port_56.__zr_lock_async().await { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_54 };
        let __zr_locked_55 = &mut *__zr_permit_57.__zr_get_mut();
        let __zr_permit_57_body = __zr_permit_57.__zr_body();
        {
            (*__zr_locked_55).add(10);
        }
    };
    '__zr_acquire_58: {
        let __zr_port_60 = &(c);
        let __zr_port_60 = __zr_port_60.__zr_read();
        let __zr_permit_61 = match __zr_port_60.__zr_lock_async().await { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_58 };
        let __zr_locked_59 = &*__zr_permit_61.__zr_get();
        {
            println!("{}", (*__zr_locked_59).get());
        }
    };
    {
        match crate::zr_rt::catch_future(async {
            '__zr_acquire_63: {
                let __zr_port_65 = &(c);
                let __zr_port_65 = __zr_port_65.__zr_write();
                let __zr_permit_66 = match __zr_port_65.__zr_lock_async().await { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_63 };
                let __zr_locked_64 = &mut *__zr_permit_66.__zr_get_mut();
                let __zr_permit_66_body = __zr_permit_66.__zr_body();
                {
                    (*__zr_locked_64).add(1);
                    crate::zr_rt::fail(&("fallo").to_string());
                }
            }
        }).await {
            Ok(__zr_tmp_67) => __zr_tmp_67,
            Err(__zr_tmp_68) => {
                let mut e = crate::zr_rt::caught_error(__zr_tmp_68);
                {
                    println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                }
            },
        }
    };
    let vista: ::zrrt::refs::VRef<Counter> = c.__zr_view();
    let rechazado: Option<ZrError> = ('__zr_acquire_69: {
        let __zr_port_71 = &(vista);
        let __zr_port_71 = __zr_port_71.__zr_read();
        let __zr_group_72 = ::zrrt::refs::Group::new(::std::vec![__zr_port_71.__zr_target()]).__zr_options(::zrrt::refs::LockOptions { immediate: false, poisoned_error: true, token: None });
        let __zr_permit_73 = match __zr_group_72.__zr_lock_async().await { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_69 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_70 = &*__zr_port_71.__zr_get(&__zr_permit_73);
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_74: {
                println!("no entra");
            }
        })
    }).err();
    println!("{}", (rechazado).is_some());
    '__zr_acquire_75: {
        let __zr_port_77 = &(c);
        let __zr_port_77 = __zr_port_77.__zr_write();
        let __zr_permit_78 = match __zr_port_77.__zr_lock_async().await { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_75 };
        let __zr_locked_76 = &mut *__zr_permit_78.__zr_get_mut();
        let __zr_permit_78_body = __zr_permit_78.__zr_body();
        {
            (*__zr_locked_76).add(2);
        }
    };
    '__zr_acquire_79: {
        let __zr_port_81 = &(c);
        let __zr_port_81 = __zr_port_81.__zr_read();
        let __zr_permit_82 = match __zr_port_81.__zr_lock_async().await { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_79 };
        let __zr_locked_80 = &*__zr_permit_82.__zr_get();
        {
            println!("{}", (*__zr_locked_80).get());
        }
    };
    let leases: ::zrrt::refs::Ref<Leases> = ::zrrt::refs::Ref::__zr_new(Leases { items: vec![Lease { id: 1 }] });
    '__zr_acquire_83: {
        let __zr_port_85 = &(leases);
        let __zr_port_85 = __zr_port_85.__zr_read();
        let __zr_permit_86 = match __zr_port_85.__zr_lock_async().await { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_83 };
        let __zr_locked_84 = &*__zr_permit_86.__zr_get();
        {
            println!("{}", (((*__zr_locked_84).items).len()));
            println!("{}", ((*__zr_locked_84).items)[(0) as usize].id + ((*__zr_locked_84).items)[(0) as usize].id);
            inspect(&((*__zr_locked_84).items));
            {
                '__zr_blk_87: {
                    let copied: Vec<Lease> = (&((*__zr_locked_84).items)).to_vec();
                    println!("{}", ((copied).len()));
                }
            };
        }
    };
    println!("read done");
    let numbers: ::zrrt::refs::Ref<Vec<i32>> = ::zrrt::refs::Ref::__zr_new(vec![1]);
    '__zr_acquire_88: {
        let __zr_port_90 = &(numbers);
        let __zr_port_90 = __zr_port_90.__zr_write();
        let __zr_permit_91 = match __zr_port_90.__zr_lock_async().await { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_88 };
        let __zr_locked_89 = &mut *__zr_permit_91.__zr_get_mut();
        let __zr_permit_91_body = __zr_permit_91.__zr_body();
        {
            { let __zr_tmp_92 = 2; let __zr_tmp_93 = &mut ((*__zr_locked_89)); __zr_tmp_93.push(__zr_tmp_92);  };
            {
                let __zr_tmp_95 = (0) as usize;
                let _ = &(((*__zr_locked_89))[__zr_tmp_95]);
                let __zr_tmp_94 = 3;
                ((*__zr_locked_89))[__zr_tmp_95] += __zr_tmp_94;
            }
        }
    };
    '__zr_acquire_96: {
        let __zr_port_98 = &(numbers);
        let __zr_port_98 = __zr_port_98.__zr_read();
        let __zr_permit_99 = match __zr_port_98.__zr_lock_async().await { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_96 };
        let __zr_locked_97 = &*__zr_permit_99.__zr_get();
        {
            println!("{}", (((*__zr_locked_97)).len()));
            println!("{}", ((*__zr_locked_97))[(0) as usize] + ((*__zr_locked_97))[(1) as usize]);
        }
    };
    let taskKey: ::zrrt::refs::Ref<Lease> = ::zrrt::refs::Ref::__zr_new(Lease { id: 7 });
    let work: crate::zr_rt::Task<()> = {
        let mut __zr_capture_100 = taskKey;
        crate::zr_rt::thread(move || async move {
            '__zr_blk_101: {
                '__zr_acquire_102: {
                    let __zr_port_104 = &(__zr_capture_100);
                    let __zr_port_104 = __zr_port_104.__zr_read();
                    let __zr_permit_105 = match __zr_port_104.__zr_lock_async().await { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_102 };
                    let __zr_locked_103 = &*__zr_permit_105.__zr_get();
                    {
                        println!("{}", (*__zr_locked_103).id);
                    }
                };
                println!("task");
            }
        })
    };
    let _ = (work).wait().await;
    println!("task done");
    let callKey: ::zrrt::refs::Ref<Lease> = ::zrrt::refs::Ref::__zr_new(Lease { id: 8 });
    let call: crate::zr_rt::Task<i32> = {
        let mut __zr_capture_106 = callKey;
        crate::zr_rt::thread(move || async move {
            '__zr_blk_107: {
                break '__zr_blk_107 ::std::boxed::Box::pin(readLease(&__zr_capture_106)).await;
            }
        })
    };
    let (callValue, _callErr) = (match (call).wait_copy().await { ::std::result::Result::Ok(__zr_value_108) => (Some(__zr_value_108), None), ::std::result::Result::Err(__zr_error_109) => (None, Some(__zr_error_109)) });
    println!("{}", (callValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}

impl crate::zr_rt::WorkerPool { const SYNC_CALLBACKS: bool = false; }
