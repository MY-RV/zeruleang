#![forbid(unsafe_code)]
// Generado por zer desde blocks_behavior.zr. No editar.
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
        if let Some(chain) = payload.downcast_ref::<FailureChain>() { return is_arithmetic_origin(chain.latest.as_ref(), origin); }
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
        ::std::panic::set_hook(::std::boxed::Box::new(|_| PANIC_ORIGIN.with(|p| p.set(CURRENT_ORIGIN.with(|c| c.get())))));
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
    impl<T> Task<T> {
        pub(crate) async fn wait_borrowed(&self) -> Result<T, super::ZrError> { self.poll_result(Option::take).await }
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
        let origin = PANIC_ORIGIN.with(|p| p.get());
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(action)) {
            Err(error) => cleanup_failed(result, error),
            _ => { if original_failure || result.is_err() { PANIC_ORIGIN.with(|p| p.set(origin)); } }
        }
    }
    pub(super) async fn cleanup_async<T>(result: &mut Result<T, Box<dyn ::std::any::Any + Send>>, original_failure: bool, action: impl Future<Output = ()>) {
        let origin = PANIC_ORIGIN.with(|p| p.get());
        match catch_future(action).await {
            Err(error) => cleanup_failed(result, error),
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
    return i8::checked_mul(n, 2i8).expect("attempt to calculate with overflow");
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

fn quietClose() {
    let __zr_call_origin_22 = crate::zr_rt::arrow_origin();
    let __zr_origin_23 = crate::zr_rt::Origin::enter(__zr_call_origin_22);
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let __zr_call_origin_24 = crate::zr_rt::arrow_origin();
    let __zr_origin_25 = crate::zr_rt::Origin::enter(__zr_call_origin_24);
    let withDefer: i32 = {
        '__zr_blk_26: {
            let mut __zr_pending_31: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
            enum __zr_flow_32<Value, Exit0> {
                Value(Value),
                Exit0(Exit0),
            }
            let __zr_once_35 = crate::zr_rt::Once;
            let mut __zr_result_36 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_32<(), i32> {
                ::std::mem::drop(__zr_once_35);
                __zr_flow_32::Value({
                    let __zr_defer_origin_27 = __zr_call_origin_24;
                    __zr_pending_31 = ::std::option::Option::Some((__zr_defer_origin_27,));
                    return __zr_flow_32::Exit0(2);
                })
            }));
            let __zr_failed_37 = __zr_result_36.is_err();
            let mut __zr_cleanup_result_38: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some((mut __zr_deferred_28,)) = __zr_pending_31.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_38, __zr_failed_37, || {
                    let mut __zr_deferred_28 = __zr_deferred_28;
                    let __zr_origin_39 = crate::zr_rt::Origin::enter(__zr_deferred_28);
                    {
                        crate::zr_rt::launch_task!(move || async move {
                            match crate::zr_rt::catch_future(async {
                                '__zr_blk_41: {
                                    break '__zr_blk_41 one();
                                }
                            }).await {
                                Ok(__zr_tmp_42) => {
                                    __zr_tmp_42
                                },
                                Err(__zr_tmp_43) => {
                                    let _ = crate::zr_rt::caught_error(__zr_tmp_43);
                                    '__zr_blk_41: {
                                        break '__zr_blk_41 1;
                                    }
                                },
                            }
                        })
                    };
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_44) = __zr_cleanup_result_38 { crate::zr_rt::cleanup_failed(&mut __zr_result_36, __zr_cleanup_failure_44); }
            match __zr_result_36 {
                Ok(__zr_flow_32::Value(__zr_tmp_33)) => {
                    unreachable!()
                },
                Ok(__zr_flow_32::Exit0(__zr_tmp_33)) => {
                    break '__zr_blk_26 __zr_tmp_33;
                },
                Err(__zr_tmp_34) => {
                    ::std::panic::resume_unwind(__zr_tmp_34)
                },
            }
        }
    };
    println!("{}", withDefer);
    let (partial, partialErr) = (match {
        let __zr_origin_45 = crate::zr_rt::origin();
        match crate::zr_rt::catch_future(async {
            let __zr_origin_47 = crate::zr_rt::Origin::enter(Some(__zr_origin_45));
            match crate::zr_rt::catch_future(async {
                '__zr_blk_49: {
                    break '__zr_blk_49 Some(__zr_checked_0(100i8, __zr_origin_45));
                }
            }).await {
                Ok(__zr_tmp_50) => {
                    __zr_tmp_50
                },
                Err(__zr_tmp_51) => {
                    let _ = crate::zr_rt::caught_error(__zr_tmp_51);
                    '__zr_blk_49: {
                        break '__zr_blk_49 None;
                    }
                },
            }
        }).await {
            Ok(__zr_tmp_52) => {
                ::std::result::Result::Ok(__zr_tmp_52)
            },
            Err(__zr_tmp_53) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_53.as_ref(), __zr_origin_45) { ::std::panic::resume_unwind(__zr_tmp_53); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_53))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_54) => (Some(__zr_value_54), None), ::std::result::Result::Err(__zr_error_55) => (None, Some(__zr_error_55)) });
    if !(partialErr).is_some() {
        println!("{} {}", ((partial).as_ref().unwrap()).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (partialErr).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    }
    let (quietValue, quietErr) = (match {
        let __zr_origin_56 = crate::zr_rt::origin();
        match crate::zr_rt::catch_future(async {
            let __zr_origin_58 = crate::zr_rt::Origin::enter(Some(__zr_origin_56));
            '__zr_blk_59: {
                break '__zr_blk_59 quiet();
            }
        }).await {
            Ok(__zr_tmp_60) => {
                ::std::result::Result::Ok(__zr_tmp_60)
            },
            Err(__zr_tmp_61) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_61.as_ref(), __zr_origin_56) { ::std::panic::resume_unwind(__zr_tmp_61); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_61))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_62) => (Some(__zr_value_62), None), ::std::result::Result::Err(__zr_error_63) => (None, Some(__zr_error_63)) });
    if !(quietErr).is_some() {
        println!("{}", ((quietValue).as_ref().unwrap()).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    }
    let (n, e) = (match {
        let __zr_origin_64 = crate::zr_rt::origin();
        match crate::zr_rt::catch_future(async {
            let __zr_origin_66 = crate::zr_rt::Origin::enter(Some(__zr_origin_64));
            '__zr_blk_67: {
                break '__zr_blk_67 __zr_checked_0(100i8, __zr_origin_64);
            }
        }).await {
            Ok(__zr_tmp_68) => {
                ::std::result::Result::Ok(__zr_tmp_68)
            },
            Err(__zr_tmp_69) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_69.as_ref(), __zr_origin_64) { ::std::panic::resume_unwind(__zr_tmp_69); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_69))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_70) => (Some(__zr_value_70), None), ::std::result::Result::Err(__zr_error_71) => (None, Some(__zr_error_71)) });
    println!("{} {}", (n).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (e).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    {
        match crate::zr_rt::catch_future(async {
            '__zr_blk_73: {
                let (a, b) = (match {
                    let __zr_origin_74 = crate::zr_rt::origin();
                    match crate::zr_rt::catch_future(async {
                        let __zr_origin_76 = crate::zr_rt::Origin::enter(Some(__zr_origin_74));
                        '__zr_blk_77: {
                            break '__zr_blk_77 double(100i8);
                        }
                    }).await {
                        Ok(__zr_tmp_78) => {
                            ::std::result::Result::Ok(__zr_tmp_78)
                        },
                        Err(__zr_tmp_79) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_79.as_ref(), __zr_origin_74) { ::std::panic::resume_unwind(__zr_tmp_79); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_79))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_80) => (Some(__zr_value_80), None), ::std::result::Result::Err(__zr_error_81) => (None, Some(__zr_error_81)) });
                println!("{}", (a).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
                println!("{}", (b).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
            }
        }).await {
            Ok(__zr_tmp_82) => {
                __zr_tmp_82
            },
            Err(__zr_tmp_83) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_83);
                '__zr_blk_73: {
                    println!("expression escaped");
                }
            },
        }
    };
    {
        match crate::zr_rt::catch_future(async {
            '__zr_blk_85: {
                let (a, b) = (match {
                    let __zr_origin_86 = crate::zr_rt::origin();
                    match crate::zr_rt::catch_future(async {
                        let __zr_origin_88 = crate::zr_rt::Origin::enter(Some(__zr_origin_86));
                        '__zr_blk_89: {
                            break '__zr_blk_89 __zr_checked_2(100i8, __zr_origin_86);
                        }
                    }).await {
                        Ok(__zr_tmp_90) => {
                            ::std::result::Result::Ok(__zr_tmp_90)
                        },
                        Err(__zr_tmp_91) => {
                            if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_91.as_ref(), __zr_origin_86) { ::std::panic::resume_unwind(__zr_tmp_91); }
                            ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_91))
                        },
                    }
                } { ::std::result::Result::Ok(__zr_value_92) => (Some(__zr_value_92), None), ::std::result::Result::Err(__zr_error_93) => (None, Some(__zr_error_93)) });
                println!("{}", (a).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
                println!("{}", (b).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
            }
        }).await {
            Ok(__zr_tmp_94) => {
                __zr_tmp_94
            },
            Err(__zr_tmp_95) => {
                let _ = crate::zr_rt::caught_error(__zr_tmp_95);
                '__zr_blk_85: {
                    println!("callee escaped");
                }
            },
        }
    };
    let (rescued, re) = (match {
        let __zr_origin_96 = crate::zr_rt::origin();
        match crate::zr_rt::catch_future(async {
            let __zr_origin_98 = crate::zr_rt::Origin::enter(Some(__zr_origin_96));
            match crate::zr_rt::catch_future(async {
                '__zr_blk_100: {
                    break '__zr_blk_100 __zr_checked_0(100i8, __zr_origin_96);
                }
            }).await {
                Ok(__zr_tmp_101) => {
                    __zr_tmp_101
                },
                Err(__zr_tmp_102) => {
                    let _ = crate::zr_rt::caught_error(__zr_tmp_102);
                    '__zr_blk_100: {
                        break '__zr_blk_100 8i8;
                    }
                },
            }
        }).await {
            Ok(__zr_tmp_103) => {
                ::std::result::Result::Ok(__zr_tmp_103)
            },
            Err(__zr_tmp_104) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_104.as_ref(), __zr_origin_96) { ::std::panic::resume_unwind(__zr_tmp_104); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_104))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_105) => (Some(__zr_value_105), None), ::std::result::Result::Err(__zr_error_106) => (None, Some(__zr_error_106)) });
    println!("{} {}", (rescued).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (re).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (v, ve) = (match {
        let __zr_origin_107 = crate::zr_rt::origin();
        match crate::zr_rt::catch_future(async {
            let __zr_origin_109 = crate::zr_rt::Origin::enter(Some(__zr_origin_107));
            '__zr_blk_110: {
                break '__zr_blk_110 Some(one());
            }
        }).await {
            Ok(__zr_tmp_111) => {
                ::std::result::Result::Ok(__zr_tmp_111)
            },
            Err(__zr_tmp_112) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_112.as_ref(), __zr_origin_107) { ::std::panic::resume_unwind(__zr_tmp_112); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_112))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_113) => (Some(__zr_value_113), None), ::std::result::Result::Err(__zr_error_114) => (None, Some(__zr_error_114)) });
    if !(ve).is_some() {
        println!("{} {}", ((v).as_ref().unwrap()).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (ve).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    }
    let t: crate::zr_rt::Task<Option<i32>> = {
        crate::zr_rt::launch_task!(move || async move {
            '__zr_blk_115: {
                break '__zr_blk_115 Some(one());
            }
        })
    };
    let (tValue, _tErr) = (match (t).wait().await { ::std::result::Result::Ok(__zr_value_116) => (Some(__zr_value_116), None), ::std::result::Result::Err(__zr_error_117) => (None, Some(__zr_error_117)) });
    println!("{}", (tValue).as_ref().and_then(|v| v.as_ref()).map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (p, pe) = pair();
    if !(pe).is_some() {
        println!("{}", (p).unwrap() + 1);
    }
    let present: Option<String> = Some(String::from("first"));
    let absent: Option<String> = None;
    println!("{}", (match present { Some(__zr_tmp_118) => __zr_tmp_118, None => fallback() }));
    println!("{}", (match (*(&absent)).clone() { Some(__zr_tmp_119) => __zr_tmp_119, None => fallback() }));
    let maybe: Option<String> = None;
    println!("{}", ((match absent { Some(__zr_tmp_120) => Some(__zr_tmp_120), None => maybe })).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    {
        '__zr_blk_121: {
            let mut __zr_pending_126: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
            let __zr_once_130 = crate::zr_rt::Once;
            let mut __zr_result_131 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_130);
                let __zr_defer_origin_122 = __zr_call_origin_24;
                __zr_pending_126 = ::std::option::Option::Some((__zr_defer_origin_122,));
                println!("before");
            }));
            let __zr_failed_132 = __zr_result_131.is_err();
            let mut __zr_cleanup_result_133: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some((mut __zr_deferred_123,)) = __zr_pending_126.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_133, __zr_failed_132, || {
                    let mut __zr_deferred_123 = __zr_deferred_123;
                    let __zr_origin_134 = crate::zr_rt::Origin::enter(__zr_deferred_123);
                    close();
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_135) = __zr_cleanup_result_133 { crate::zr_rt::cleanup_failed(&mut __zr_result_131, __zr_cleanup_failure_135); }
            match __zr_result_131 {
                Ok(__zr_tmp_128) => {
                    __zr_tmp_128
                },
                Err(__zr_tmp_129) => {
                    ::std::panic::resume_unwind(__zr_tmp_129)
                },
            }
        }
    };
    {
        '__zr_blk_136: {
            let mut __zr_live_141: crate::zr_rt::Live<crate::zr_rt::Task<()>> = crate::zr_rt::Live(::std::option::Option::None);
            let mut __zr_pending_144: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
            let mut __zr_pending_145: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
            let mut __zr_result_150 = crate::zr_rt::catch_future(async {
                let __zr_defer_origin_137 = __zr_call_origin_24;
                __zr_pending_144 = ::std::option::Option::Some((__zr_defer_origin_137,));
                __zr_live_141.0 = ::std::option::Option::Some({
                    crate::zr_rt::launch_task!(move || async move {
                        '__zr_blk_147: {
                            close();
                            break '__zr_blk_147;
                        }
                    })
                });
                let __zr_defer_origin_139 = __zr_call_origin_24;
                __zr_pending_145 = ::std::option::Option::Some((__zr_defer_origin_139,));
                println!("before async");
            }).await;
            let __zr_failed_151 = __zr_result_150.is_err();
            let mut __zr_cleanup_result_152: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some((mut __zr_deferred_140,)) = __zr_pending_145.take() {
                crate::zr_rt::cleanup_async(&mut __zr_cleanup_result_152, __zr_failed_151, async {
                    let mut __zr_deferred_140 = __zr_deferred_140;
                    let __zr_origin_153 = crate::zr_rt::Origin::enter(__zr_deferred_140);
                    let _ = (&(*__zr_live_141)).wait_borrowed().await;
                }).await;
            }
            crate::zr_rt::cleanup(&mut __zr_cleanup_result_152, __zr_failed_151, || ::std::mem::drop(__zr_live_141.0.take()));
            if let ::std::option::Option::Some((mut __zr_deferred_138,)) = __zr_pending_144.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_152, __zr_failed_151, || {
                    let mut __zr_deferred_138 = __zr_deferred_138;
                    let __zr_origin_154 = crate::zr_rt::Origin::enter(__zr_deferred_138);
                    {
                        crate::zr_rt::launch_task!(move || async move {
                            '__zr_blk_155: {
                                quietClose();
                                break '__zr_blk_155;
                            }
                        })
                    };
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_156) = __zr_cleanup_result_152 { crate::zr_rt::cleanup_failed(&mut __zr_result_150, __zr_cleanup_failure_156); }
            match __zr_result_150 {
                Ok(__zr_tmp_148) => {
                    __zr_tmp_148
                },
                Err(__zr_tmp_149) => {
                    ::std::panic::resume_unwind(__zr_tmp_149)
                },
            }
        }
    };
    let nested: crate::zr_rt::Task<()> = {
        crate::zr_rt::launch_task!(move || async move {
            '__zr_blk_157: {
                let mut __zr_pending_162: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                let __zr_once_166 = crate::zr_rt::Once;
                let mut __zr_result_167 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    ::std::mem::drop(__zr_once_166);
                    let __zr_defer_origin_158 = None;
                    __zr_pending_162 = ::std::option::Option::Some((__zr_defer_origin_158,));
                }));
                let __zr_failed_168 = __zr_result_167.is_err();
                let mut __zr_cleanup_result_169: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some((mut __zr_deferred_159,)) = __zr_pending_162.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_169, __zr_failed_168, || {
                        let mut __zr_deferred_159 = __zr_deferred_159;
                        let __zr_origin_170 = crate::zr_rt::Origin::enter(__zr_deferred_159);
                        close();
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_171) = __zr_cleanup_result_169 { crate::zr_rt::cleanup_failed(&mut __zr_result_167, __zr_cleanup_failure_171); }
                match __zr_result_167 {
                    Ok(__zr_tmp_164) => {
                        __zr_tmp_164
                    },
                    Err(__zr_tmp_165) => {
                        ::std::panic::resume_unwind(__zr_tmp_165)
                    },
                }
            }
        })
    };
    let _ = (nested).wait().await;
    let a: crate::zr_rt::Task<i32> = {
        crate::zr_rt::launch_task!(move || async move {
            '__zr_blk_172: {
                break '__zr_blk_172 one();
            }
        })
    };
    let (aValue, _aErr) = (match (a).wait_copy().await { ::std::result::Result::Ok(__zr_value_173) => (Some(__zr_value_173), None), ::std::result::Result::Err(__zr_error_174) => (None, Some(__zr_error_174)) });
    println!("{}", (aValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let b: crate::zr_rt::Task<i32> = {
        crate::zr_rt::thread(move || async move {
            '__zr_blk_175: {
                break '__zr_blk_175 one();
            }
        })
    };
    let (bValue, _bErr) = (match (b).wait_copy().await { ::std::result::Result::Ok(__zr_value_176) => (Some(__zr_value_176), None), ::std::result::Result::Err(__zr_error_177) => (None, Some(__zr_error_177)) });
    println!("{}", (bValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let chain: crate::zr_rt::Task<i32> = {
        crate::zr_rt::thread(move || async move {
            '__zr_blk_178: {
                '__zr_blk_179: loop {
                    {
                        '__zr_blk_180: {
                            break '__zr_blk_178 8;
                        }
                    };
                }
            }
        })
    };
    let (chainValue, _chainErr) = (match (chain).wait_copy().await { ::std::result::Result::Ok(__zr_value_181) => (Some(__zr_value_181), None), ::std::result::Result::Err(__zr_error_182) => (None, Some(__zr_error_182)) });
    println!("{}", (chainValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}

impl crate::zr_rt::WorkerPool { const SYNC_CALLBACKS: bool = false; }
