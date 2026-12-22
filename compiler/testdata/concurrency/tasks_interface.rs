#![forbid(unsafe_code)]
// Generado por zer desde tasks_interface.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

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
    pub(super) fn raise(error: super::ZrError) -> ! { ::std::panic::panic_any(error) }
    pub(super) fn caught_error(payload: ::std::boxed::Box<dyn ::std::any::Any + Send>) -> super::ZrError {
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
        ::std::thread::spawn(move || { complete(state, execute(catch_future(body()))); drain_local(); });
        task
    }
    pub(super) fn run_tasks<F: Future<Output = ()>>(main: F) {
        run(|| {});
        let result = execute(catch_future(main));
        LOCAL.with(|slot| ::std::mem::forget(slot.take()));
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
            if STOP_WORKERS.load(Ordering::Acquire) || replacement && work.replacements > work.blocked && !has_local() {
                if replacement { work.replacements -= 1; }
                if !work.jobs.is_empty() {
                    if let Some(thread) = work.idle.pop() { thread.unpark(); }
                }
                LOCAL.with(|slot| ::std::mem::forget(slot.take()));
                return;
            }
            if let Some((future, signal)) = take_local() {
                // Don't reserve a pool job across a reentrant wait for that job.
                // Its notification may have chosen this thread, so pass it on.
                if !work.jobs.is_empty() {
                    if let Some(thread) = work.idle.pop() { thread.unpark(); }
                }
                drop(work);
                poll_local(future, signal);
                work = WORK.lock().unwrap();
                if work.jobs.is_empty() { continue; }
            }
            if let Some(job) = work.jobs.pop_front() {
                drop(work);
                job();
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
    type LocalJob = (LocalFuture, Arc<LocalWake>);
    #[derive(Default)]
    struct LocalJobs {
        next_id: u64,
        ready: Arc<Mutex<VecDeque<u64>>>,
        // None means the future is already on this thread's poll stack.
        jobs: ::std::collections::HashMap<u64, Option<LocalJob>>,
    }
    ::std::thread_local! { static LOCAL: ::std::cell::RefCell<LocalJobs> = Default::default(); }
    pub(super) fn fiber<T: 'static, Fut: Future<Output = T> + 'static>(body: impl FnOnce() -> Fut + 'static) -> Task<T> {
        let task = receipt();
        let state = task.state.clone();
        start_local(Box::pin(async move { complete(state, catch_future(body()).await); }));
        task
    }
    fn start_local(future: LocalFuture) {
        LOCAL.with(|slot| {
            let mut local = slot.borrow_mut();
            let id = local.next_id;
            local.next_id += 1;
            let signal = Arc::new(LocalWake { id, thread: ::std::thread::current(), ready: local.ready.clone(), queued: AtomicBool::new(true) });
            local.jobs.insert(id, Some((future, signal)));
            local.ready.lock().unwrap().push_back(id);
        });
    }
    fn take_local() -> Option<LocalJob> {
        LOCAL.with(|slot| {
            let mut local = slot.borrow_mut();
            let LocalJobs { jobs, ready, .. } = &mut *local;
            let mut ready = ready.lock().unwrap();
            for _ in 0..ready.len() {
                let id = ready.pop_front().unwrap();
                if let Some(job) = jobs.get_mut(&id) {
                    if job.is_some() { return job.take(); }
                    // A nested execute must leave this wake for the outer poll.
                    ready.push_back(id);
                }
            }
            None
        })
    }
    fn poll_local(mut future: LocalFuture, signal: Arc<LocalWake>) {
        signal.queued.store(false, Ordering::Release);
        let waker = Waker::from(signal.clone());
        let pending = future.as_mut().poll(&mut Context::from_waker(&waker)).is_pending();
        LOCAL.with(|slot| {
            let mut local = slot.borrow_mut();
            let id = signal.id;
            if pending {
                local.jobs.insert(id, Some((future, signal)));
            } else {
                local.jobs.remove(&id);
            }
        });
    }
    fn has_local() -> bool { LOCAL.with(|slot| !slot.borrow().jobs.is_empty()) }
    fn drive_local() {
        if let Some((future, signal)) = take_local() { poll_local(future, signal); }
        else { ::std::thread::park(); }
    }
    fn drain_local() {
        while has_local() { drive_local(); }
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
            while !signal.ready.swap(false, Ordering::AcqRel) { drive_local(); }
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
    pub(super) fn current_origin() -> Option<u64> { CURRENT_ORIGIN.with(|c| c.get()) }
    pub(super) async fn arrow_future<F: Future>(mut origin: Option<u64>, future: F) -> F::Output {
        let mut future = Box::pin(future);
        ::std::future::poll_fn(move |cx| {
            let _restore = Origin::enter(origin);
            let poll = future.as_mut().poll(cx);
            origin = current_origin();
            poll
        }).await
    }
}

pub(crate) trait Fuente<T: ::std::clone::Clone + 'static + Send + Sync>: 'static + Send + Sync {
    fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn Fuente<T>>;
    fn __zr_tmp_5(&self) -> &dyn Fuente<T>;
    fn __zr_tmp_6(&mut self) -> &mut dyn Fuente<T>;
    fn leer<'fut, 'zr: 'fut>(&'zr self) -> ::std::pin::Pin<::std::boxed::Box<dyn ::std::future::Future<Output = ::std::result::Result<&'zr T, T>> + Send + 'fut>>;
    fn avanzar<'fut>(&'fut mut self, n: i32) -> ::std::pin::Pin<::std::boxed::Box<dyn ::std::future::Future<Output = ()> + 'fut>>;
    fn terminar<'fut>(self: ::std::boxed::Box<Self>) -> ::std::pin::Pin<::std::boxed::Box<dyn ::std::future::Future<Output = T> + 'fut>>;
    fn nombre<'fut, 'zr: 'fut>(&'zr self, otro: &'fut str) -> ::std::pin::Pin<::std::boxed::Box<dyn ::std::future::Future<Output = ::std::result::Result<&'zr str, String>> + 'fut>>;
    fn fijo(&self) -> i32;
}
impl<T: ::std::clone::Clone + 'static + Send + Sync> ::std::clone::Clone for ::std::boxed::Box<dyn Fuente<T>> {
    fn clone(&self) -> Self { self.__zr_tmp_4() }
}
impl<T: ::std::clone::Clone + 'static + Send + Sync> Fuente<T> for ::std::boxed::Box<dyn Fuente<T>> {
    fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn Fuente<T>> { Fuente::<T>::__zr_tmp_4(&**self) }
    fn __zr_tmp_5(&self) -> &dyn Fuente<T> { &**self }
    fn __zr_tmp_6(&mut self) -> &mut dyn Fuente<T> { &mut **self }
    fn leer<'fut, 'zr: 'fut>(&'zr self) -> ::std::pin::Pin<::std::boxed::Box<dyn ::std::future::Future<Output = ::std::result::Result<&'zr T, T>> + Send + 'fut>> { Fuente::<T>::leer(&**self) }
    fn avanzar<'fut>(&'fut mut self, n: i32) -> ::std::pin::Pin<::std::boxed::Box<dyn ::std::future::Future<Output = ()> + 'fut>> { Fuente::<T>::avanzar(&mut **self, n) }
    fn terminar<'fut>(self: ::std::boxed::Box<Self>) -> ::std::pin::Pin<::std::boxed::Box<dyn ::std::future::Future<Output = T> + 'fut>> { Fuente::<T>::terminar(*self) }
    fn nombre<'fut, 'zr: 'fut>(&'zr self, otro: &'fut str) -> ::std::pin::Pin<::std::boxed::Box<dyn ::std::future::Future<Output = ::std::result::Result<&'zr str, String>> + 'fut>> { Fuente::<T>::nombre(&**self, otro) }
    fn fijo(&self) -> i32 { Fuente::<T>::fijo(&**self) }
}

#[derive(Clone)]
struct Lenta {
    n: i32,
    titulo: String,
}

#[derive(Clone)]
struct Rapida {
    n: i32,
    titulo: String,
}

#[derive(Clone)]
struct Grupo {
    fuente: ::std::boxed::Box<dyn Fuente<i32>>,
}

#[derive(Clone, Copy)]
struct Local {
    n: i32,
}

#[derive(Clone)]
struct Cierre {
    fuente: ::std::boxed::Box<dyn Fuente<i32>>,
}

impl Lenta {
    async fn leer(&self) -> i32 {
        let __zr_call_origin_7 = crate::zr_rt::arrow_origin();
        let __zr_origin_8 = crate::zr_rt::Origin::enter(__zr_call_origin_7);
        ::std::boxed::Box::pin(pausa()).await;
        return self.n * 2;
    }

    async fn __zr_checked_0(&self, __zr_origin_param_1: u64) -> i32 {
        let __zr_call_origin_9 = Some(__zr_origin_param_1);
        let __zr_origin_10 = crate::zr_rt::Origin::enter(__zr_call_origin_9);
        ::std::boxed::Box::pin(pausa()).await;
        return i32::checked_mul(self.n, 2).expect("attempt to calculate with overflow");
    }

    async fn avanzar(&mut self, n: i32) {
        let __zr_call_origin_11 = crate::zr_rt::arrow_origin();
        let __zr_origin_12 = crate::zr_rt::Origin::enter(__zr_call_origin_11);
        ::std::boxed::Box::pin(pausa()).await;
        self.n += n;
    }

    async fn terminar(self) -> i32 {
        let __zr_call_origin_13 = crate::zr_rt::arrow_origin();
        let __zr_origin_14 = crate::zr_rt::Origin::enter(__zr_call_origin_13);
        ::std::boxed::Box::pin(pausa()).await;
        return self.n;
    }

    async fn nombre<'zr>(&'zr self, otro: &str) -> &'zr str {
        let __zr_call_origin_15 = crate::zr_rt::arrow_origin();
        let __zr_origin_16 = crate::zr_rt::Origin::enter(__zr_call_origin_15);
        ::std::boxed::Box::pin(pausa()).await;
        return &self.titulo;
    }

    fn fijo(&self) -> i32 {
        let __zr_call_origin_17 = crate::zr_rt::arrow_origin();
        let __zr_origin_18 = crate::zr_rt::Origin::enter(__zr_call_origin_17);
        return 5;
    }
}

impl Rapida {
    fn leer(&self) -> i32 {
        let __zr_call_origin_19 = crate::zr_rt::arrow_origin();
        let __zr_origin_20 = crate::zr_rt::Origin::enter(__zr_call_origin_19);
        return self.n;
    }

    fn __zr_checked_2(&self, __zr_origin_param_3: u64) -> i32 {
        let __zr_call_origin_21 = Some(__zr_origin_param_3);
        let __zr_origin_22 = crate::zr_rt::Origin::enter(__zr_call_origin_21);
        return self.n;
    }

    fn avanzar(&mut self, n: i32) {
        let __zr_call_origin_23 = crate::zr_rt::arrow_origin();
        let __zr_origin_24 = crate::zr_rt::Origin::enter(__zr_call_origin_23);
        self.n += n;
    }

    fn terminar(self) -> i32 {
        let __zr_call_origin_25 = crate::zr_rt::arrow_origin();
        let __zr_origin_26 = crate::zr_rt::Origin::enter(__zr_call_origin_25);
        return self.n;
    }

    fn nombre<'zr>(&'zr self, otro: &str) -> &'zr str {
        let __zr_call_origin_27 = crate::zr_rt::arrow_origin();
        let __zr_origin_28 = crate::zr_rt::Origin::enter(__zr_call_origin_27);
        return &self.titulo;
    }

    fn fijo(&self) -> i32 {
        let __zr_call_origin_29 = crate::zr_rt::arrow_origin();
        let __zr_origin_30 = crate::zr_rt::Origin::enter(__zr_call_origin_29);
        return 9;
    }
}

impl Cierre {
    async fn __zr_dispose(&self) {
        let __zr_call_origin_31 = crate::zr_rt::arrow_origin();
        let __zr_origin_32 = crate::zr_rt::Origin::enter(__zr_call_origin_31);
        println!("{}", (match Fuente::<i32>::leer(::std::convert::AsRef::<dyn Fuente<i32>>::as_ref(&(self.fuente))).await { Ok(__zr_view_33) => (__zr_view_33).to_owned(), Err(__zr_owned_34) => __zr_owned_34 }));
    }
}

impl Fuente<i32> for Lenta {
    fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn Fuente<i32>> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_5(&self) -> &dyn Fuente<i32> { self }
    fn __zr_tmp_6(&mut self) -> &mut dyn Fuente<i32> { self }
    fn leer<'fut, 'zr: 'fut>(&'zr self) -> ::std::pin::Pin<::std::boxed::Box<dyn ::std::future::Future<Output = ::std::result::Result<&'zr i32, i32>> + Send + 'fut>> { let __zr_dispatch_origin_35 = crate::zr_rt::arrow_origin(); ::std::boxed::Box::pin(async move { ::std::result::Result::Err(match __zr_dispatch_origin_35 { ::std::option::Option::Some(__zr_origin_36) => Lenta::__zr_checked_0(self, __zr_origin_36).await, _ => Lenta::leer(self).await }) }) }
    fn avanzar<'fut>(&'fut mut self, n: i32) -> ::std::pin::Pin<::std::boxed::Box<dyn ::std::future::Future<Output = ()> + 'fut>> { ::std::boxed::Box::pin(async move { Lenta::avanzar(self, n).await }) }
    fn terminar<'fut>(self: ::std::boxed::Box<Self>) -> ::std::pin::Pin<::std::boxed::Box<dyn ::std::future::Future<Output = i32> + 'fut>> { ::std::boxed::Box::pin(async move { Lenta::terminar(*self).await }) }
    fn nombre<'fut, 'zr: 'fut>(&'zr self, otro: &'fut str) -> ::std::pin::Pin<::std::boxed::Box<dyn ::std::future::Future<Output = ::std::result::Result<&'zr str, String>> + 'fut>> { ::std::boxed::Box::pin(async move { ::std::result::Result::Ok(Lenta::nombre(self, otro).await) }) }
    fn fijo(&self) -> i32 { Lenta::fijo(self) }
}

impl Fuente<i32> for Rapida {
    fn __zr_tmp_4(&self) -> ::std::boxed::Box<dyn Fuente<i32>> { ::std::boxed::Box::new(::std::clone::Clone::clone(self)) }
    fn __zr_tmp_5(&self) -> &dyn Fuente<i32> { self }
    fn __zr_tmp_6(&mut self) -> &mut dyn Fuente<i32> { self }
    fn leer<'fut, 'zr: 'fut>(&'zr self) -> ::std::pin::Pin<::std::boxed::Box<dyn ::std::future::Future<Output = ::std::result::Result<&'zr i32, i32>> + Send + 'fut>> { let __zr_dispatch_origin_37 = crate::zr_rt::arrow_origin(); ::std::boxed::Box::pin(async move { ::std::result::Result::Err(match __zr_dispatch_origin_37 { ::std::option::Option::Some(__zr_origin_38) => Rapida::__zr_checked_2(self, __zr_origin_38), _ => Rapida::leer(self) }) }) }
    fn avanzar<'fut>(&'fut mut self, n: i32) -> ::std::pin::Pin<::std::boxed::Box<dyn ::std::future::Future<Output = ()> + 'fut>> { ::std::boxed::Box::pin(async move { Rapida::avanzar(self, n) }) }
    fn terminar<'fut>(self: ::std::boxed::Box<Self>) -> ::std::pin::Pin<::std::boxed::Box<dyn ::std::future::Future<Output = i32> + 'fut>> { ::std::boxed::Box::pin(async move { Rapida::terminar(*self) }) }
    fn nombre<'fut, 'zr: 'fut>(&'zr self, otro: &'fut str) -> ::std::pin::Pin<::std::boxed::Box<dyn ::std::future::Future<Output = ::std::result::Result<&'zr str, String>> + 'fut>> { ::std::boxed::Box::pin(async move { ::std::result::Result::Ok(Rapida::nombre(self, otro)) }) }
    fn fijo(&self) -> i32 { Rapida::fijo(self) }
}

async fn pausa() {
    let __zr_call_origin_39 = crate::zr_rt::arrow_origin();
    let __zr_origin_40 = crate::zr_rt::Origin::enter(__zr_call_origin_39);
    let t: crate::zr_rt::Task<i32> = {
        crate::zr_rt::launch_task!(move || async move {
            '__zr_blk_41: {
                break '__zr_blk_41 1;
            }
        })
    };
    let (_, err) = (match (t).wait_copy().await { ::std::result::Result::Ok(__zr_value_42) => (Some(__zr_value_42), None), ::std::result::Result::Err(__zr_error_43) => (None, Some(__zr_error_43)) });
    if (err).is_some() {
        crate::zr_rt::raise((*((err).as_ref().unwrap())).clone());
    }
}

async fn leer<'zr, T: ::std::clone::Clone + 'static + Send + Sync, __zr_tmp_44: Fuente<T> + ?Sized>(x: &'zr __zr_tmp_44) -> ::std::result::Result<&'zr T, T> {
    let __zr_call_origin_45 = crate::zr_rt::arrow_origin();
    let __zr_origin_46 = crate::zr_rt::Origin::enter(__zr_call_origin_45);
    return Fuente::<T>::leer(x).await;
}

async fn subir<__zr_tmp_47: Fuente<i32> + ?Sized>(x: &mut __zr_tmp_47) {
    let __zr_call_origin_48 = crate::zr_rt::arrow_origin();
    let __zr_origin_49 = crate::zr_rt::Origin::enter(__zr_call_origin_48);
    Fuente::<i32>::avanzar(&mut *x, 2).await;
}

async fn terminar<T: ::std::clone::Clone + 'static + Send + Sync + Fuente<i32>>(x: T) -> i32 {
    let __zr_call_origin_50 = crate::zr_rt::arrow_origin();
    let __zr_origin_51 = crate::zr_rt::Origin::enter(__zr_call_origin_50);
    return Fuente::<i32>::terminar(::std::boxed::Box::new(x)).await;
}

async fn doble<__zr_tmp_52: Fuente<i32> + ?Sized>(x: &__zr_tmp_52) -> ::std::result::Result<i32, ZrError> {
    let __zr_call_origin_53 = crate::zr_rt::arrow_origin();
    let __zr_origin_54 = crate::zr_rt::Origin::enter(__zr_call_origin_53);
    return {
        let __zr_origin_55 = crate::zr_rt::origin();
        match crate::zr_rt::catch_future(async {
            let __zr_origin_57 = crate::zr_rt::Origin::enter(Some(__zr_origin_55));
            '__zr_blk_58: {
                break '__zr_blk_58 ({ let __zr_receiver_59 = x; (match crate::zr_rt::checked_arrow(__zr_origin_55, || Fuente::<i32>::leer(__zr_receiver_59)).await { Ok(__zr_view_60) => (__zr_view_60).to_owned(), Err(__zr_owned_61) => __zr_owned_61 }) });
            }
        }).await {
            Ok(__zr_tmp_62) => {
                ::std::result::Result::Ok(__zr_tmp_62)
            },
            Err(__zr_tmp_63) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_63.as_ref(), __zr_origin_55) { ::std::panic::resume_unwind(__zr_tmp_63); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_63))
            },
        }
    };
}

async fn mostrar<__zr_tmp_64: Fuente<i32> + ?Sized>(x: &__zr_tmp_64) {
    let __zr_call_origin_65 = crate::zr_rt::arrow_origin();
    let __zr_origin_66 = crate::zr_rt::Origin::enter(__zr_call_origin_65);
    let n = Fuente::<i32>::nombre(x, "otro").await;
    println!("{}", (match &(n) { Ok(__zr_view_67) => *__zr_view_67, Err(__zr_owned_68) => &**__zr_owned_68 }));
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let __zr_call_origin_69 = crate::zr_rt::arrow_origin();
    let __zr_origin_70 = crate::zr_rt::Origin::enter(__zr_call_origin_69);
    let mut lenta: Lenta = Lenta { n: 2, titulo: String::from("lenta") };
    ::std::boxed::Box::pin(subir(&mut lenta)).await;
    println!("{}", (match ::std::boxed::Box::pin(leer::<i32, _>(&lenta)).await { Ok(__zr_view_71) => (__zr_view_71).to_owned(), Err(__zr_owned_72) => __zr_owned_72 }));
    ::std::boxed::Box::pin(mostrar(&lenta)).await;
    let g: Grupo = Grupo { fuente: ::std::boxed::Box::new(Lenta { n: 3, titulo: String::from("grupo") }) };
    println!("{}", (match Fuente::<i32>::leer(::std::convert::AsRef::<dyn Fuente<i32>>::as_ref(&(g.fuente))).await { Ok(__zr_view_73) => (__zr_view_73).to_owned(), Err(__zr_owned_74) => __zr_owned_74 }));
    let fs: Vec<::std::boxed::Box<dyn Fuente<i32>>> = vec![::std::boxed::Box::new(Lenta { n: 4, titulo: String::from("a") }), ::std::boxed::Box::new(Rapida { n: 9, titulo: String::from("b") })];
    '__zr_blk_75: for x in (&(fs)).iter() {
        println!("{}", (match Fuente::<i32>::leer(::std::convert::AsRef::<dyn Fuente<i32>>::as_ref(x)).await { Ok(__zr_view_76) => (__zr_view_76).to_owned(), Err(__zr_owned_77) => __zr_owned_77 }));
        ::std::boxed::Box::pin(mostrar(::std::convert::AsRef::<dyn Fuente<i32>>::as_ref(x))).await;
    }
    let mut guardada: ::std::boxed::Box<dyn Fuente<i32>> = ::std::boxed::Box::new(Lenta { n: 7, titulo: String::from("guardada") });
    Fuente::<i32>::avanzar(::std::convert::AsMut::<dyn Fuente<i32>>::as_mut(&mut (guardada)), 1).await;
    println!("{}", Fuente::<i32>::fijo(::std::convert::AsRef::<dyn Fuente<i32>>::as_ref(&guardada)));
    println!("{}", Fuente::<i32>::terminar(guardada).await);
    println!("{}", ::std::boxed::Box::pin(terminar::<Lenta>(lenta)).await);
    let (_, err) = (match ::std::boxed::Box::pin(doble(&(Lenta { n: 2000000000, titulo: String::from("checked") }))).await { ::std::result::Result::Ok(__zr_value_78) => (Some(__zr_value_78), None), ::std::result::Result::Err(__zr_error_79) => (None, Some(__zr_error_79)) });
    println!("{}", (err).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let t: crate::zr_rt::Task<i32> = {
        crate::zr_rt::fiber(move || async move {
            '__zr_blk_80: {
                break '__zr_blk_80 ::std::boxed::Box::pin(local()).await;
            }
        })
    };
    let (v, e) = (match (t).wait_copy().await { ::std::result::Result::Ok(__zr_value_81) => (Some(__zr_value_81), None), ::std::result::Result::Err(__zr_error_82) => (None, Some(__zr_error_82)) });
    if (e).is_some() {
        crate::zr_rt::raise((*((e).as_ref().unwrap())).clone());
    }
    println!("{}", (v).unwrap());
    let r#fn: ::std::boxed::Box<dyn crate::zr_rt::Arrow<(), i32> + Send + Sync + '_> = (::std::boxed::Box::new(move |(): ()| -> crate::zr_rt::ArrowFuture<'static, i32> { ::std::boxed::Box::pin(async move { (enviar)().await }) }) as ::std::boxed::Box<dyn crate::zr_rt::Arrow<(), i32> + Send + Sync + '_>);
    println!("{}", crate::zr_rt::arrow_future(None, (r#fn).call(())).await);
    let cierre: Cierre = Cierre { fuente: ::std::boxed::Box::new(Lenta { n: 11, titulo: String::from("cierre") }) };
    { let __zr_disposing_83 = cierre; ::std::boxed::Box::pin(__zr_disposing_83.__zr_dispose()).await };
}

async fn local() -> i32 {
    let __zr_call_origin_84 = crate::zr_rt::arrow_origin();
    let __zr_origin_85 = crate::zr_rt::Origin::enter(__zr_call_origin_84);
    let item: Local = Local { n: 1 };
    let f: ::std::boxed::Box<dyn Fuente<i32>> = ::std::boxed::Box::new(Lenta { n: 6, titulo: String::from("local") });
    return (match Fuente::<i32>::leer(::std::convert::AsRef::<dyn Fuente<i32>>::as_ref(&f)).await { Ok(__zr_view_86) => (__zr_view_86).to_owned(), Err(__zr_owned_87) => __zr_owned_87 }) + item.n;
}

async fn enviar() -> i32 {
    let __zr_call_origin_88 = crate::zr_rt::arrow_origin();
    let __zr_origin_89 = crate::zr_rt::Origin::enter(__zr_call_origin_88);
    let f: ::std::boxed::Box<dyn Fuente<i32>> = ::std::boxed::Box::new(Lenta { n: 5, titulo: String::from("callback") });
    return (match Fuente::<i32>::leer(::std::convert::AsRef::<dyn Fuente<i32>>::as_ref(&f)).await { Ok(__zr_view_90) => (__zr_view_90).to_owned(), Err(__zr_owned_91) => __zr_owned_91 });
}

impl crate::zr_rt::WorkerPool { const SYNC_CALLBACKS: bool = false; }
