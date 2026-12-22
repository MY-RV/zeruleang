#![forbid(unsafe_code)]
// Generado por zer desde fiber.zr. No editar.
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
    #[repr(packed(8))]
    pub(super) struct Time(i128);
    impl Time {
        pub(super) fn new(ticks: i128) -> Self { Self(ticks) }
        pub(super) fn ticks(&self) -> i128 { self.0 }
    }
    impl Clone for Time {
        fn clone(&self) -> Self { Self::new(self.ticks()) }
    }
    impl PartialEq for Time {
        fn eq(&self, other: &Self) -> bool { self.ticks() == other.ticks() }
    }
    impl Eq for Time {}
    impl PartialOrd for Time {
        fn partial_cmp(&self, other: &Self) -> Option<::std::cmp::Ordering> { Some(self.cmp(other)) }
    }
    impl Ord for Time {
        fn cmp(&self, other: &Self) -> ::std::cmp::Ordering { self.ticks().cmp(&other.ticks()) }
    }
    #[repr(packed(8))]
    pub(super) struct Instant(i128);
    impl Instant {
        pub(super) fn new(ticks: i128) -> Self { Self(ticks) }
        pub(super) fn ticks(&self) -> i128 { self.0 }
    }
    impl Clone for Instant {
        fn clone(&self) -> Self { Self::new(self.ticks()) }
    }
    impl PartialEq for Instant {
        fn eq(&self, other: &Self) -> bool { self.ticks() == other.ticks() }
    }
    impl Eq for Instant {}
    impl PartialOrd for Instant {
        fn partial_cmp(&self, other: &Self) -> Option<::std::cmp::Ordering> { Some(self.cmp(other)) }
    }
    impl Ord for Instant {
        fn cmp(&self, other: &Self) -> ::std::cmp::Ordering { self.ticks().cmp(&other.ticks()) }
    }
    #[repr(packed(8))]
    pub(super) struct DateTime(i128);
    impl DateTime {
        pub(super) fn new(ticks: i128) -> Self { Self(ticks) }
        pub(super) fn ticks(&self) -> i128 { self.0 }
    }
    impl Clone for DateTime {
        fn clone(&self) -> Self { Self::new(self.ticks()) }
    }
    impl PartialEq for DateTime {
        fn eq(&self, other: &Self) -> bool { self.ticks() == other.ticks() }
    }
    impl Eq for DateTime {}
    impl PartialOrd for DateTime {
        fn partial_cmp(&self, other: &Self) -> Option<::std::cmp::Ordering> { Some(self.cmp(other)) }
    }
    impl Ord for DateTime {
        fn cmp(&self, other: &Self) -> ::std::cmp::Ordering { self.ticks().cmp(&other.ticks()) }
    }
    pub(super) fn monotonic_nanos() -> u128 {
        static ORIGIN: ::std::sync::OnceLock<::std::time::Instant> = ::std::sync::OnceLock::new();
        ORIGIN.get_or_init(::std::time::Instant::now).elapsed().as_nanos()
    }
    fn sleep_step(nanos: u128) -> ::std::time::Duration {
        // Bound individual OS waits while preserving the full i128 delay.
        ::std::time::Duration::from_nanos(nanos.min(86_400_000_000_000) as u64)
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
        finished_at: u128,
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
    fn receipt<T>() -> Task<T> { Task { state: Arc::new(Mutex::new(State { value: None, order: 0, finished_at: 0, observed: false, handles: 1, wakers: Vec::new() })) } }
    fn complete<T>(state: Arc<Mutex<State<T>>>, value: Result<T, Box<dyn ::std::any::Any + Send>>) {
        let value = value.map(Some).map_err(caught_error);
        let (orphan, wakers) = {
            let mut s = state.lock().unwrap();
            let orphan = if s.handles == 0 && !s.observed { value.as_ref().err().cloned() } else { None };
            s.order = FINISHED.fetch_add(1, Ordering::SeqCst);
            s.finished_at = monotonic_nanos();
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
    type TimerKey = (u128, u64);
    #[derive(Default)]
    struct TimerQueue {
        entries: ::std::collections::BTreeMap<TimerKey, Waker>,
        next: u64,
    }
    struct Timers {
        pending: Arc<Mutex<TimerQueue>>,
        worker: ::std::thread::Thread,
    }
    fn timers() -> &'static Timers {
        static TIMERS: OnceLock<Timers> = OnceLock::new();
        TIMERS.get_or_init(|| {
            let pending = Arc::new(Mutex::new(TimerQueue::default()));
            let queue = pending.clone();
            let worker = ::std::thread::spawn(move || run_timers(queue));
            Timers { pending, worker: worker.thread().clone() }
        })
    }
    fn run_timers(queue: Arc<Mutex<TimerQueue>>) {
        loop {
            let mut pending = queue.lock().unwrap();
            let Some((&first, _)) = pending.entries.first_key_value() else {
                drop(pending);
                ::std::thread::park();
                continue;
            };
            let remaining = first.0.saturating_sub(monotonic_nanos());
            if remaining != 0 {
                drop(pending);
                ::std::thread::park_timeout(sleep_step(remaining));
                continue;
            }
            let waker = pending.entries.remove(&first).unwrap();
            drop(pending);
            waker.wake();
        }
    }
    struct Timer { at: u128, key: Option<TimerKey> }
    impl Timer {
        fn new(duration: Time) -> Self {
            Self::at(monotonic_nanos() + duration.ticks().max(0) as u128)
        }
        fn at(at: u128) -> Self { Self { at, key: None } }
    }
    impl Future for Timer {
        type Output = ();
        fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
            if monotonic_nanos() >= self.at { return Poll::Ready(()); }
            let service = timers();
            let mut pending = service.pending.lock().unwrap();
            if let Some(key) = self.key {
                let Some(waker) = pending.entries.get_mut(&key) else { return Poll::Ready(()); };
                waker.clone_from(cx.waker());
            } else {
                let key = (self.at, pending.next);
                pending.next = pending.next.wrapping_add(1);
                pending.entries.insert(key, cx.waker().clone());
                self.key = Some(key);
                service.worker.unpark();
            }
            Poll::Pending
        }
    }
    impl Drop for Timer {
        fn drop(&mut self) {
            if let Some(key) = self.key {
                let service = timers();
                let waker = service.pending.lock().unwrap().entries.remove(&key);
                if waker.is_some() { service.worker.unpark(); }
            }
        }
    }
    fn timeout_error() -> super::ZrError { super::ZrError::from("se acabó el tiempo".to_owned()) }
    // Give each timed wait its own registration, so cancellation can remove it
    // without removing another wait that happens to have the same executor waker.
    struct TimedWake(Mutex<Waker>);
    impl ::std::task::Wake for TimedWake {
        fn wake(self: Arc<Self>) { self.wake_by_ref(); }
        fn wake_by_ref(self: &Arc<Self>) {
            let waker = self.0.lock().unwrap().clone();
            waker.wake();
        }
    }
    struct TimedListener<'a, T> {
        task: &'a Task<T>,
        wake: Option<(Arc<TimedWake>, Waker)>,
    }
    impl<T> TimedListener<'_, T> {
        fn listen(&mut self, state: &mut State<T>, cx: &Context<'_>) {
            if let Some((signal, _)) = &self.wake {
                signal.0.lock().unwrap().clone_from(cx.waker());
            } else {
                let signal = Arc::new(TimedWake(Mutex::new(cx.waker().clone())));
                let waker = Waker::from(signal.clone());
                state.wakers.push(waker.clone());
                self.wake = Some((signal, waker));
            }
        }
    }
    impl<T> Drop for TimedListener<'_, T> {
        fn drop(&mut self) {
            if let Some((_, waker)) = &self.wake {
                self.task.state.lock().unwrap().wakers.retain(|entry| !entry.will_wake(waker));
            }
        }
    }
    impl<T> Task<T> {
        pub(crate) async fn wait_timeout(&self, duration: Time, extract: fn(&mut Option<T>) -> Option<T>) -> Result<T, super::ZrError> {
            self.timed_result(duration, |state| match state.value.as_mut()? {
                Ok(value) => Some(extract(value).ok_or_else(|| super::ZrError::from("el resultado de la tarea ya fue retirado".to_owned()))),
                Err(error) => Some(Err(error.clone())),
            }).await
        }
        async fn timed_result<U>(&self, duration: Time, mut deliver: impl FnMut(&mut State<T>) -> Option<Result<U, super::ZrError>>) -> Result<U, super::ZrError> {
            let mut timer = Timer::new(duration);
            let mut listener = TimedListener { task: self, wake: None };
            ::std::future::poll_fn(|cx| {
                let mut state = self.state.lock().unwrap();
                state.observed = true;
                // Waking the caller can lag both events. Check which came first
                // before extracting the value, including an immediate deadline.
                if state.finished_at <= timer.at {
                    if let Some(result) = deliver(&mut state) { return Poll::Ready(result); }
                }
                if Pin::new(&mut timer).poll(cx).is_ready() { return Poll::Ready(Err(timeout_error())); }
                listener.listen(&mut state, cx);
                Poll::Pending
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

fn numero() -> i32 {
    return 10;
}

fn segunda() -> i32 {
    println!("segunda");
    return 20;
}

fn fallar() -> i32 {
    crate::zr_rt::fail(&("falló").to_string());
}

fn cerrar() {
    println!("defer fiber");
}

fn limpiar() {
    println!("fiber defer");
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let a: crate::zr_rt::Task<i32> = {
        crate::zr_rt::fiber(move || async move {
            '__zr_blk_0: {
                println!("primera");
                let hija: crate::zr_rt::Task<i32> = {
                    crate::zr_rt::fiber(move || async move {
                        '__zr_blk_1: {
                            break '__zr_blk_1 numero();
                        }
                    })
                };
                let (n, err) = (match (hija).wait_copy().await { ::std::result::Result::Ok(__zr_value_2) => (Some(__zr_value_2), None), ::std::result::Result::Err(__zr_error_3) => (None, Some(__zr_error_3)) });
                if (err).is_some() {
                    crate::zr_rt::raise((*((err).as_ref().unwrap())).clone());
                }
                println!("primera vuelve");
                break '__zr_blk_0 (n).unwrap();
            }
        })
    };
    let b: crate::zr_rt::Task<i32> = {
        crate::zr_rt::fiber(move || async move {
            '__zr_blk_4: {
                break '__zr_blk_4 segunda();
            }
        })
    };
    println!("main");
    let (valores, err) = (match (crate::zr_rt::all(vec![a, b], |value| *value)).wait().await { ::std::result::Result::Ok(__zr_value_5) => (Some(__zr_value_5), None), ::std::result::Result::Err(__zr_error_6) => (None, Some(__zr_error_6)) });
    if (err).is_some() {
        crate::zr_rt::raise((*((err).as_ref().unwrap())).clone());
    }
    '__zr_blk_7: for n in ((valores).as_ref().unwrap()).iter() {
        println!("{}", (*n));
    }
    let mala: crate::zr_rt::Task<i32> = {
        crate::zr_rt::fiber(move || async move {
            '__zr_blk_8: {
                break '__zr_blk_8 fallar();
            }
        })
    };
    let (_, fallo) = (match (mala).wait_copy().await { ::std::result::Result::Ok(__zr_value_9) => (Some(__zr_value_9), None), ::std::result::Result::Err(__zr_error_10) => (None, Some(__zr_error_10)) });
    println!("{}", (fallo).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let buena: crate::zr_rt::Task<i32> = {
        crate::zr_rt::fiber(move || async move {
            match crate::zr_rt::catch_future(async {
                '__zr_blk_12: {
                    break '__zr_blk_12 fallar();
                }
            }).await {
                Ok(__zr_tmp_13) => {
                    __zr_tmp_13
                },
                Err(__zr_tmp_14) => {
                    let mut e = crate::zr_rt::caught_error(__zr_tmp_14);
                    '__zr_blk_12: {
                        break '__zr_blk_12 30;
                    }
                },
            }
        })
    };
    let (recuperado, errorRescate) = (match (buena).wait_copy().await { ::std::result::Result::Ok(__zr_value_15) => (Some(__zr_value_15), None), ::std::result::Result::Err(__zr_error_16) => (None, Some(__zr_error_16)) });
    if (errorRescate).is_some() {
        crate::zr_rt::raise((*((errorRescate).as_ref().unwrap())).clone());
    }
    println!("{}", (recuperado).unwrap());
    let listo: bool = true;
    let condicion: crate::zr_rt::Task<i32> = {
        let mut __zr_capture_17 = listo;
        crate::zr_rt::fiber(move || async move {
            '__zr_blk_18: {
                if __zr_capture_17 {
                    break '__zr_blk_18 40;
                } else {
                    break '__zr_blk_18 0;
                }
            }
        })
    };
    let (_, plazo) = (match (condicion).wait_timeout(crate::zr_rt::Time::new((0i128)), |value| *value).await { ::std::result::Result::Ok(__zr_value_19) => (Some(__zr_value_19), None), ::std::result::Result::Err(__zr_error_20) => (None, Some(__zr_error_20)) });
    println!("{}", (plazo).is_some());
    let (valor, errorEspera) = (match (condicion).wait_copy().await { ::std::result::Result::Ok(__zr_value_21) => (Some(__zr_value_21), None), ::std::result::Result::Err(__zr_error_22) => (None, Some(__zr_error_22)) });
    if (errorEspera).is_some() {
        crate::zr_rt::raise((*((errorEspera).as_ref().unwrap())).clone());
    }
    println!("{}", (valor).unwrap());
    let opcion: crate::zr_rt::Task<i32> = {
        let mut __zr_capture_23 = listo;
        crate::zr_rt::fiber(move || async move {
            '__zr_blk_24: {
                break '__zr_blk_24 ('__zr_blk_25: {
    match __zr_capture_23 {
        true => {
            break '__zr_blk_25 50;
        },
        _ => {
            break '__zr_blk_25 0;
        },
    }
});
            }
        })
    };
    let (elegido, errorOpcion) = (match (opcion).wait_copy().await { ::std::result::Result::Ok(__zr_value_26) => (Some(__zr_value_26), None), ::std::result::Result::Err(__zr_error_27) => (None, Some(__zr_error_27)) });
    if (errorOpcion).is_some() {
        crate::zr_rt::raise((*((errorOpcion).as_ref().unwrap())).clone());
    }
    println!("{}", (elegido).unwrap());
    let bucle: crate::zr_rt::Task<()> = {
        crate::zr_rt::fiber(move || async move {
            '__zr_blk_28: {
                '__zr_blk_29: for i in 1..3 {
                    println!("{}", i);
                }
            }
        })
    };
    let _ = (bucle).wait().await;
    {
        '__zr_blk_30: {
            let mut __zr_pending_33: ::std::option::Option<()> = ::std::option::Option::None;
            let __zr_once_37 = crate::zr_rt::Once;
            let mut __zr_result_38 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_37);
                __zr_pending_33 = ::std::option::Option::Some(());
                println!("antes de salir");
            }));
            let __zr_failed_39 = __zr_result_38.is_err();
            let mut __zr_cleanup_result_40: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some(()) = __zr_pending_33.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_40, __zr_failed_39, || {
                    {
                        crate::zr_rt::fiber(move || async move {
                            '__zr_blk_41: {
                                cerrar();
                                break '__zr_blk_41;
                            }
                        })
                    };
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_42) = __zr_cleanup_result_40 { crate::zr_rt::cleanup_failed(&mut __zr_result_38, __zr_cleanup_failure_42); }
            match __zr_result_38 {
                Ok(__zr_tmp_35) => {
                    __zr_tmp_35
                },
                Err(__zr_tmp_36) => {
                    ::std::panic::resume_unwind(__zr_tmp_36)
                },
            }
        }
    };
    let fin: crate::zr_rt::Task<()> = {
        crate::zr_rt::fiber(move || async move {
            '__zr_blk_43: {
                let mut __zr_pending_46: ::std::option::Option<()> = ::std::option::Option::None;
                let __zr_once_50 = crate::zr_rt::Once;
                let mut __zr_result_51 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                    ::std::mem::drop(__zr_once_50);
                    __zr_pending_46 = ::std::option::Option::Some(());
                }));
                let __zr_failed_52 = __zr_result_51.is_err();
                let mut __zr_cleanup_result_53: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some(()) = __zr_pending_46.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_53, __zr_failed_52, || {
                        limpiar();
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_54) = __zr_cleanup_result_53 { crate::zr_rt::cleanup_failed(&mut __zr_result_51, __zr_cleanup_failure_54); }
                match __zr_result_51 {
                    Ok(__zr_tmp_48) => {
                        __zr_tmp_48
                    },
                    Err(__zr_tmp_49) => {
                        ::std::panic::resume_unwind(__zr_tmp_49)
                    },
                }
            }
        })
    };
    let _ = (fin).wait().await;
    let primera: crate::zr_rt::Task<i32> = {
        crate::zr_rt::fiber(move || async move {
            '__zr_blk_55: {
                let xs: Vec<i32> = vec![1];
                let ys: Vec<i32> = { let __zr_tmp_58 = &(xs); let mut __zr_tmp_56 = __zr_tmp_58.iter().cloned(); let __zr_tmp_59 = &((::std::boxed::Box::new(|(x,): (i32,)| -> crate::zr_rt::ArrowFuture<'static, i32> { let __zr_arrow_arg_60 = x; ::std::boxed::Box::pin(async move { {
                    let hija: crate::zr_rt::Task<i32> = {
                        crate::zr_rt::fiber(move || async move {
                            '__zr_blk_61: {
                                break '__zr_blk_61 numero();
                            }
                        })
                    };
                    let (n, e) = (match (hija).wait_copy().await { ::std::result::Result::Ok(__zr_value_62) => (Some(__zr_value_62), None), ::std::result::Result::Err(__zr_error_63) => (None, Some(__zr_error_63)) });
                    if (e).is_some() {
                        crate::zr_rt::raise((*((e).as_ref().unwrap())).clone());
                    }
                    return __zr_arrow_arg_60 + (n).unwrap();
                } }) }) as ::std::boxed::Box<dyn crate::zr_rt::Arrow<(i32,), i32> + Send + Sync + '_>)); let mut __zr_tmp_64 = ::std::vec::Vec::new(); while let Some(__zr_tmp_57) = ::std::iter::Iterator::next(&mut __zr_tmp_56) { __zr_tmp_64.push((__zr_tmp_59).call((__zr_tmp_57,)).await); } __zr_tmp_64 };
                break '__zr_blk_55 (ys)[(0) as usize];
            }
        })
    };
    let ultima: crate::zr_rt::Task<i32> = {
        let mut __zr_capture_66 = primera;
        crate::zr_rt::fiber(move || async move {
            '__zr_blk_67: {
                let (n, e) = (match (__zr_capture_66).wait_copy().await { ::std::result::Result::Ok(__zr_value_68) => (Some(__zr_value_68), None), ::std::result::Result::Err(__zr_error_69) => (None, Some(__zr_error_69)) });
                if (e).is_some() {
                    crate::zr_rt::raise((*((e).as_ref().unwrap())).clone());
                }
                break '__zr_blk_67 (n).unwrap();
            }
        })
    };
    let (n, e) = (match (ultima).wait_copy().await { ::std::result::Result::Ok(__zr_value_70) => (Some(__zr_value_70), None), ::std::result::Result::Err(__zr_error_71) => (None, Some(__zr_error_71)) });
    if (e).is_some() {
        crate::zr_rt::raise((*((e).as_ref().unwrap())).clone());
    }
    println!("{}", (n).unwrap());
}

impl crate::zr_rt::WorkerPool { const SYNC_CALLBACKS: bool = false; }
