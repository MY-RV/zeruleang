#![forbid(unsafe_code)]
// Generado por zer desde blocks_reference.zr. No editar.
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

fn dobla(n: i8) -> i8 {
    let __zr_call_origin_2 = crate::zr_rt::arrow_origin();
    let __zr_origin_3 = crate::zr_rt::Origin::enter(__zr_call_origin_2);
    return n * 2i8;
}

fn __zr_checked_0(n: i8, __zr_origin_param_1: u64) -> i8 {
    let __zr_call_origin_4 = Some(__zr_origin_param_1);
    let __zr_origin_5 = crate::zr_rt::Origin::enter(__zr_call_origin_4);
    return i8::checked_mul(n, 2i8).expect("attempt to calculate with overflow");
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
    let mut __zr_pending_43: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
    let mut __zr_scope_44 = crate::zr_rt::Scope::new((__zr_pending_43,), |__zr_state_45, __zr_original_failure_46| {
        let mut __zr_cleanup_result_47: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
        if let ::std::option::Option::Some((mut __zr_deferred_13,)) = __zr_state_45.0.take() {
            crate::zr_rt::cleanup(&mut __zr_cleanup_result_47, __zr_original_failure_46, || {
                let mut __zr_deferred_13 = __zr_deferred_13;
                let __zr_origin_48 = crate::zr_rt::Origin::enter(__zr_deferred_13);
                {
                    crate::zr_rt::launch_task!(move || async move {
                        '__zr_blk_49: {
                            break '__zr_blk_49 answer();
                        }
                    })
                };
            });
        }
        __zr_cleanup_result_47.err()
    });
    let mut __zr_result_135 = crate::zr_rt::catch_future(async {
        __zr_live_14.0 = ::std::option::Option::Some(vec![vec![1, 2], vec![3, 4]]);
        __zr_live_15.0 = ::std::option::Option::Some((match {
            '__zr_blk_52: {
                '__zr_blk_53: for r in (&((*__zr_live_14))).iter() {
                    '__zr_blk_54: for c in (r).iter() {
                        if (*c) == 3 {
                            break '__zr_blk_52 Some(true);
                        }
                    }
                }
                break '__zr_blk_52 None;
            }
        } { Some(__zr_tmp_51) => __zr_tmp_51, None => false }));
        __zr_live_16.0 = ::std::option::Option::Some((match {
            '__zr_blk_56: {
                '__zr_blk_57: for r in (&((*__zr_live_14))).iter() {
                    break '__zr_blk_56 ({
                        '__zr_blk_58: {
                            '__zr_blk_59: for c in (r).iter() {
                                break '__zr_blk_58 ({
                                    '__zr_blk_60: {
                                        if (*c) == 3 {
                                            break '__zr_blk_60 Some(true);
                                        }
                                        break '__zr_blk_60 None;
                                    }
                                });
                            }
                            break '__zr_blk_58 None;
                        }
                    });
                }
                break '__zr_blk_56 None;
            }
        } { Some(__zr_tmp_55) => __zr_tmp_55, None => false }));
        println!("{} {}", (*__zr_live_15), (*__zr_live_16));
        __zr_live_17.0 = ::std::option::Option::Some({
            '__zr_blk_61: {
                '__zr_blk_62: for v in (&(vec![1, 8, 9])).iter() {
                    if (*v) > 5 {
                        break '__zr_blk_61 Some((*v));
                    }
                }
                break '__zr_blk_61 None;
            }
        });
        __zr_live_18.0 = ::std::option::Option::Some({
            '__zr_blk_63: {
                '__zr_blk_64: for v in (&(vec![1, 2])).iter() {
                    if (*v) == 1 {
                        break '__zr_blk_64;
                    }
                    break '__zr_blk_63 Some((*v));
                }
                break '__zr_blk_63 None;
            }
        });
        println!("{} {}", ((*__zr_live_17)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), ((*__zr_live_18)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        __zr_live_19.0 = ::std::option::Option::Some({
            '__zr_blk_65: {
                if true {
                    break '__zr_blk_65 String::from("yes");
                } else {
                    break '__zr_blk_65 String::from("no");
                }
            }
        });
        __zr_live_20.0 = ::std::option::Option::Some({
            '__zr_blk_66: {
                if false {
                    break '__zr_blk_66 Some(String::from("yes"));
                }
                break '__zr_blk_66 None;
            }
        });
        println!("{} {}", (*__zr_live_19), ((*__zr_live_20)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        __zr_live_21.0 = ::std::option::Option::Some({
            '__zr_blk_67: {
                '__zr_blk_68: for n in (&(vec![1])).iter() {
                    if true {
                        break '__zr_blk_67 Some(7i64);
                    } else {
                        break '__zr_blk_67 Some(8i64);
                    }
                }
                break '__zr_blk_67 None;
            }
        });
        println!("{}", ((*__zr_live_21)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        __zr_live_22.0 = ::std::option::Option::Some({
            '__zr_blk_69: {
                '__zr_blk_70: loop {
                    break '__zr_blk_69 6;
                }
            }
        });
        println!("{}", (*__zr_live_22) + 1);
        __zr_live_23.0 = ::std::option::Option::Some({
            '__zr_blk_71: {
                if true {
                    break '__zr_blk_71 Some(answer());
                }
                break '__zr_blk_71 None;
            }
        });
        println!("{}", ((*__zr_live_23)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        __zr_live_24.0 = ::std::option::Option::Some({
            let mut __zr_selected_39 = false;
            match crate::zr_rt::catch_future(async {
                '__zr_blk_73: {
                    if true {
                        __zr_selected_39 = true;
                        break '__zr_blk_73 Some(10 / zero());
                    }
                    break '__zr_blk_73 None;
                }
            }).await {
                Ok(__zr_tmp_74) => {
                    __zr_tmp_74
                },
                Err(__zr_tmp_75) => {
                    if !__zr_selected_39 { ::std::panic::resume_unwind(__zr_tmp_75); }
                    let _ = crate::zr_rt::caught_error(__zr_tmp_75);
                    '__zr_blk_73: {
                        break '__zr_blk_73 Some(9);
                    }
                },
            }
        });
        println!("{}", ((*__zr_live_24)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        let (__zr_tmp_76, __zr_tmp_77) = {
            let mut __zr_selected_44 = false;
            match crate::zr_rt::catch_future(async {
                '__zr_blk_79: {
                    if true {
                        __zr_selected_44 = true;
                        break '__zr_blk_79 (Some(10 / zero()), None);
                    } else {
                        __zr_selected_44 = true;
                        break '__zr_blk_79 (None, Some(ZrError::from(("no match").to_string())));
                    }
                }
            }).await {
                Ok(__zr_tmp_80) => {
                    __zr_tmp_80
                },
                Err(__zr_tmp_81) => {
                    if !__zr_selected_44 { ::std::panic::resume_unwind(__zr_tmp_81); }
                    let _ = crate::zr_rt::caught_error(__zr_tmp_81);
                    '__zr_blk_79: {
                        break '__zr_blk_79 (None, Some(ZrError::from(("division").to_string())));
                    }
                },
            }
        };
        __zr_live_25.0 = ::std::option::Option::Some(__zr_tmp_76);
        __zr_live_26.0 = ::std::option::Option::Some(__zr_tmp_77);
        if ((*__zr_live_26)).is_some() {
            println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(((*__zr_live_26)).as_ref().unwrap())));
        } else {
            println!("{}", ((*__zr_live_25)).unwrap() + 1);
        }
        let (__zr_tmp_82, __zr_tmp_83) = {
            '__zr_blk_84: {
                if false {
                    break '__zr_blk_84 (Some(1), Some(ZrError::from(("x").to_string())));
                } else {
                    break '__zr_blk_84 (None, None);
                }
            }
        };
        __zr_live_27.0 = ::std::option::Option::Some(__zr_tmp_82);
        __zr_live_28.0 = ::std::option::Option::Some(__zr_tmp_83);
        println!("{} {}", ((*__zr_live_27)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), ((*__zr_live_28)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        let (__zr_tmp_85, __zr_tmp_86) = (match {
            let __zr_origin_87 = crate::zr_rt::origin();
            match crate::zr_rt::catch_future(async {
                let __zr_origin_89 = crate::zr_rt::Origin::enter(Some(__zr_origin_87));
                '__zr_blk_90: {
                    break '__zr_blk_90 __zr_checked_0(100i8, __zr_origin_87);
                }
            }).await {
                Ok(__zr_tmp_91) => {
                    ::std::result::Result::Ok(__zr_tmp_91)
                },
                Err(__zr_tmp_92) => {
                    if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_92.as_ref(), __zr_origin_87) { ::std::panic::resume_unwind(__zr_tmp_92); }
                    ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_92))
                },
            }
        } { ::std::result::Result::Ok(__zr_value_93) => (Some(__zr_value_93), None), ::std::result::Result::Err(__zr_error_94) => (None, Some(__zr_error_94)) });
        __zr_live_29.0 = ::std::option::Option::Some(__zr_tmp_85);
        __zr_live_30.0 = ::std::option::Option::Some(__zr_tmp_86);
        println!("{} {}", ((*__zr_live_29)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), ((*__zr_live_30)).is_some());
        let (__zr_tmp_95, __zr_tmp_96) = (match {
            let __zr_origin_97 = crate::zr_rt::origin();
            match crate::zr_rt::catch_future(async {
                let __zr_origin_99 = crate::zr_rt::Origin::enter(Some(__zr_origin_97));
                '__zr_blk_100: {
                    break '__zr_blk_100 4;
                }
            }).await {
                Ok(__zr_tmp_101) => {
                    ::std::result::Result::Ok(__zr_tmp_101)
                },
                Err(__zr_tmp_102) => {
                    if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_102.as_ref(), __zr_origin_97) { ::std::panic::resume_unwind(__zr_tmp_102); }
                    ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_102))
                },
            }
        } { ::std::result::Result::Ok(__zr_value_103) => (Some(__zr_value_103), None), ::std::result::Result::Err(__zr_error_104) => (None, Some(__zr_error_104)) });
        __zr_live_31.0 = ::std::option::Option::Some(__zr_tmp_95);
        __zr_live_32.0 = ::std::option::Option::Some(__zr_tmp_96);
        println!("{} {}", ((*__zr_live_31)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), ((*__zr_live_32)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        __zr_live_33.0 = ::std::option::Option::Some(('__zr_blk_105: {
match 2 {
    1 => {
        break '__zr_blk_105 Some(10);
    },
    _ => {
        break '__zr_blk_105 None;
    },
}
}));
        println!("{}", (match __zr_live_33.0.take().unwrap() { Some(__zr_tmp_106) => __zr_tmp_106, None => 5 }));
        __zr_live_34.0 = ::std::option::Option::Some({
            crate::zr_rt::launch_task!(move || async move {
                '__zr_blk_107: {
                    break '__zr_blk_107 12;
                }
            })
        });
        let (__zr_tmp_108, __zr_tmp_109) = (match ((*__zr_live_34)).wait_copy().await { ::std::result::Result::Ok(__zr_value_110) => (Some(__zr_value_110), None), ::std::result::Result::Err(__zr_error_111) => (None, Some(__zr_error_111)) });
        __zr_live_35.0 = ::std::option::Option::Some(__zr_tmp_108);
        __zr_live_36.0 = ::std::option::Option::Some(__zr_tmp_109);
        println!("{}", ((*__zr_live_35)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        __zr_live_37.0 = ::std::option::Option::Some({
            crate::zr_rt::launch_task!(move || async move {
                '__zr_blk_112: {
                    if false {
                        break '__zr_blk_112 Some(7);
                    }
                    break '__zr_blk_112 None;
                }
            })
        });
        let (__zr_tmp_113, __zr_tmp_114) = (match (__zr_live_37.0.take().unwrap()).wait().await { ::std::result::Result::Ok(__zr_value_115) => (Some(__zr_value_115), None), ::std::result::Result::Err(__zr_error_116) => (None, Some(__zr_error_116)) });
        __zr_live_38.0 = ::std::option::Option::Some(__zr_tmp_113);
        __zr_live_39.0 = ::std::option::Option::Some(__zr_tmp_114);
        println!("{}", ((*__zr_live_38)).as_ref().and_then(|v| v.as_ref()).map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        __zr_live_40.0 = ::std::option::Option::Some(None);
        println!("{}", ((match __zr_live_40.0.take().unwrap() { Some(__zr_tmp_117) => Some(__zr_tmp_117), None => None })).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
        let __zr_defer_origin_12 = __zr_call_origin_10;
        __zr_scope_44.state.0 = ::std::option::Option::Some((__zr_defer_origin_12,));
        let t3: crate::zr_rt::Task<()> = {
            crate::zr_rt::launch_task!(move || async move {
                '__zr_blk_118: {
                    let mut __zr_pending_123: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                    let __zr_once_127 = crate::zr_rt::Once;
                    let mut __zr_result_128 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        ::std::mem::drop(__zr_once_127);
                        let __zr_defer_origin_119 = None;
                        __zr_pending_123 = ::std::option::Option::Some((__zr_defer_origin_119,));
                    }));
                    let __zr_failed_129 = __zr_result_128.is_err();
                    let mut __zr_cleanup_result_130: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                    if let ::std::option::Option::Some((mut __zr_deferred_120,)) = __zr_pending_123.take() {
                        crate::zr_rt::cleanup(&mut __zr_cleanup_result_130, __zr_failed_129, || {
                            let mut __zr_deferred_120 = __zr_deferred_120;
                            let __zr_origin_131 = crate::zr_rt::Origin::enter(__zr_deferred_120);
                            answer();
                        });
                    }
                    if let ::std::result::Result::Err(__zr_cleanup_failure_132) = __zr_cleanup_result_130 { crate::zr_rt::cleanup_failed(&mut __zr_result_128, __zr_cleanup_failure_132); }
                    match __zr_result_128 {
                        Ok(__zr_tmp_125) => {
                            __zr_tmp_125
                        },
                        Err(__zr_tmp_126) => {
                            ::std::panic::resume_unwind(__zr_tmp_126)
                        },
                    }
                }
            })
        };
        let _ = (t3).wait().await;
    }).await;
    let __zr_failed_136 = __zr_result_135.is_err();
    if let ::std::option::Option::Some(__zr_cleanup_failure_137) = __zr_scope_44.finish(__zr_failed_136) { crate::zr_rt::cleanup_failed(&mut __zr_result_135, __zr_cleanup_failure_137); }
    match __zr_result_135 {
        Ok(__zr_tmp_133) => {
            __zr_tmp_133
        },
        Err(__zr_tmp_134) => {
            ::std::panic::resume_unwind(__zr_tmp_134)
        },
    }
}

impl crate::zr_rt::WorkerPool { const SYNC_CALLBACKS: bool = false; }
