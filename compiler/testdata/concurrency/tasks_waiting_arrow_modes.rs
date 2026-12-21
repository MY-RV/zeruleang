#![forbid(unsafe_code)]
// Generado por zer desde tasks_waiting_arrow_modes.zr. No editar.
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
    pub(crate) struct Task<T> { state: Arc<Mutex<State<T>>>, published: Arc<OnceLock<Publication<T>>> }
    impl<T> Clone for Task<T> {
        fn clone(&self) -> Self {
            self.state.lock().unwrap().handles += 1;
            Self { state: self.state.clone(), published: self.published.clone() }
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
    fn receipt<T>() -> Task<T> { Task { state: Arc::new(Mutex::new(State { value: None, order: 0, observed: false, handles: 1, wakers: Vec::new() })), published: Arc::new(OnceLock::new()) } }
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
    pub(super) fn all<T: Send + Sync + 'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<Vec<T>> {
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
    pub(super) fn allSettled<T: Send + Sync + 'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<Vec<Result<T, super::ZrError>>> {
        for task in &tasks { task.state.lock().unwrap().observed = true; }
        spawn(move || async move {
            let mut values = Vec::with_capacity(tasks.len());
            for task in tasks { values.push(task.poll_result(extract).await); }
            values
        })
    }
    pub(super) fn race<T: Send + Sync + 'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<T> {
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
    pub(super) fn any<T: Send + Sync + 'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<T> {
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
    // Cada espera recibe una fachada del mismo error. No se ejecuta el clon
    // del tipo que lo produjo.
    #[derive(Clone)]
    struct SharedFailure(Arc<dyn super::ZrErrorTrait>);
    impl super::ZrErrorTrait for SharedFailure {
        fn __zr_clone_error(&self) -> super::ZrError { Box::new(self.clone()) }
        fn __zr_error_view(&self) -> &dyn super::ZrErrorTrait { self }
        fn __zr_error_view_mut(&mut self) -> &mut dyn super::ZrErrorTrait { self }
        fn errmsg(&self) -> String { self.0.errmsg() }
    }
    type Publication<T> = Result<::zrrt::refs::IRef<T>, SharedFailure>;
    fn deliver<T>(value: &Publication<T>) -> Result<::zrrt::refs::IRef<T>, super::ZrError> {
        value.clone().map_err(|error| Box::new(error) as super::ZrError)
    }
    impl<T> Task<T> {
        // La primera espera que llega a tiempo publica bajo el mismo mutex
        // que complete, aunque la tarea terminara antes de crear el iref.
        fn publish(&self, state: &mut State<T>) -> Option<Result<::zrrt::refs::IRef<T>, super::ZrError>> {
            let slot = state.value.as_mut()?;
            let result = self.published.get_or_init(|| match ::std::mem::replace(slot, Ok(None)) {
                Ok(Some(value)) => Ok(::zrrt::refs::IRef::__zr_new(value)),
                Ok(None) => Err(SharedFailure(Arc::from(super::ZrError::from("el resultado de la tarea ya fue retirado".to_owned())))),
                Err(error) => Err(SharedFailure(Arc::from(error))),
            });
            Some(deliver(result))
        }
        pub(crate) async fn wait_shared(&self) -> Result<::zrrt::refs::IRef<T>, super::ZrError> {
            if let Some(result) = self.published.get() { return deliver(result); }
            ::std::future::poll_fn(|cx| {
                let mut state = self.state.lock().unwrap();
                state.observed = true;
                match self.publish(&mut state) {
                    Some(result) => Poll::Ready(result),
                    None => { listen(&mut state, cx); Poll::Pending }
                }
            }).await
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
    pub(crate) type ArrowFuture<'a, R> = Pin<Box<dyn Future<Output = R> + Send + 'a>>;
    type LocalArrowFuture<'a, R> = Pin<Box<dyn Future<Output = R> + 'a>>;
    // Send callbacks move a fresh copy of each capture and input into the
    // returned future. Rust stable cannot put a Send bound on an AsyncFn's
    // anonymous return future, so borrowing callbacks retain the lending
    // AsyncFn representation below.
    pub(crate) trait ArrowOnce<A, R> {
        fn call_once<'a>(self: Box<Self>, args: A) -> ArrowFuture<'a, R> where Self: 'a, A: 'a, R: 'a;
    }
    pub(crate) trait ArrowMut<A, R>: ArrowOnce<A, R> {
        fn call_mut<'a>(&'a mut self, args: A) -> ArrowFuture<'a, R> where A: 'a, R: 'a;
    }
    pub(crate) trait Arrow<A, R>: ArrowMut<A, R> {
        fn call<'a>(&'a self, args: A) -> ArrowFuture<'a, R> where A: 'a, R: 'a;
    }
    impl<A, R, F: FnOnce(A) -> ArrowFuture<'static, R> + Send> ArrowOnce<A, R> for F {
        fn call_once<'a>(self: Box<Self>, args: A) -> ArrowFuture<'a, R> where Self: 'a, A: 'a, R: 'a {
            (*self)(args)
        }
    }
    impl<A, R, F: FnMut(A) -> ArrowFuture<'static, R> + Send> ArrowMut<A, R> for F {
        fn call_mut<'a>(&'a mut self, args: A) -> ArrowFuture<'a, R> where A: 'a, R: 'a {
            self(args)
        }
    }
    impl<A, R, F: Fn(A) -> ArrowFuture<'static, R> + Send> Arrow<A, R> for F {
        fn call<'a>(&'a self, args: A) -> ArrowFuture<'a, R> where A: 'a, R: 'a {
            self(args)
        }
    }
    pub(crate) trait LocalArrowOnce<A, R> {
        fn call_once<'a>(self: Box<Self>, args: A) -> LocalArrowFuture<'a, R> where Self: 'a, A: 'a, R: 'a;
    }
    pub(crate) trait LocalArrowMut<A, R>: LocalArrowOnce<A, R> {
        fn call_mut<'a>(&'a mut self, args: A) -> LocalArrowFuture<'a, R> where A: 'a, R: 'a;
    }
    pub(crate) trait LocalArrow<A, R>: LocalArrowMut<A, R> {
        fn call<'a>(&'a self, args: A) -> LocalArrowFuture<'a, R> where A: 'a, R: 'a;
    }
    impl<A, R, F: ::std::ops::AsyncFnOnce(A) -> R> LocalArrowOnce<A, R> for F {
        fn call_once<'a>(self: Box<Self>, args: A) -> LocalArrowFuture<'a, R> where Self: 'a, A: 'a, R: 'a {
            Box::pin(async move { (*self)(args).await })
        }
    }
    impl<A, R, F: ::std::ops::AsyncFnMut(A) -> R> LocalArrowMut<A, R> for F {
        fn call_mut<'a>(&'a mut self, args: A) -> LocalArrowFuture<'a, R> where A: 'a, R: 'a {
            Box::pin(async move { self(args).await })
        }
    }
    impl<A, R, F: ::std::ops::AsyncFn(A) -> R> LocalArrow<A, R> for F {
        fn call<'a>(&'a self, args: A) -> LocalArrowFuture<'a, R> where A: 'a, R: 'a {
            Box::pin(async move { self(args).await })
        }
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

async fn call<T: ::std::clone::Clone + 'static + Send + Sync>(f: &(dyn crate::zr_rt::Arrow<(), T> + Send + Sync)) -> T {
    return (f).call(()).await;
}

fn forward(f: ::std::boxed::Box<dyn crate::zr_rt::ArrowOnce<(), i32> + Send + Sync>) -> ::std::boxed::Box<dyn crate::zr_rt::ArrowOnce<(), i32> + Send + Sync> {
    return f;
}

async fn push(f: &mut (dyn crate::zr_rt::LocalArrowMut<(), i32> + Send + Sync)) -> i32 {
    return crate::zr_rt::execute((f).call_mut(()));
}

fn plain() -> i32 {
    return 3;
}

fn seq(t: ::zrrt::refs::IRef<crate::zr_rt::Task<i32>>) -> crate::zr_rt::Yield<'static, i32> {
    return {
        let mut __zr_capture_0 = t;
        crate::zr_rt::Yield::new(move |__zr_yield_1| async move {
            '__zr_blk_2: {
                let f: ::std::boxed::Box<dyn crate::zr_rt::Arrow<(), i32> + Send + Sync + '_> = (::std::boxed::Box::new(|(): ()| -> crate::zr_rt::ArrowFuture<'static, i32> { let __zr_arrow_capture_3 = (__zr_capture_0).clone(); ::std::boxed::Box::pin(async move { {
                    let (value, err) = (match ((*(__zr_arrow_capture_3).__zr_get())).wait_shared().await { ::std::result::Result::Ok(__zr_value_4) => (Some(__zr_value_4), None), ::std::result::Result::Err(__zr_error_5) => (None, Some(__zr_error_5)) });
                    if (err).is_some() {
                        crate::zr_rt::raise((*((err).as_ref().unwrap())).clone());
                    }
                    return (*((value).as_ref().unwrap()).__zr_get());
                } }) }) as ::std::boxed::Box<dyn crate::zr_rt::Arrow<(), i32> + Send + Sync + '_>);
                __zr_yield_1.emit(crate::zr_rt::execute(call::<i32>(&*(f)))).await;
            }
        })
    };
}

async fn readText(f: &(dyn for<'cb> crate::zr_rt::Arrow<(&'cb str,), i32> + Send + Sync), msg: &str) -> i32 {
    return (f).call((msg,)).await;
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let a: crate::zr_rt::Task<i32> = {
        crate::zr_rt::launch_task!(move || async move {
            '__zr_blk_6: {
                break '__zr_blk_6 2;
            }
        })
    };
    let shared: ::zrrt::refs::IRef<crate::zr_rt::Task<i32>> = ::zrrt::refs::IRef::__zr_new(a);
    let other: ::zrrt::refs::IRef<crate::zr_rt::Task<i32>> = <::zrrt::refs::IRef<crate::zr_rt::Task<i32>> as ::std::clone::Clone>::clone(&(shared));
    let f: ::std::boxed::Box<dyn crate::zr_rt::ArrowOnce<(), i32> + Send + Sync + '_> = forward((::std::boxed::Box::new(move |(): ()| -> crate::zr_rt::ArrowFuture<'static, i32> { let __zr_arrow_capture_7 = (shared).clone(); ::std::boxed::Box::pin(async move { {
        let (n, err) = (match ((*(__zr_arrow_capture_7).__zr_get())).wait_shared().await { ::std::result::Result::Ok(__zr_value_8) => (Some(__zr_value_8), None), ::std::result::Result::Err(__zr_error_9) => (None, Some(__zr_error_9)) });
        if (err).is_some() {
            crate::zr_rt::raise((*((err).as_ref().unwrap())).clone());
        }
        return (*((n).as_ref().unwrap()).__zr_get());
    } }) }) as ::std::boxed::Box<dyn crate::zr_rt::Arrow<(), i32> + Send + Sync + '_>));
    println!("{}", (f).call_once(()).await + ::std::boxed::Box::pin(call::<i32>(&*((::std::boxed::Box::new(move |(): ()| -> crate::zr_rt::ArrowFuture<'static, i32> { ::std::boxed::Box::pin(async move { (plain)() }) }) as ::std::boxed::Box<dyn crate::zr_rt::Arrow<(), i32> + Send + Sync + '_>)))).await);
    let mut counter: i32 = 1;
    let t: crate::zr_rt::Task<i32> = {
        crate::zr_rt::launch_task!(move || async move {
            '__zr_blk_10: {
                break '__zr_blk_10 4;
            }
        })
    };
    let mut changing: ::std::boxed::Box<dyn crate::zr_rt::LocalArrowMut<(), i32> + Send + Sync + '_> = (::std::boxed::Box::new(async |(): ()| { {
        let (n, err) = (match (t).wait_copy().await { ::std::result::Result::Ok(__zr_value_11) => (Some(__zr_value_11), None), ::std::result::Result::Err(__zr_error_12) => (None, Some(__zr_error_12)) });
        if (err).is_some() {
            crate::zr_rt::raise((*((err).as_ref().unwrap())).clone());
        }
        counter += (n).unwrap();
        return counter;
    } }) as ::std::boxed::Box<dyn crate::zr_rt::LocalArrowMut<(), i32> + Send + Sync + '_>);
    println!("{}", ::std::boxed::Box::pin(push(&mut *(changing))).await);
    println!("{}", ::std::boxed::Box::pin(push(&mut *(changing))).await);
    let s: crate::zr_rt::Yield<'_, i32> = seq(other);
    {
        match s { __zr_cursor_13 => {
            while let Some(value) = __zr_cursor_13.next().await {
                println!("{}", value);
            }
        } }
    }
    let textTask: crate::zr_rt::Task<i32> = {
        crate::zr_rt::launch_task!(move || async move {
            '__zr_blk_14: {
                break '__zr_blk_14 3;
            }
        })
    };
    let read: ::std::boxed::Box<dyn for<'cb> crate::zr_rt::Arrow<(&'cb str,), i32> + Send + Sync + '_> = (::std::boxed::Box::new(|(msg,): (&str,)| -> crate::zr_rt::ArrowFuture<'static, i32> { let __zr_arrow_capture_15 = (textTask).clone(); let __zr_arrow_arg_16 = msg.to_string(); ::std::boxed::Box::pin(async move { {
        let (value, err) = (match (__zr_arrow_capture_15).wait_copy().await { ::std::result::Result::Ok(__zr_value_17) => (Some(__zr_value_17), None), ::std::result::Result::Err(__zr_error_18) => (None, Some(__zr_error_18)) });
        if (err).is_some() {
            crate::zr_rt::raise((*((err).as_ref().unwrap())).clone());
        }
        if ((&__zr_arrow_arg_16).to_string() == ("ok").to_string()) {
            return (value).unwrap();
        }
        return 0;
    } }) }) as ::std::boxed::Box<dyn for<'cb> crate::zr_rt::Arrow<(&'cb str,), i32> + Send + Sync + '_>);
    println!("{}", ::std::boxed::Box::pin(readText(&*(read), "ok")).await);
}

impl crate::zr_rt::WorkerPool { const SYNC_CALLBACKS: bool = true; }
