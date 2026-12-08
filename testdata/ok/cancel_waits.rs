// Generado por zer desde cancel_waits.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

#[derive(Clone, Debug)]
struct ZrError { msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

mod zr_rt {
    pub(super) struct Failure { pub message: ::std::string::String, pub origin: Option<u64> }
    pub(super) fn fail(message: &str, origin: Option<u64>) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string(), origin })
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
        let message = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap_or("fallo de la máquina");
        if message.contains("overflow") { "overflow entero".to_string() }
        else if message.contains("divide by zero") || message.contains("divisor of zero") { "división entera por cero".to_string() }
        else if message.contains("index out of bounds") { "índice fuera de rango".to_string() }
        else if message.contains("Option::unwrap()") { "valor vacío: revisa si es nil".to_string() }
        else { message.to_string() }
    }
    // Shared storage is reachable only through generated projections. Each leaf field
    // has its own mutex; aggregate projections lock every descendant in field order.
    // Arrays, optional payloads and nested keys are indivisible leaves. A projection
    // uses addr_of_mut!, never a temporary reference to an unlocked aggregate.
    pub(crate) struct Shared<T> { inner: ::std::sync::Arc<SharedInner<T>> }
    struct SharedInner<T> {
        value: ::std::cell::UnsafeCell<T>,
        locks: Vec<PieceLock>,
    }
    struct PieceLock { path: &'static str, mutex: ::std::sync::Mutex<()>, #[cfg(debug_assertions)] id: usize }
    // All reads and writes hold exclusive piece mutexes. No access to T is exposed
    // without these guards, so T needs Send, not Sync, to move between execution lanes.
    unsafe impl<T: Send> Send for SharedInner<T> {}
    unsafe impl<T: Send> Sync for SharedInner<T> {}
    impl<T> Clone for Shared<T> { fn clone(&self) -> Self { Self { inner: self.inner.clone() } } }
    impl<T> Shared<T> {
        pub(crate) fn new(value: T, pieces: &[&'static str]) -> Self {
            let locks = pieces.iter().map(|&path| PieceLock {
                path,
                mutex: ::std::sync::Mutex::new(()),
                #[cfg(debug_assertions)] id: NEXT_PIECE.fetch_add(1, ::std::sync::atomic::Ordering::Relaxed),
            }).collect();
            Self { inner: ::std::sync::Arc::new(SharedInner { value: ::std::cell::UnsafeCell::new(value), locks }) }
        }
        // SAFETY: compiler supplies the field route matching the projection. Routes
        // are matched against the concrete allocation, including generic payloads.
        // It never projects outside the allocation, retains the guard across await,
        // or returns a reference after the guard drops. The Arc borrow keeps storage
        // alive; MutexGuard makes this guard non-Send. Nested projections reuse an
        // existing guard only when the checker proves that its route contains them.
        pub(crate) unsafe fn project<U>(&self, path: &str, project: impl FnOnce(*mut T) -> *mut U, name: &'static str) -> SharedGuard<'_, U> {
            let mut held = Vec::new();
            for piece in &self.inner.locks {
                if path.is_empty() || piece.path == path || piece.path.strip_prefix(path).is_some_and(|rest| rest.starts_with('.')) {
                    held.push(piece.acquire(name));
                }
            }
            assert!(!held.is_empty(), "proyección compartida sin candado");
            SharedGuard { pointer: project(self.inner.value.get()), _held: held, _life: ::std::marker::PhantomData }
        }
    }
    pub(crate) struct SharedGuard<'a, T> {
        pointer: *mut T,
        _held: Vec<PieceGuard<'a>>,
        _life: ::std::marker::PhantomData<&'a mut T>,
    }
    impl<T> ::std::ops::Deref for SharedGuard<'_, T> {
        type Target = T;
        fn deref(&self) -> &T { unsafe { &*self.pointer } }
    }
    impl<T> ::std::ops::DerefMut for SharedGuard<'_, T> {
        fn deref_mut(&mut self) -> &mut T { unsafe { &mut *self.pointer } }
    }
    struct PieceGuard<'a> { _held: ::std::sync::MutexGuard<'a, ()>, #[cfg(debug_assertions)] id: usize }
    impl PieceLock {
        fn acquire(&self, name: &'static str) -> PieceGuard<'_> {
            #[cfg(debug_assertions)] before_piece(self.id, name);
            let held = self.mutex.lock().unwrap_or_else(|e| e.into_inner());
            #[cfg(debug_assertions)] acquired_piece(self.id, name);
            PieceGuard { _held: held, #[cfg(debug_assertions)] id: self.id }
        }
    }
    #[cfg(debug_assertions)]
    impl Drop for PieceGuard<'_> {
        fn drop(&mut self) { graph().lock().unwrap_or_else(|e| e.into_inner()).owners.remove(&self.id); }
    }
    #[cfg(debug_assertions)]
    static NEXT_PIECE: ::std::sync::atomic::AtomicUsize = ::std::sync::atomic::AtomicUsize::new(1);
    #[cfg(debug_assertions)]
    static NEXT_SHARED_TASK: ::std::sync::atomic::AtomicUsize = ::std::sync::atomic::AtomicUsize::new(1);
    #[cfg(debug_assertions)]
    ::std::thread_local! { static SHARED_TASK: ::std::cell::Cell<usize> = const { ::std::cell::Cell::new(0) }; }
    #[cfg(debug_assertions)]
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    struct SharedTaskId { task: usize, thread: ::std::thread::ThreadId }
    #[cfg(debug_assertions)]
    impl ::std::fmt::Display for SharedTaskId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { write!(f, "{} (hilo {:?})", self.task, self.thread) }
    }
    #[cfg(debug_assertions)]
    fn shared_task_id() -> SharedTaskId { SharedTaskId { task: SHARED_TASK.with(|id| id.get()), thread: ::std::thread::current().id() } }
    #[cfg(debug_assertions)]
    pub(super) struct SharedTask<F> { future: ::std::pin::Pin<Box<F>>, id: usize }
    #[cfg(debug_assertions)]
    pub(super) fn shared_task<F>(future: F) -> SharedTask<F> {
        SharedTask { future: Box::pin(future), id: NEXT_SHARED_TASK.fetch_add(1, ::std::sync::atomic::Ordering::Relaxed) }
    }
    #[cfg(not(debug_assertions))]
    pub(super) fn shared_task<F>(future: F) -> F { future }
    #[cfg(debug_assertions)]
    impl<F: ::std::future::Future> ::std::future::Future for SharedTask<F> {
        type Output = F::Output;
        fn poll(self: ::std::pin::Pin<&mut Self>, cx: &mut ::std::task::Context<'_>) -> ::std::task::Poll<Self::Output> {
            struct Restore(usize);
            impl Drop for Restore { fn drop(&mut self) { SHARED_TASK.with(|id| id.set(self.0)); } }
            let this = self.get_mut();
            let _restore = Restore(SHARED_TASK.with(|id| id.replace(this.id)));
            this.future.as_mut().poll(cx)
        }
    }
    #[cfg(debug_assertions)]
    #[derive(Default)]
    struct LockGraph {
        owners: ::std::collections::HashMap<usize, (SharedTaskId, &'static str)>,
        waits: ::std::collections::HashMap<SharedTaskId, (usize, &'static str)>,
    }
    #[cfg(debug_assertions)]
    fn graph() -> &'static ::std::sync::Mutex<LockGraph> {
        static GRAPH: ::std::sync::OnceLock<::std::sync::Mutex<LockGraph>> = ::std::sync::OnceLock::new();
        GRAPH.get_or_init(Default::default)
    }
    #[cfg(debug_assertions)]
    fn before_piece(id: usize, name: &'static str) {
        let me = shared_task_id();
        let mut g = graph().lock().unwrap_or_else(|e| e.into_inner());
        g.waits.insert(me, (id, name));
        let mut next = id;
        let mut chain = format!("deadlock: tarea {} espera candado {} ({})", me, id, name);
        while let Some(&(owner, held_name)) = g.owners.get(&next) {
            chain.push_str(&format!("; candado {} ({}) pertenece a tarea {}", next, held_name, owner));
            if owner == me { g.waits.remove(&me); drop(g); panic!("{}", chain); }
            match g.waits.get(&owner) { Some(&(lock, waiting_name)) => { next = lock; chain.push_str(&format!(" que espera candado {} ({})", lock, waiting_name)); }, None => break }
        }
    }
    #[cfg(debug_assertions)]
    fn acquired_piece(id: usize, name: &'static str) {
        let me = shared_task_id();
        let mut g = graph().lock().unwrap_or_else(|e| e.into_inner());
        g.waits.remove(&me);
        g.owners.insert(id, (me, name));
    }
    use ::std::future::Future;
    use ::std::pin::Pin;
    use ::std::task::{Context, Poll, Waker};
    use ::std::sync::{Arc, Mutex};
    use ::std::sync::atomic::{AtomicUsize, AtomicU64, Ordering};
    static ACTIVE: AtomicUsize = AtomicUsize::new(0);
    static FINISHED: AtomicU64 = AtomicU64::new(1);
    struct State<T> {
        value: Option<Result<Option<T>, ::std::string::String>>,
        order: u64,
        observed: bool,
        handles: usize,
        wakers: Vec<Waker>,
    }
    pub(crate) struct Task<T> { state: Arc<Mutex<State<T>>>, cancel: Arc<CancelState> }
    impl<T> Clone for Task<T> {
        fn clone(&self) -> Self {
            self.state.lock().unwrap().handles += 1;
            Self { state: self.state.clone(), cancel: self.cancel.clone() }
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
        Task { cancel: task_cancel(), state: Arc::new(Mutex::new(State { value: None, order: 0, observed: false, handles: 1, wakers: Vec::new() })) }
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
        ACTIVE.fetch_sub(1, Ordering::SeqCst);
        for waker in wakers { waker.wake(); }
    }
    fn listen<T>(s: &mut State<T>, cx: &Context<'_>) {
        if !s.wakers.iter().any(|w| w.will_wake(cx.waker())) { s.wakers.push(cx.waker().clone()); }
    }
    impl<T> Task<T> {
        pub(crate) async fn wait(&self) -> Option<super::ZrError> {
            wait_point(::std::future::poll_fn(|cx| {
                let mut s = self.state.lock().unwrap();
                s.observed = true;
                match &s.value {
                    Some(Ok(_)) => Poll::Ready(None),
                    Some(Err(error)) => Poll::Ready(Some(super::ZrError { msg: error.clone() })),
                    None => { listen(&mut s, cx); Poll::Pending }
                }
            })).await
        }
        pub(crate) async fn result(self) -> T {
            if let Some(error) = self.wait().await { fail(&error.msg, None); }
            let value = {
                let mut s = self.state.lock().unwrap();
                match s.value.as_mut().unwrap() { Ok(value) => value.take(), Err(_) => unreachable!() }
            };
            value.unwrap_or_else(|| fail("el resultado de la tarea ya fue retirado", None))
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
    pub(super) fn all<T: 'static>(tasks: Vec<Task<T>>) -> Task<Vec<T>> {
        for t in &tasks { t.state.lock().unwrap().observed = true; }
        spawn(move || async move {
            let failure = wait_point(::std::future::poll_fn(|cx| {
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
                if failure.is_some() || !pending { Poll::Ready(failure) } else { Poll::Pending }
            })).await;
            if let Some((_, error)) = failure { fail(&error, None); }
            let mut values = Vec::with_capacity(tasks.len());
            for task in tasks { values.push(task.result().await); }
            values
        })
    }
    pub(super) fn race<T: 'static>(tasks: Vec<Task<T>>) -> Task<T> {
        for t in &tasks { t.state.lock().unwrap().observed = true; }
        spawn(move || async move {
            let winner = wait_point(::std::future::poll_fn(|cx| {
                let mut winner = None;
                for (index, task) in tasks.iter().enumerate() {
                    let mut s = task.state.lock().unwrap();
                    if s.value.is_some() {
                        if winner.map_or(true, |(_, order)| s.order < order) { winner = Some((index, s.order)); }
                    } else { listen(&mut s, cx); }
                }
                match winner { Some((index, _)) => Poll::Ready(index), None => Poll::Pending }
            })).await;
            tasks.into_iter().nth(winner).unwrap().result().await
        })
    }
    pub(super) fn spawn_future<T: 'static, F: Future<Output = T> + 'static>(future: F) -> Task<T> {
        spawn(move || future)
    }
    pub(super) fn spawn_fn<T: 'static, F: FnOnce() -> T + 'static>(body: F) -> Task<T> {
        spawn(move || async move { body() })
    }
    pub(super) fn thread_fn<T: Send + 'static, F: FnOnce() -> T + Send + 'static>(body: F) -> Task<T> {
        thread(move || async move { body() })
    }
    pub(super) fn thread<T, F, Fut>(body: F) -> Task<T>
    where T: Send + 'static, F: FnOnce() -> Fut + Send + 'static, Fut: Future<Output = T> {
        let task = receipt();
        let state = task.state.clone();
        let cancel = task.cancel.clone();
        ::std::thread::spawn(move || { complete(state, execute(catch_future(shared_task(cancel_context(body(), cancel))))); });
        task
    }
    pub(super) fn run_tasks<F: Future<Output = ()>>(main: F) {
        run(|| {});
        let result = execute(catch_future(shared_task(main)));
        while ACTIVE.load(Ordering::SeqCst) != 0 { ::std::thread::sleep(::std::time::Duration::from_millis(1)); }
        if let Err(error) = result {
            eprintln!("limitación: {}", message(error.as_ref()));
            ::std::process::exit(1);
        }
    }
    struct CancelData {
        reason: Option<&'static str>,
        children: Vec<::std::sync::Weak<CancelState>>,
        wakers: Vec<Waker>,
    }
    pub(crate) struct CancelState { data: Mutex<CancelData> }
    impl CancelState {
        fn new() -> Arc<Self> { Arc::new(Self { data: Mutex::new(CancelData { reason: None, children: Vec::new(), wakers: Vec::new() }) }) }
        fn link(&self, child: &Arc<Self>) {
            let reason = {
                let mut data = self.data.lock().unwrap();
                data.children.retain(|child| child.strong_count() != 0);
                data.children.push(Arc::downgrade(child));
                data.reason
            };
            if let Some(reason) = reason { child.cancel(reason); }
        }
        fn cancel(&self, reason: &'static str) {
            let (children, wakers) = {
                let mut data = self.data.lock().unwrap();
                if data.reason.is_some() { return; }
                data.reason = Some(reason);
                (::std::mem::take(&mut data.children), ::std::mem::take(&mut data.wakers))
            };
            for child in children { if let Some(child) = child.upgrade() { child.cancel(reason); } }
            for waker in wakers { waker.wake(); }
        }
        fn check(&self, cx: &Context<'_>) {
            let reason = {
                let mut data = self.data.lock().unwrap();
                if data.reason.is_none() && !data.wakers.iter().any(|w| w.will_wake(cx.waker())) { data.wakers.push(cx.waker().clone()); }
                data.reason
            };
            if let Some(reason) = reason { fail(reason, None); }
        }
    }
    struct TokenOwner(Arc<CancelState>);
    impl Drop for TokenOwner { fn drop(&mut self) { self.0.cancel("tarea cancelada"); } }
    #[derive(Clone)]
    pub(crate) struct CancelToken { signal: Arc<CancelState>, owner: Option<Arc<TokenOwner>> }
    impl CancelToken {
        pub(crate) fn new(parent: Option<&Self>) -> Self {
            let signal = CancelState::new();
            if let Some(parent) = parent { parent.signal.link(&signal); }
            Self { owner: Some(Arc::new(TokenOwner(signal.clone()))), signal }
        }
        pub(crate) fn signal(&self) -> Arc<CancelState> { self.signal.clone() }
        pub(crate) fn task_key(&self) -> Self { Self { signal: self.signal.clone(), owner: None } }
        pub(crate) fn cancel(&self) { self.signal.cancel("tarea cancelada"); }
        pub(crate) fn cancelled(&self) -> bool { self.signal.data.lock().unwrap().reason.is_some() }
    }
    ::std::thread_local! {
        static CURRENT_CANCEL: ::std::cell::RefCell<Option<Arc<CancelState>>> = const { ::std::cell::RefCell::new(None) };
        static LAUNCH_TOKEN: ::std::cell::RefCell<Option<Arc<CancelState>>> = const { ::std::cell::RefCell::new(None) };
    }
    fn task_cancel() -> Arc<CancelState> {
        let cancel = CancelState::new();
        LAUNCH_TOKEN.with(|parent| { if let Some(parent) = &*parent.borrow() { parent.link(&cancel); } });
        cancel
    }
    struct CancelContext<F> { future: Pin<Box<F>>, cancel: Arc<CancelState> }
    fn cancel_context<F: Future>(future: F, cancel: Arc<CancelState>) -> CancelContext<F> { CancelContext { future: Box::pin(future), cancel } }
    struct RestoreCancel(Option<Arc<CancelState>>);
    impl Drop for RestoreCancel { fn drop(&mut self) { CURRENT_CANCEL.with(|c| { c.replace(self.0.take()); }); } }
    impl<F: Future> Future for CancelContext<F> {
        type Output = F::Output;
        fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
            let this = self.get_mut();
            let _restore = RestoreCancel(CURRENT_CANCEL.with(|c| c.replace(Some(this.cancel.clone()))));
            this.future.as_mut().poll(cx)
        }
    }
    pub(crate) async fn wait_point<F: Future>(future: F) -> F::Output {
        let cancel = CURRENT_CANCEL.with(|c| c.borrow().clone());
        let mut future = Box::pin(future);
        ::std::future::poll_fn(|cx| {
            if let Some(cancel) = &cancel { cancel.check(cx); }
            future.as_mut().poll(cx)
        }).await
    }
    struct RestoreLaunch(Option<Arc<CancelState>>);
    impl Drop for RestoreLaunch { fn drop(&mut self) { LAUNCH_TOKEN.with(|c| { c.replace(self.0.take()); }); } }
    pub(super) fn spawn_with_token<T: 'static, F, Fut>(token: Arc<CancelState>, body: F) -> Task<T>
    where F: FnOnce() -> Fut + 'static, Fut: Future<Output = T> + 'static {
        let _restore = RestoreLaunch(LAUNCH_TOKEN.with(|c| c.replace(Some(token))));
        spawn(body)
    }
    pub(super) fn thread_with_token<T, F, Fut>(token: Arc<CancelState>, body: F) -> Task<T>
    where T: Send + 'static, F: FnOnce() -> Fut + Send + 'static, Fut: Future<Output = T> {
        let _restore = RestoreLaunch(LAUNCH_TOKEN.with(|c| c.replace(Some(token))));
        thread(body)
    }
    struct Deadline {
        shared: Arc<(Mutex<(bool, bool, Option<Waker>)>, ::std::sync::Condvar)>,
    }
    impl Deadline {
        fn new(duration: ::std::time::Duration, waker: Waker) -> Self {
            let shared = Arc::new((Mutex::new((false, false, Some(waker))), ::std::sync::Condvar::new()));
            let timer = shared.clone();
            ::std::thread::spawn(move || {
                let (lock, wake) = &*timer;
                let (mut state, expired) = wake.wait_timeout_while(lock.lock().unwrap(), duration, |s| !s.0).unwrap();
                if expired.timed_out() && !state.0 {
                    state.1 = true;
                    let waker = state.2.take();
                    drop(state);
                    if let Some(waker) = waker { waker.wake(); }
                }
            });
            Self { shared }
        }
        fn expired(&self, cx: &Context<'_>) -> bool {
            let mut state = self.shared.0.lock().unwrap();
            state.2 = Some(cx.waker().clone());
            state.1
        }
    }
    impl Drop for Deadline {
        fn drop(&mut self) { self.shared.0.lock().unwrap().0 = true; self.shared.1.notify_one(); }
    }
    impl<T> Task<T> {
        pub(crate) async fn wait_timeout(&self, duration: ::std::time::Duration) -> Option<super::ZrError> {
            let mut deadline = None;
            let mut timed_out = false;
            ::std::future::poll_fn(|cx| {
                {
                    let mut state = self.state.lock().unwrap();
                    state.observed = true;
                    if let Some(value) = &state.value {
                        return Poll::Ready(match value { Ok(_) => None, Err(error) => Some(super::ZrError { msg: error.clone() }) });
                    }
                    listen(&mut state, cx);
                }
                if !timed_out && (duration.is_zero() || deadline.get_or_insert_with(|| Deadline::new(duration, cx.waker().clone())).expired(cx)) {
                    timed_out = true;
                    self.cancel.cancel("tiempo agotado");
                }
                Poll::Pending
            }).await
        }
    }
    pub(super) fn any<T: 'static>(tasks: Vec<Task<T>>) -> Task<T> {
        for task in &tasks { task.state.lock().unwrap().observed = true; }
        spawn(move || async move {
            let winner = wait_point(::std::future::poll_fn(|cx| {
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
                if let Some((index, _)) = winner { Poll::Ready(Ok(index)) }
                else if pending { Poll::Pending }
                else { Poll::Ready(Err(last_error.map_or_else(|| "Async:any necesita al menos una tarea".to_owned(), |(_, error)| error))) }
            })).await;
            match winner {
                Ok(index) => {
                    for (i, task) in tasks.iter().enumerate() { if i != index { task.cancel.cancel("tarea cancelada"); } }
                    tasks.into_iter().nth(index).unwrap().result().await
                }
                Err(error) => fail(&error, None),
            }
        })
    }
    pub(super) fn spawn<T: 'static, F, Fut>(body: F) -> Task<T>
    where F: FnOnce() -> Fut + 'static, Fut: Future<Output = T> + 'static {
        let task = receipt();
        let state = task.state.clone();
        let cancel = task.cancel.clone();
        ::tokio::task::spawn_local(async move { complete(state, catch_future(shared_task(cancel_context(body(), cancel))).await); });
        task
    }
    fn execute<F: Future>(future: F) -> F::Output {
        let runtime = ::tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let local = ::tokio::task::LocalSet::new();
        let value = local.block_on(&runtime, future);
        runtime.block_on(local);
        value
    }
    // Futures share one channel state across the local executor and OS threads.
    struct Envelope<T> { value: T, taken: Option<Arc<::std::sync::atomic::AtomicBool>> }
    struct QueueState<T> {
        values: ::std::collections::VecDeque<Envelope<T>>,
        closed: bool,
    }
    #[derive(Clone, Copy)]
    pub(crate) struct SyncOptions { size: Option<usize>, preserve: u8, last: bool }
    impl SyncOptions {
        pub(crate) fn new(size: Option<u32>, preserve: u8, last: bool) -> Self {
            if size == Some(0) && preserve != 0 { fail("preserve necesita size positivo; size: 0 es mano a mano", None); }
            Self { size: size.map(|n| n as usize), preserve, last }
        }
    }
    struct QueueInner<T> { state: Mutex<QueueState<T>>, options: SyncOptions, changed: SyncSignal }
    pub(crate) struct Queue<T> { inner: Arc<QueueInner<T>> }
    impl<T> Clone for Queue<T> { fn clone(&self) -> Self { Self { inner: self.inner.clone() } } }
    fn sync_listen(wakers: &mut Vec<Waker>, cx: &Context<'_>) {
        if !wakers.iter().any(|w| w.will_wake(cx.waker())) { wakers.push(cx.waker().clone()); }
    }
    fn sync_wake(wakers: &mut Vec<Waker>) { for waker in ::std::mem::take(wakers) { waker.wake(); } }
    struct Offer<T> { queue: Queue<T>, taken: Arc<::std::sync::atomic::AtomicBool> }
    impl<T> Drop for Offer<T> {
        fn drop(&mut self) {
            if self.taken.load(Ordering::SeqCst) { return; }
            let mut state = self.queue.inner.state.lock().unwrap();
            let index = state.values.iter().position(|v| v.taken.as_ref().is_some_and(|taken| Arc::ptr_eq(taken, &self.taken)));
            let removed = index.and_then(|index| state.values.remove(index));
            drop(state);
            self.queue.inner.changed.notify();
            drop(removed);
        }
    }
    impl<T> Queue<T> {
        pub(crate) fn new(options: SyncOptions) -> Self {
            Self { inner: Arc::new(QueueInner { options, changed: SyncSignal::new(), state: Mutex::new(QueueState {
                values: ::std::collections::VecDeque::new(), closed: false,
            }) }) }
        }
        async fn send(&self, value: T) -> bool {
            let mut value = Some(value);
            let mut offer: Option<Offer<T>> = None;
            let mut changed = Box::pin(self.inner.changed.wait());
            ::std::future::poll_fn(|cx| {
                while changed.as_mut().poll(cx).is_ready() {
                    changed = Box::pin(self.inner.changed.wait());
                }
                let mut state = self.inner.state.lock().unwrap();
                if offer.as_ref().is_some_and(|o| o.taken.load(Ordering::SeqCst)) { return Poll::Ready(true); }
                if state.closed { return Poll::Ready(false); }
                if offer.is_some() {
                    return Poll::Pending;
                }
                let options = self.inner.options;
                if options.size == Some(0) {
                    if state.values.is_empty() {
                        let taken = Arc::new(::std::sync::atomic::AtomicBool::new(false));
                        state.values.push_back(Envelope { value: value.take().unwrap(), taken: Some(taken.clone()) });
                        offer = Some(Offer { queue: self.clone(), taken });
                        self.inner.changed.notify();
                    }
                    return Poll::Pending;
                }
                let mut evicted = None;
                if options.size.is_some_and(|size| state.values.len() >= size) {
                    match options.preserve {
                        1 => return Poll::Ready(true),
                        2 => { evicted = state.values.pop_front(); },
                        _ => return Poll::Pending,
                    }
                }
                state.values.push_back(Envelope { value: value.take().unwrap(), taken: None });
                self.inner.changed.notify();
                drop(state);
                drop(evicted);
                Poll::Ready(true)
            }).await
        }
        pub(crate) async fn post(&self, value: T) {
            if !self.send(value).await { fail("no se puede publicar en una Queue cerrada", None); }
        }
        pub(crate) async fn next(&self) -> Option<T> {
            let mut changed = Box::pin(self.inner.changed.wait());
            ::std::future::poll_fn(|cx| {
                while changed.as_mut().poll(cx).is_ready() {
                    changed = Box::pin(self.inner.changed.wait());
                }
                let mut state = self.inner.state.lock().unwrap();
                let value = if self.inner.options.last { state.values.pop_back() } else { state.values.pop_front() };
                if let Some(value) = value {
                    if let Some(taken) = value.taken { taken.store(true, Ordering::SeqCst); }
                    self.inner.changed.notify();
                    Poll::Ready(Some(value.value))
                } else if state.closed { Poll::Ready(None) }
                else { Poll::Pending }
            }).await
        }
        pub(crate) fn close(&self) {
            self.close_inner(true);
        }
        fn shutdown(&self) { self.close_inner(false); }
        fn close_inner(&self, strict: bool) {
            let mut state = self.inner.state.lock().unwrap();
            if state.closed {
                drop(state);
                if strict { fail("la Queue ya está cerrada", None); }
                return;
            }
            state.closed = true;
            let removed = if self.inner.options.size == Some(0) { ::std::mem::take(&mut state.values) }
                else { ::std::collections::VecDeque::new() };
            drop(state);
            self.inner.changed.notify();
            drop(removed);
        }
    }
    struct TopicState<T> {
        queues: Vec<::std::sync::Weak<QueueInner<T>>>,
        closed: bool,
        posting: bool,
        writers: Vec<Waker>,
    }
    struct TopicInner<T> { state: Mutex<TopicState<T>>, options: SyncOptions }
    pub(crate) struct Topic<T> { inner: Arc<TopicInner<T>> }
    impl<T> Clone for Topic<T> { fn clone(&self) -> Self { Self { inner: self.inner.clone() } } }
    impl<T> Drop for TopicInner<T> {
        fn drop(&mut self) {
            let state = self.state.get_mut().unwrap_or_else(|error| error.into_inner());
            for queue in &state.queues { if let Some(inner) = queue.upgrade() { Queue { inner }.shutdown(); } }
        }
    }
    struct TopicPost<T> { inner: Arc<TopicInner<T>> }
    impl<T> Drop for TopicPost<T> {
        fn drop(&mut self) {
            let mut state = self.inner.state.lock().unwrap();
            state.posting = false;
            sync_wake(&mut state.writers);
        }
    }
    pub(crate) struct View<T> { queue: Queue<T>, readers: Arc<AtomicUsize> }
    impl<T> Clone for View<T> {
        fn clone(&self) -> Self {
            self.readers.fetch_add(1, Ordering::SeqCst);
            Self { queue: self.queue.clone(), readers: self.readers.clone() }
        }
    }
    impl<T> Drop for View<T> {
        fn drop(&mut self) { if self.readers.fetch_sub(1, Ordering::SeqCst) == 1 { self.queue.shutdown(); } }
    }
    impl<T> View<T> {
        pub(crate) async fn next(&self) -> Option<T> { self.queue.next().await }
        pub(crate) fn close(&self) { self.queue.shutdown(); }
    }
    impl<T> Topic<T> {
        pub(crate) fn new(options: SyncOptions) -> Self {
            Self { inner: Arc::new(TopicInner { options, state: Mutex::new(TopicState {
                queues: Vec::new(), closed: false, posting: false, writers: Vec::new(),
            }) }) }
        }
        pub(crate) fn view(&self) -> View<T> {
            let queue = Queue::new(self.inner.options);
            let mut state = self.inner.state.lock().unwrap();
            if state.closed { queue.shutdown(); }
            else { state.queues.push(Arc::downgrade(&queue.inner)); }
            View { queue, readers: Arc::new(AtomicUsize::new(1)) }
        }
        pub(crate) fn close(&self) {
            let mut state = self.inner.state.lock().unwrap();
            if state.closed { drop(state); fail("el Topic ya está cerrado", None); }
            state.closed = true;
            let queues: Vec<_> = state.queues.iter().filter_map(|queue| queue.upgrade()).collect();
            sync_wake(&mut state.writers);
            drop(state);
            for inner in queues { Queue { inner }.shutdown(); }
        }
        pub(crate) async fn post(&self, value: T) where T: Clone {
            let guard = ::std::future::poll_fn(|cx| {
                let mut state = self.inner.state.lock().unwrap();
                if state.closed { drop(state); fail("no se puede publicar en un Topic cerrado", None); }
                if state.posting { sync_listen(&mut state.writers, cx); Poll::Pending }
                else { state.posting = true; Poll::Ready(TopicPost { inner: self.inner.clone() }) }
            }).await;
            let queues: Vec<_> = {
                let mut state = self.inner.state.lock().unwrap();
                state.queues.retain(|queue| queue.strong_count() != 0);
                state.queues.iter().filter_map(|queue| queue.upgrade().map(|inner| Queue { inner })).collect()
            };
            for queue in queues {
                if !queue.send(value.clone()).await && self.inner.state.lock().unwrap().closed {
                    fail("no se puede publicar en un Topic cerrado", None);
                }
            }
            drop(guard);
        }
        pub(crate) fn subscribe<F>(&self, mut callback: F) where T: 'static, F: FnMut(&T) + 'static {
            let view = self.view();
            spawn(move || async move { while let Some(value) = view.next().await { callback(&value); } });
        }
    }
    struct YieldSlot<T> { value: Option<T> }
    pub(crate) struct YieldSender<T> { slot: ::std::rc::Rc<::std::cell::RefCell<YieldSlot<T>>> }
    impl<T> YieldSender<T> {
        pub(crate) async fn emit(&self, value: T) {
            let mut value = Some(value);
            let mut offered = false;
            ::std::future::poll_fn(|_| {
                let mut slot = self.slot.borrow_mut();
                if !offered { slot.value = value.take(); offered = true; Poll::Pending }
                else if slot.value.is_none() { Poll::Ready(()) }
                else { Poll::Pending }
            }).await
        }
    }
    trait YieldCursor<T> {
        fn poll_next(&self, cx: &mut ::std::task::Context<'_>) -> Poll<Option<T>>;
    }
    struct YieldState<T, F> {
        slot: ::std::rc::Rc<::std::cell::RefCell<YieldSlot<T>>>,
        future: ::std::cell::RefCell<Option<Pin<Box<F>>>>,
    }
    impl<T, F> YieldCursor<T> for YieldState<T, F>
    where F: Future<Output = Result<(), Box<dyn ::std::any::Any + Send>>> {
        fn poll_next(&self, cx: &mut ::std::task::Context<'_>) -> Poll<Option<T>> {
            let mut future = self.future.borrow_mut();
            let Some(producer) = future.as_mut() else { return Poll::Ready(None); };
            let result = producer.as_mut().poll(cx);
            if let Some(value) = self.slot.borrow_mut().value.take() { return Poll::Ready(Some(value)); }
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
        pub(crate) fn new<F, Fut>(body: F) -> Self where F: FnOnce(YieldSender<T>) -> Fut, Fut: Future<Output = ()> + 'a {
            let slot = ::std::rc::Rc::new(::std::cell::RefCell::new(YieldSlot { value: None }));
            let future = catch_future(body(YieldSender { slot: slot.clone() }));
            Self(Box::new(YieldState { slot, future: ::std::cell::RefCell::new(Some(Box::pin(future))) }))
        }
        pub(crate) async fn next(&self) -> Option<T> {
            ::std::future::poll_fn(|cx| self.0.poll_next(cx)).await
        }
    }
    struct SyncSignal(::tokio::sync::Notify);
    impl SyncSignal {
        fn new() -> Self { Self(::tokio::sync::Notify::new()) }
        fn wait(&self) -> impl Future<Output = ()> + '_ { self.0.notified() }
        fn notify(&self) { self.0.notify_waiters(); }
    }
}

#[derive(Clone, Copy)]
struct Count {
    value: i32,
}

fn selectToken(token: &crate::zr_rt::CancelToken) -> crate::zr_rt::CancelToken {
    println!("token");
    return (*token).clone();
}

fn argument() -> i32 {
    println!("argument");
    return 4;
}

fn echo(value: i32) -> i32 {
    return value;
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let token: crate::zr_rt::CancelToken = crate::zr_rt::CancelToken::new(None);
    let ordered: crate::zr_rt::Task<i32> = {
        let __zr_token_0 = (selectToken(&token)).signal();
        let mut __zr_task_arg_5 = argument();
        {
            crate::zr_rt::spawn_with_token(__zr_token_0, move || async move {
                return echo(__zr_task_arg_5);
            })
        }
    };
    println!("{}", crate::zr_rt::wait_point((ordered).result()).await);
    let counts: crate::zr_rt::Shared<Count> = crate::zr_rt::Shared::new(Count { value: 0 }, &["value"]);
    let key: crate::zr_rt::Shared<Count> = (counts).clone();
    let queue: crate::zr_rt::Queue<i32> = crate::zr_rt::Queue::new(crate::zr_rt::SyncOptions::new(Some(0), 0, false));
    let ready: crate::zr_rt::Queue<i32> = crate::zr_rt::Queue::new(crate::zr_rt::SyncOptions::new(Some(0), 0, false));
    let readyKey: crate::zr_rt::Queue<i32> = (*(&ready)).clone();
    let loopToken: crate::zr_rt::CancelToken = crate::zr_rt::CancelToken::new(None);
    let r#loop: crate::zr_rt::Task<()> = {
        let __zr_token_1 = (loopToken).signal();
        let mut __zr_capture_2 = (key).clone();
        let mut __zr_capture_3 = readyKey;
        let mut __zr_capture_4 = queue;
        ::std::mem::drop(key);
        crate::zr_rt::spawn_with_token(__zr_token_1, move || async move {
            '__zr_blk_5: {
                {
                    let __zr_key_7 = (__zr_capture_2).clone();
                    let mut __zr_lock_6 = unsafe { (__zr_key_7).project("value", |p| ::std::ptr::addr_of_mut!((*p).value), "__zr_key_7.value") };
                    let __zr_locked_8 = &mut *__zr_lock_6;
                    {
                        (*__zr_locked_8) += 1;
                    }
                };
                crate::zr_rt::wait_point((__zr_capture_3).post(1)).await;
                {
                    match __zr_capture_4 { __zr_cursor_10 => {
                        '__zr_blk_9: while let Some(value) = crate::zr_rt::wait_point(__zr_cursor_10.next()).await {
                            println!("{}", value);
                        }
                    } }
                }
            }
        })
    };
    crate::zr_rt::wait_point((ready).next()).await;
    (loopToken).cancel();
    println!("{}", (crate::zr_rt::wait_point((r#loop).wait()).await).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", { let __zr_read_key_11 = (counts).clone(); let guard = unsafe { (__zr_read_key_11).project("value", |p| ::std::ptr::addr_of_mut!((*p).value), "__zr_read_key_11.value") }; let value = (*guard).clone(); value });
    let already: crate::zr_rt::CancelToken = crate::zr_rt::CancelToken::new(None);
    (already).cancel();
    let empty: crate::zr_rt::Queue<i32> = crate::zr_rt::Queue::new(crate::zr_rt::SyncOptions::new(Some(0), 0, false));
    let rescued: crate::zr_rt::Task<()> = {
        let __zr_token_12 = (already).signal();
        let mut __zr_capture_13 = empty;
        crate::zr_rt::spawn_with_token(__zr_token_12, move || async move {
            match crate::zr_rt::catch_future(async {
                '__zr_blk_15: {
                    println!("antes de esperar");
                    crate::zr_rt::wait_point((__zr_capture_13).next()).await;
                }
            }).await {
                Ok(__zr_tmp_16) => {
                    __zr_tmp_16
                },
                Err(__zr_tmp_17) => {
                    let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_17.as_ref()) };
                    '__zr_blk_15: {
                        println!("rescue: {}", e);
                    }
                },
            }
        })
    };
    println!("{}", (crate::zr_rt::wait_point((rescued).wait()).await).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let buffer: crate::zr_rt::Queue<i32> = { let __zr_option_18 = 1u32; crate::zr_rt::Queue::new(crate::zr_rt::SyncOptions::new(Some(__zr_option_18), 0, false)) };
    crate::zr_rt::wait_point((buffer).post(10)).await;
    let bufferKey: crate::zr_rt::Queue<i32> = (*(&buffer)).clone();
    let writerToken: crate::zr_rt::CancelToken = crate::zr_rt::CancelToken::new(None);
    let writer: crate::zr_rt::Task<()> = {
        let __zr_token_19 = (writerToken).signal();
        let mut __zr_task_arg_14 = 20;
        let mut __zr_task_arg_13 = bufferKey;
        {
            crate::zr_rt::spawn_with_token(__zr_token_19, move || async move {
                crate::zr_rt::wait_point((__zr_task_arg_13).post(__zr_task_arg_14)).await;
                return;
            })
        }
    };
    (writerToken).cancel();
    println!("{}", (crate::zr_rt::wait_point((writer).wait()).await).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (crate::zr_rt::wait_point((buffer).next()).await).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    (buffer).close();
    println!("{}", (crate::zr_rt::wait_point((buffer).next()).await).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}
