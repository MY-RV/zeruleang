#![forbid(unsafe_code)]
// Generado por zer desde lock_cycle_multi.zr. No editar.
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
                if let Some(error) = error { eprintln!("tarea huérfana: {}", error); }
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
}

async fn cruzar(mia: &::zrrt::refs::WriteLock<i32>, otra: &::zrrt::refs::WriteLock<i32>, libre: &::zrrt::refs::WriteLock<i32>, listos: &::zrrt::refs::IRef<::zrrt::atomic::Atomic<i32>>) -> i32 {
    let mut errores: i32 = 0;
    let externo: Option<ZrError> = ('__zr_acquire_0: {
        let __zr_port_2 = &(mia);
        let __zr_permit_3 = match __zr_port_2.__zr_lock_async().await { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_0 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_1 = &mut *__zr_permit_3.__zr_get_mut();
        let __zr_permit_3_body = __zr_permit_3.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_4: {
                ((*(listos).__zr_get())).add(1, ::std::sync::atomic::Ordering::SeqCst);
                while ((*(listos).__zr_get())).get(::std::sync::atomic::Ordering::SeqCst) < 2 {
                }
                let interno: Option<ZrError> = ('__zr_acquire_5: {
                    let __zr_port_7 = &(libre);
                    let __zr_port_9 = &(otra);
                    let __zr_group_10 = ::zrrt::refs::Group::new(::std::vec![__zr_port_7.__zr_target(), __zr_port_9.__zr_target()]);
                    let __zr_permit_11 = match crate::zr_rt::execute(__zr_group_10.__zr_lock_async()) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_5 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                    let __zr_locked_6 = &mut *__zr_port_7.__zr_get_mut(&__zr_permit_11);
                    let __zr_locked_8 = &mut *__zr_port_9.__zr_get_mut(&__zr_permit_11);
                    let __zr_permit_11_body = __zr_permit_11.__zr_body();
                    ::std::result::Result::<_, ZrError>::Ok({
                        '__zr_blk_12: {
                            (*__zr_locked_6) += 1;
                            (*__zr_locked_8) += 1;
                        }
                    })
                }).err();
                if (interno).is_some() {
                    errores += 1;
                }
            }
        })
    }).err();
    if (externo).is_some() {
        crate::zr_rt::raise((*((externo).as_ref().unwrap())).clone());
    }
    return errores;
}

async fn lenta(a: &::zrrt::refs::WriteLock<i32>, marca: &::zrrt::refs::IRef<::zrrt::atomic::Atomic<i32>>) {
    let err: Option<ZrError> = ('__zr_acquire_13: {
        let __zr_port_15 = &(a);
        let __zr_permit_16 = match __zr_port_15.__zr_lock_async().await { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_13 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_14 = &mut *__zr_permit_16.__zr_get_mut();
        let __zr_permit_16_body = __zr_permit_16.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_17: {
                ((*(marca).__zr_get())).add(1, ::std::sync::atomic::Ordering::SeqCst);
                ((*(marca).__zr_get())).wake_all();
                while ((*(marca).__zr_get())).get(::std::sync::atomic::Ordering::SeqCst) < 2 {
                }
                (*__zr_locked_14) += 10;
            }
        })
    }).err();
    if (err).is_some() {
        crate::zr_rt::raise((*((err).as_ref().unwrap())).clone());
    }
}

async fn soltar(marca: &::zrrt::refs::IRef<::zrrt::atomic::Atomic<i32>>) {
    let nunca: ::zrrt::refs::IRef<::zrrt::atomic::Atomic<i32>> = ::zrrt::refs::IRef::__zr_new(::zrrt::atomic::Atomic::<i32>::new(0));
    let sola: ::zrrt::refs::IRef<::zrrt::atomic::Atomic<i32>> = <::zrrt::refs::IRef<::zrrt::atomic::Atomic<i32>> as ::std::clone::Clone>::clone(&(nunca));
    let dormida: crate::zr_rt::Task<()> = {
        let mut __zr_capture_18 = sola;
        crate::zr_rt::launch_task!(move || async move {
            '__zr_blk_19: {
                ((*(__zr_capture_18).__zr_get())).wait_while_eq_async(0, ::std::sync::atomic::Ordering::SeqCst).await;
            }
        })
    };
    let (_, plazo) = (match (dormida).wait_timeout(crate::zr_rt::Time::new((300i128) * 1000000i128), ::std::option::Option::take).await { ::std::result::Result::Ok(__zr_value_20) => ((), None), ::std::result::Result::Err(__zr_error_21) => ((), Some(__zr_error_21)) });
    if !(plazo).is_some() {
        crate::zr_rt::fail(&("debía vencer").to_string());
    }
    ((*(marca).__zr_get())).add(1, ::std::sync::atomic::Ordering::SeqCst);
    ((*(nunca).__zr_get())).set(1, ::std::sync::atomic::Ordering::SeqCst);
    ((*(nunca).__zr_get())).wake_all();
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let a: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(0);
    let b: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(0);
    let c: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(0);
    let listos: ::zrrt::refs::IRef<::zrrt::atomic::Atomic<i32>> = ::zrrt::refs::IRef::__zr_new(::zrrt::atomic::Atomic::<i32>::new(0));
    let a1: ::zrrt::refs::WriteLock<i32> = <::zrrt::refs::WriteLock<i32> as ::std::clone::Clone>::clone(&((*(a).__zr_write())));
    let b1: ::zrrt::refs::WriteLock<i32> = <::zrrt::refs::WriteLock<i32> as ::std::clone::Clone>::clone(&((*(b).__zr_write())));
    let c1: ::zrrt::refs::WriteLock<i32> = <::zrrt::refs::WriteLock<i32> as ::std::clone::Clone>::clone(&((*(c).__zr_write())));
    let l1: ::zrrt::refs::IRef<::zrrt::atomic::Atomic<i32>> = <::zrrt::refs::IRef<::zrrt::atomic::Atomic<i32>> as ::std::clone::Clone>::clone(&(listos));
    let uno: crate::zr_rt::Task<i32> = {
        let mut __zr_capture_22 = a1;
        let mut __zr_capture_23 = b1;
        let mut __zr_capture_24 = c1;
        let mut __zr_capture_25 = l1;
        crate::zr_rt::thread(move || async move {
            '__zr_blk_26: {
                break '__zr_blk_26 ::std::boxed::Box::pin(cruzar(&__zr_capture_22, &__zr_capture_23, &__zr_capture_24, &__zr_capture_25)).await;
            }
        })
    };
    let a2: ::zrrt::refs::WriteLock<i32> = <::zrrt::refs::WriteLock<i32> as ::std::clone::Clone>::clone(&((*(a).__zr_write())));
    let b2: ::zrrt::refs::WriteLock<i32> = <::zrrt::refs::WriteLock<i32> as ::std::clone::Clone>::clone(&((*(b).__zr_write())));
    let c2: ::zrrt::refs::WriteLock<i32> = <::zrrt::refs::WriteLock<i32> as ::std::clone::Clone>::clone(&((*(c).__zr_write())));
    let dos: crate::zr_rt::Task<i32> = {
        let mut __zr_capture_27 = b2;
        let mut __zr_capture_28 = a2;
        let mut __zr_capture_29 = c2;
        let mut __zr_capture_30 = listos;
        crate::zr_rt::launch_task!(move || async move {
            '__zr_blk_31: {
                break '__zr_blk_31 ::std::boxed::Box::pin(cruzar(&__zr_capture_27, &__zr_capture_28, &__zr_capture_29, &__zr_capture_30)).await;
            }
        })
    };
    let (n, e1) = (match (uno).wait_copy().await { ::std::result::Result::Ok(__zr_value_32) => (Some(__zr_value_32), None), ::std::result::Result::Err(__zr_error_33) => (None, Some(__zr_error_33)) });
    if (e1).is_some() {
        crate::zr_rt::raise((*((e1).as_ref().unwrap())).clone());
    }
    let (m, e2) = (match (dos).wait_copy().await { ::std::result::Result::Ok(__zr_value_34) => (Some(__zr_value_34), None), ::std::result::Result::Err(__zr_error_35) => (None, Some(__zr_error_35)) });
    if (e2).is_some() {
        crate::zr_rt::raise((*((e2).as_ref().unwrap())).clone());
    }
    println!("{}", (n).unwrap() + (m).unwrap());
    '__zr_acquire_36: {
        let __zr_port_39 = &(a);
        let __zr_port_39 = __zr_port_39.__zr_read();
        let __zr_port_42 = &(b);
        let __zr_port_42 = __zr_port_42.__zr_read();
        let __zr_port_44 = &(c);
        let __zr_port_44 = __zr_port_44.__zr_read();
        let __zr_group_45 = ::zrrt::refs::Group::new(::std::vec![__zr_port_39.__zr_target(), __zr_port_42.__zr_target(), __zr_port_44.__zr_target()]);
        let __zr_permit_46 = match __zr_group_45.__zr_lock_async().await { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_36 };
        let __zr_locked_38 = &*__zr_port_39.__zr_get(&__zr_permit_46);
        let __zr_locked_41 = &*__zr_port_42.__zr_get(&__zr_permit_46);
        let __zr_locked_43 = &*__zr_port_44.__zr_get(&__zr_permit_46);
        {
            println!("{} {}", (*__zr_locked_38) + (*__zr_locked_41), (*__zr_locked_43));
        }
    };
    let d: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(0);
    let e: ::zrrt::refs::Ref<i32> = ::zrrt::refs::Ref::__zr_new(0);
    let marca: ::zrrt::refs::IRef<::zrrt::atomic::Atomic<i32>> = ::zrrt::refs::IRef::__zr_new(::zrrt::atomic::Atomic::<i32>::new(0));
    let d1: ::zrrt::refs::WriteLock<i32> = <::zrrt::refs::WriteLock<i32> as ::std::clone::Clone>::clone(&((*(d).__zr_write())));
    let avisa: ::zrrt::refs::IRef<::zrrt::atomic::Atomic<i32>> = <::zrrt::refs::IRef<::zrrt::atomic::Atomic<i32>> as ::std::clone::Clone>::clone(&(marca));
    let luego: ::zrrt::refs::IRef<::zrrt::atomic::Atomic<i32>> = <::zrrt::refs::IRef<::zrrt::atomic::Atomic<i32>> as ::std::clone::Clone>::clone(&(marca));
    let t: crate::zr_rt::Task<()> = {
        let mut __zr_capture_47 = d1;
        let mut __zr_capture_48 = avisa;
        crate::zr_rt::thread(move || async move {
            '__zr_blk_49: {
                ::std::boxed::Box::pin(lenta(&__zr_capture_47, &__zr_capture_48)).await;
                break '__zr_blk_49;
            }
        })
    };
    ((*(marca).__zr_get())).wait_while_eq(0, ::std::sync::atomic::Ordering::SeqCst);
    let s: crate::zr_rt::Task<()> = {
        let mut __zr_capture_50 = luego;
        crate::zr_rt::thread(move || async move {
            '__zr_blk_51: {
                ::std::boxed::Box::pin(soltar(&__zr_capture_50)).await;
                break '__zr_blk_51;
            }
        })
    };
    let externo: Option<ZrError> = ('__zr_acquire_52: {
        let __zr_port_54 = &(e);
        let __zr_port_54 = __zr_port_54.__zr_write();
        let __zr_permit_55 = match __zr_port_54.__zr_lock_async().await { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_52 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
        let __zr_locked_53 = &mut *__zr_permit_55.__zr_get_mut();
        let __zr_permit_55_body = __zr_permit_55.__zr_body();
        ::std::result::Result::<_, ZrError>::Ok({
            '__zr_blk_56: {
                let err: Option<ZrError> = ('__zr_acquire_57: {
                    let __zr_port_59 = &(d);
                    let __zr_port_59 = __zr_port_59.__zr_write();
                    let __zr_address_60 = ::zrrt::refs::Target::address((::zrrt::pointer::Ptr::__zr_addr((&raw const *((n).as_ref().unwrap())).cast_mut())).addr());
                    let __zr_group_61 = ::zrrt::refs::Group::new(::std::vec![__zr_port_59.__zr_target(), __zr_address_60]);
                    let __zr_permit_62 = match crate::zr_rt::execute(__zr_group_61.__zr_lock_async()) { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_57 ::std::result::Result::Err(ZrError::from(String::from(msg))) };
                    let __zr_locked_58 = &mut *__zr_port_59.__zr_get_mut(&__zr_permit_62);
                    let __zr_permit_62_body = __zr_permit_62.__zr_body();
                    ::std::result::Result::<_, ZrError>::Ok({
                        '__zr_blk_63: {
                            (*__zr_locked_58) += 1;
                        }
                    })
                }).err();
                if (err).is_some() {
                    crate::zr_rt::raise((*((err).as_ref().unwrap())).clone());
                }
            }
        })
    }).err();
    if (externo).is_some() {
        crate::zr_rt::raise((*((externo).as_ref().unwrap())).clone());
    }
    let (_, e3) = (match (t).wait().await { ::std::result::Result::Ok(__zr_value_64) => ((), None), ::std::result::Result::Err(__zr_error_65) => ((), Some(__zr_error_65)) });
    if (e3).is_some() {
        crate::zr_rt::raise((*((e3).as_ref().unwrap())).clone());
    }
    let (_, e4) = (match (s).wait().await { ::std::result::Result::Ok(__zr_value_66) => ((), None), ::std::result::Result::Err(__zr_error_67) => ((), Some(__zr_error_67)) });
    if (e4).is_some() {
        crate::zr_rt::raise((*((e4).as_ref().unwrap())).clone());
    }
    '__zr_acquire_68: {
        let __zr_port_70 = &(d);
        let __zr_port_70 = __zr_port_70.__zr_read();
        let __zr_permit_71 = match __zr_port_70.__zr_lock_async().await { ::std::result::Result::Ok(p) => p, ::std::result::Result::Err(msg) => break '__zr_acquire_68 };
        let __zr_locked_69 = &*__zr_permit_71.__zr_get();
        {
            println!("{}", (*__zr_locked_69));
        }
    };
}

impl crate::zr_rt::WorkerPool { const SYNC_CALLBACKS: bool = true; }
