#![forbid(unsafe_code)]
// Generado por zer desde refs_access.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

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
    // Each leaf owns its value behind a mutex. Aggregate guards move the values
    // out while all descendant mutexes are held, then restore them before unlocking.
    pub(crate) trait SharedValue: Sized { type Storage: Storage<Value = Self>; }
    pub(crate) trait Storage: Sized {
        type Value;
        type Held<'a>: Held<Value = Self::Value> where Self: 'a;
        const PIECES: usize;
        fn new_at(value: Self::Value, next: &mut usize) -> Self;
        fn into_value(self) -> Self::Value;
        fn first_id(&self) -> usize;
        fn lock(&self, name: &'static str, explicit: bool) -> Result<Self::Held<'_>, String>;

        fn lock_implicit(&self, name: &'static str) -> Self::Held<'_> {
            self.lock(name, false).unwrap_or_else(|msg| panic!("{}", msg))
        }
    }
    pub(crate) trait Held {
        type Value;
        fn take(&mut self) -> Self::Value;
        fn put(&mut self, value: Self::Value);
    }
    pub(crate) struct Shared<T: SharedValue> { pub(crate) inner: ::std::sync::Arc<SharedInner<T>> }
    pub(crate) struct SharedInner<T: SharedValue> { storage: Option<T::Storage> }
    impl<T: SharedValue> ::std::ops::Deref for SharedInner<T> {
        type Target = T::Storage;
        fn deref(&self) -> &Self::Target { self.storage.as_ref().unwrap() }
    }
    impl<T: SharedValue> Drop for SharedInner<T> {
        fn drop(&mut self) { drop(self.storage.take().unwrap().into_value()); }
    }
    impl<T: SharedValue> Clone for Shared<T> { fn clone(&self) -> Self { Self { inner: self.inner.clone() } } }
    impl<T: SharedValue> Shared<T> {
        pub(crate) fn new(value: T) -> Self {
            let mut next = NEXT_PIECE.fetch_add(T::Storage::PIECES, ::std::sync::atomic::Ordering::Relaxed);
            let storage = T::Storage::new_at(value, &mut next);
            Self { inner: ::std::sync::Arc::new(SharedInner { storage: Some(storage) }) }
        }
    }
    pub(crate) struct Leaf<T> {
        slot: ::std::sync::Mutex<PieceSlot<T>>,
        ready: ::std::sync::Condvar,
        owner: ::std::sync::Arc<::std::sync::atomic::AtomicUsize>,
        id: usize,
    }
    struct PieceSlot<T> { value: Option<T>, waiters: usize }
    pub(crate) struct PieceGuard<'a, T> { leaf: &'a Leaf<T>, value: Option<T> }
    impl<T> Storage for Leaf<T> {
        type Value = T;
        type Held<'a> = PieceGuard<'a, T> where T: 'a;
        const PIECES: usize = 1;
        fn new_at(value: T, next: &mut usize) -> Self {
            let id = *next;
            *next += 1;
            Self {
                slot: ::std::sync::Mutex::new(PieceSlot { value: Some(value), waiters: 0 }),
                ready: ::std::sync::Condvar::new(),
                owner: ::std::sync::Arc::new(::std::sync::atomic::AtomicUsize::new(0)),
                id,
            }
        }
        fn into_value(self) -> T { self.slot.into_inner().unwrap_or_else(|e| e.into_inner()).value.unwrap() }
        fn first_id(&self) -> usize { self.id }
        fn lock(&self, name: &'static str, explicit: bool) -> Result<Self::Held<'_>, String> {
            use ::std::sync::atomic::Ordering;
            let me = shared_thread();
            let mut slot = self.slot.lock().unwrap_or_else(|e| e.into_inner());
            if slot.value.is_none() {
                slot.waiters += 1;
                let delay = ::std::time::Duration::from_secs(1);
                let deadline = ::std::time::Instant::now() + delay;
                let mut registered = false;
                while slot.value.is_none() {
                    let remaining = deadline.saturating_duration_since(::std::time::Instant::now());
                    if remaining.is_zero() {
                        let mut waits = lock_waits();
                        if !registered {
                            waits.insert(me, LockWait { id: self.id, name, explicit, owner: self.owner.clone() });
                            registered = true;
                        }
                        if let Some(msg) = deadlock(&waits, me) {
                            waits.remove(&me);
                            slot.waiters -= 1;
                            return Err(msg);
                        }
                    }
                    let timeout = if remaining.is_zero() { delay } else { remaining };
                    let (next, _) = self.ready.wait_timeout(slot, timeout).unwrap_or_else(|e| e.into_inner());
                    slot = next;
                }
                if registered {
                    lock_waits().remove(&me);
                }
                slot.waiters -= 1;
            }
            self.owner.store(me, Ordering::Release);
            Ok(PieceGuard { leaf: self, value: slot.value.take() })
        }
    }
    impl<T> Held for PieceGuard<'_, T> {
        type Value = T;
        fn take(&mut self) -> T { self.value.take().unwrap() }
        fn put(&mut self, value: T) { self.value = Some(value); }
    }
    impl<T> Drop for PieceGuard<'_, T> {
        fn drop(&mut self) {
            let mut slot = self.leaf.slot.lock().unwrap_or_else(|e| e.into_inner());
            self.leaf.owner.store(0, ::std::sync::atomic::Ordering::Release);
            slot.value = self.value.take();
            if slot.waiters > 0 {
                self.leaf.ready.notify_one();
            }
        }
    }
    pub(crate) struct SharedGuard<H: Held> { value: Option<H::Value>, held: H }
    impl<H: Held> SharedGuard<H> {
        pub(crate) fn new(mut held: H) -> Self { let value = Some(held.take()); Self { value, held } }
    }
    impl<H: Held> ::std::ops::Deref for SharedGuard<H> {
        type Target = H::Value;
        fn deref(&self) -> &Self::Target { self.value.as_ref().unwrap() }
    }
    impl<H: Held> ::std::ops::DerefMut for SharedGuard<H> {
        fn deref_mut(&mut self) -> &mut Self::Target { self.value.as_mut().unwrap() }
    }
    impl<H: Held> Drop for SharedGuard<H> {
        fn drop(&mut self) { self.held.put(self.value.take().unwrap()); }
    }
    macro_rules! shared_leaf { ($($t:ty),*) => { $(impl SharedValue for $t { type Storage = Leaf<Self>; })* }; }
    shared_leaf!((), bool, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64, char, ::std::string::String);
    impl<T> SharedValue for Vec<T> { type Storage = Leaf<Self>; }
    impl<T> SharedValue for Option<T> { type Storage = Leaf<Self>; }
    impl<T: ?Sized> SharedValue for Box<T> { type Storage = Leaf<Self>; }
    impl<T: ?Sized> SharedValue for ::std::rc::Rc<T> { type Storage = Leaf<Self>; }
    impl<T: ?Sized> SharedValue for ::std::sync::Arc<T> { type Storage = Leaf<Self>; }
    impl<T: SharedValue> SharedValue for Shared<T> { type Storage = Leaf<Self>; }
    // A contiguous ID range per allocation orders whole objects and their pieces
    // consistently, even when other threads allocate objects concurrently.
    static NEXT_PIECE: ::std::sync::atomic::AtomicUsize = ::std::sync::atomic::AtomicUsize::new(1);
    fn shared_thread() -> usize {
        use ::std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT_THREAD: AtomicUsize = AtomicUsize::new(1);
        ::std::thread_local! { static ID: usize = NEXT_THREAD.fetch_add(1, Ordering::Relaxed); }
        ID.with(|id| *id)
    }

    // Lock bodies run synchronously, so a thread holds its pieces until it leaves
    // the block. Only waits that reach the timeout enter the graph.
    struct LockWait {
        id: usize,
        name: &'static str,
        explicit: bool,
        owner: ::std::sync::Arc<::std::sync::atomic::AtomicUsize>,
    }
    type LockWaits = ::std::collections::HashMap<usize, LockWait>;
    fn lock_waits() -> ::std::sync::MutexGuard<'static, LockWaits> {
        static WAITS: ::std::sync::OnceLock<::std::sync::Mutex<LockWaits>> = ::std::sync::OnceLock::new();
        WAITS.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
    }
    fn deadlock(waits: &LockWaits, me: usize) -> Option<String> {
        use ::std::sync::atomic::Ordering;
        let mut task = me;
        let mut chain = Vec::new();
        let mut has_explicit = false;
        for _ in 0..waits.len() {
            let waiting = waits.get(&task)?;
            let owner = waiting.owner.load(Ordering::Acquire);
            has_explicit |= waiting.explicit;
            chain.push((task, waiting, owner));
            if owner == me {
                // Prefer a lock with a Result over an implicit access without one.
                if has_explicit && !waits[&me].explicit {
                    return None;
                }
                let mut msg = String::from("deadlock:");
                for (task, waiting, owner) in chain {
                    msg.push_str(&format!(" tarea {} espera candado {} ({}) de tarea {};", task, waiting.id, waiting.name, owner));
                }
                return Some(msg);
            }
            task = owner;
        }
        None
    }
    impl<T, E> SharedValue for ::std::result::Result<T, E> { type Storage = Leaf<Self>; }
    impl<T> SharedValue for Task<T> { type Storage = Leaf<Self>; }
    impl<T0, T1> SharedValue for (T0, T1,) { type Storage = Leaf<Self>; }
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
            if let Some(error) = self.finish(::std::thread::panicking()) { ::std::panic::resume_unwind(error); }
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
            Err(error) if !original_failure => *result = Err(error),
            _ => {}
        }
    }
    pub(super) async fn cleanup_async<T>(result: &mut Result<T, Box<dyn ::std::any::Any + Send>>, original_failure: bool, action: impl Future<Output = ()>) {
        match catch_future(action).await {
            Err(error) if !original_failure => *result = Err(error),
            _ => {}
        }
    }
}

#[derive(Clone)]
struct State {
    n: i32,
    items: Vec<i32>,
}
pub(crate) struct __zr_pieces_0 {
    pub(crate) n: <i32 as crate::zr_rt::SharedValue>::Storage,
    pub(crate) items: <Vec<i32> as crate::zr_rt::SharedValue>::Storage,
}
pub(crate) struct __zr_held_1<'a> {
    n: <<i32 as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::Held<'a>,
    items: <<Vec<i32> as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::Held<'a>,
}
impl crate::zr_rt::SharedValue for State { type Storage = __zr_pieces_0; }
impl crate::zr_rt::Storage for __zr_pieces_0 {
    type Value = State;
    type Held<'a> = __zr_held_1<'a> where Self: 'a;
    const PIECES: usize = <<i32 as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::PIECES + <<Vec<i32> as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::PIECES;
    fn new_at(mut value: Self::Value, next: &mut usize) -> Self {
        let State { n, items } = value;
        Self {
            n: crate::zr_rt::Storage::new_at(n, next),
            items: crate::zr_rt::Storage::new_at(items, next),
        }
    }
    fn into_value(self) -> Self::Value {
        State { n: crate::zr_rt::Storage::into_value(self.n), items: crate::zr_rt::Storage::into_value(self.items) }
    }
    fn first_id(&self) -> usize { crate::zr_rt::Storage::first_id(&self.n) }
    fn lock(&self, name: &'static str, explicit: bool) -> ::std::result::Result<Self::Held<'_>, ::std::string::String> {
        ::std::result::Result::Ok(__zr_held_1 {
            n: crate::zr_rt::Storage::lock(&self.n, name, explicit)?,
            items: crate::zr_rt::Storage::lock(&self.items, name, explicit)?,
        })
    }
}
impl<'a> crate::zr_rt::Held for __zr_held_1<'a> {
    type Value = State;
    fn take(&mut self) -> Self::Value {
        State { n: crate::zr_rt::Held::take(&mut self.n), items: crate::zr_rt::Held::take(&mut self.items) }
    }
    fn put(&mut self, mut value: Self::Value) {
        let State { n, items } = value;
        crate::zr_rt::Held::put(&mut self.n, n);
        crate::zr_rt::Held::put(&mut self.items, items);
    }
}

#[derive(Clone)]
struct Lease { pub(crate) __zr_payload_7: ::std::option::Option<__zr_fields_6> }
impl ::std::ops::Deref for Lease {
    type Target = __zr_fields_6;
    fn deref(&self) -> &Self::Target { self.__zr_payload_7.as_ref().unwrap() }
}
impl ::std::ops::DerefMut for Lease {
    fn deref_mut(&mut self) -> &mut Self::Target { self.__zr_payload_7.as_mut().unwrap() }
}
#[derive(Clone)]
pub(crate) struct __zr_fields_6 {
    id: i32,
}
pub(crate) struct __zr_pieces_4 {
    pub(crate) id: <i32 as crate::zr_rt::SharedValue>::Storage,
}
pub(crate) struct __zr_held_5<'a> {
    id: <<i32 as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::Held<'a>,
}
impl crate::zr_rt::SharedValue for Lease { type Storage = __zr_pieces_4; }
impl crate::zr_rt::Storage for __zr_pieces_4 {
    type Value = Lease;
    type Held<'a> = __zr_held_5<'a> where Self: 'a;
    const PIECES: usize = <<i32 as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::PIECES;
    fn new_at(mut value: Self::Value, next: &mut usize) -> Self {
        let value = value.__zr_payload_7.take().unwrap();
        let __zr_fields_6 { id } = value;
        Self {
            id: crate::zr_rt::Storage::new_at(id, next),
        }
    }
    fn into_value(self) -> Self::Value {
        Lease { __zr_payload_7: ::std::option::Option::Some(__zr_fields_6 { id: crate::zr_rt::Storage::into_value(self.id) }) }
    }
    fn first_id(&self) -> usize { crate::zr_rt::Storage::first_id(&self.id) }
    fn lock(&self, name: &'static str, explicit: bool) -> ::std::result::Result<Self::Held<'_>, ::std::string::String> {
        ::std::result::Result::Ok(__zr_held_5 {
            id: crate::zr_rt::Storage::lock(&self.id, name, explicit)?,
        })
    }
}
impl<'a> crate::zr_rt::Held for __zr_held_5<'a> {
    type Value = Lease;
    fn take(&mut self) -> Self::Value {
        Lease { __zr_payload_7: ::std::option::Option::Some(__zr_fields_6 { id: crate::zr_rt::Held::take(&mut self.id) }) }
    }
    fn put(&mut self, mut value: Self::Value) {
        let value = value.__zr_payload_7.take().unwrap();
        let __zr_fields_6 { id } = value;
        crate::zr_rt::Held::put(&mut self.id, id);
    }
}

#[derive(Clone)]
struct Leases {
    items: Vec<Lease>,
}
pub(crate) struct __zr_pieces_8 {
    pub(crate) items: <Vec<Lease> as crate::zr_rt::SharedValue>::Storage,
}
pub(crate) struct __zr_held_9<'a> {
    items: <<Vec<Lease> as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::Held<'a>,
}
impl crate::zr_rt::SharedValue for Leases { type Storage = __zr_pieces_8; }
impl crate::zr_rt::Storage for __zr_pieces_8 {
    type Value = Leases;
    type Held<'a> = __zr_held_9<'a> where Self: 'a;
    const PIECES: usize = <<Vec<Lease> as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::PIECES;
    fn new_at(mut value: Self::Value, next: &mut usize) -> Self {
        let Leases { items } = value;
        Self {
            items: crate::zr_rt::Storage::new_at(items, next),
        }
    }
    fn into_value(self) -> Self::Value {
        Leases { items: crate::zr_rt::Storage::into_value(self.items) }
    }
    fn first_id(&self) -> usize { crate::zr_rt::Storage::first_id(&self.items) }
    fn lock(&self, name: &'static str, explicit: bool) -> ::std::result::Result<Self::Held<'_>, ::std::string::String> {
        ::std::result::Result::Ok(__zr_held_9 {
            items: crate::zr_rt::Storage::lock(&self.items, name, explicit)?,
        })
    }
}
impl<'a> crate::zr_rt::Held for __zr_held_9<'a> {
    type Value = Leases;
    fn take(&mut self) -> Self::Value {
        Leases { items: crate::zr_rt::Held::take(&mut self.items) }
    }
    fn put(&mut self, mut value: Self::Value) {
        let Leases { items } = value;
        crate::zr_rt::Held::put(&mut self.items, items);
    }
}

#[derive(Clone, Copy)]
struct Counter {
    n: i32,
}
pub(crate) struct __zr_pieces_12 {
    pub(crate) n: <i32 as crate::zr_rt::SharedValue>::Storage,
}
pub(crate) struct __zr_held_13<'a> {
    n: <<i32 as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::Held<'a>,
}
impl crate::zr_rt::SharedValue for Counter { type Storage = __zr_pieces_12; }
impl crate::zr_rt::Storage for __zr_pieces_12 {
    type Value = Counter;
    type Held<'a> = __zr_held_13<'a> where Self: 'a;
    const PIECES: usize = <<i32 as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::PIECES;
    fn new_at(mut value: Self::Value, next: &mut usize) -> Self {
        let Counter { n } = value;
        Self {
            n: crate::zr_rt::Storage::new_at(n, next),
        }
    }
    fn into_value(self) -> Self::Value {
        Counter { n: crate::zr_rt::Storage::into_value(self.n) }
    }
    fn first_id(&self) -> usize { crate::zr_rt::Storage::first_id(&self.n) }
    fn lock(&self, name: &'static str, explicit: bool) -> ::std::result::Result<Self::Held<'_>, ::std::string::String> {
        ::std::result::Result::Ok(__zr_held_13 {
            n: crate::zr_rt::Storage::lock(&self.n, name, explicit)?,
        })
    }
}
impl<'a> crate::zr_rt::Held for __zr_held_13<'a> {
    type Value = Counter;
    fn take(&mut self) -> Self::Value {
        Counter { n: crate::zr_rt::Held::take(&mut self.n) }
    }
    fn put(&mut self, mut value: Self::Value) {
        let Counter { n } = value;
        crate::zr_rt::Held::put(&mut self.n, n);
    }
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
    fn drop(&mut self) { if self.__zr_payload_7.is_some() { self.__zr_dispose(); } }
}

fn inspect(items: &[Lease]) {
    println!("{}", ((items).len()));
}

fn echo(n: i32) -> i32 {
    return n;
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let r: crate::zr_rt::Shared<State> = crate::zr_rt::Shared::new(State { n: 2, items: vec![3] });
    {
        let __zr_access_key_16 = (r).clone();
        let mut __zr_access_17 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_access_key_16).inner).n, "__zr_access_key_16.n"));
        let __zr_borrow_18 = &mut *__zr_access_17;
        (*__zr_borrow_18) += ((*__zr_borrow_18)).clone();
    }
    {
        let __zr_access_key_19 = (r).clone();
        let mut __zr_access_20 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_access_key_19).inner).items, "__zr_access_key_19.items"));
        let __zr_borrow_21 = &mut *__zr_access_20;
        {
            let __zr_tmp_23 = (0) as usize;
            let _ = &(((*__zr_borrow_21))[__zr_tmp_23]);
            let __zr_tmp_22 = ((*__zr_borrow_21))[(0) as usize];
            ((*__zr_borrow_21))[__zr_tmp_23] += __zr_tmp_22;
        }
    }
    println!("{} {}", { let __zr_read_key_24 = (r).clone(); let guard = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_read_key_24).inner).n, "__zr_read_key_24.n")); let value = (*guard).clone(); value }, {
        let __zr_access_key_25 = (r).clone();
        let mut __zr_access_26 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_access_key_25).inner).items, "__zr_access_key_25.items"));
        let __zr_borrow_27 = &mut *__zr_access_26;
        let __zr_read_28 = ((*__zr_borrow_27))[(0) as usize];
        __zr_read_28
    } + {
        let __zr_access_key_29 = (r).clone();
        let mut __zr_access_30 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_access_key_29).inner).items, "__zr_access_key_29.items"));
        let __zr_borrow_31 = &mut *__zr_access_30;
        let __zr_read_32 = ((*__zr_borrow_31))[(0) as usize];
        __zr_read_32
    });
    let snapshot: i32 = {
        let __zr_access_key_33 = (r).clone();
        let mut __zr_access_34 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_access_key_33).inner).n, "__zr_access_key_33.n"));
        let __zr_borrow_35 = &mut *__zr_access_34;
        let __zr_read_36 = ((*__zr_borrow_35)).clone();
        __zr_read_36
    };
    let t: crate::zr_rt::Task<i32> = {
        let mut __zr_capture_37 = snapshot;
        crate::zr_rt::launch_task!(move || async move {
            '__zr_blk_38: {
                break '__zr_blk_38 echo(__zr_capture_37);
            }
        })
    };
    {
        let __zr_access_key_39 = (r).clone();
        let mut __zr_access_40 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_access_key_39).inner).n, "__zr_access_key_39.n"));
        let __zr_borrow_41 = &mut *__zr_access_40;
        (*__zr_borrow_41) = 9;
    }
    let (tValue, _tErr) = (match (t).wait_copy().await { ::std::result::Result::Ok(__zr_value_42) => (Some(__zr_value_42), None), ::std::result::Result::Err(__zr_error_43) => (None, Some(__zr_error_43)) });
    println!("{}", (tValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", { let __zr_read_key_44 = (r).clone(); let guard = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_read_key_44).inner).n, "__zr_read_key_44.n")); let value = (*guard).clone(); value });
    let c: crate::zr_rt::Shared<Counter> = crate::zr_rt::Shared::new(Counter { n: 0 });
    '__zr_acquire_45: {
        let __zr_key_46 = (c).clone();
        let __zr_held_47 = match crate::zr_rt::Storage::lock(&(**(__zr_key_46).inner), "c", true) { ::std::result::Result::Ok(held) => held, ::std::result::Result::Err(_) => break '__zr_acquire_45 };
        let mut __zr_lock_48 = crate::zr_rt::SharedGuard::new(__zr_held_47);
        let __zr_locked_49 = &mut *__zr_lock_48;
        {
            let mut __zr_pending_53: ::std::option::Option<(crate::zr_rt::Shared<Counter>,)> = ::std::option::Option::None;
            let __zr_once_57 = crate::zr_rt::Once;
            let mut __zr_result_58 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_57);
                __zr_pending_53 = ::std::option::Option::Some(((c).clone(),));
                (*__zr_locked_49).add(1);
            }));
            let __zr_failed_59 = __zr_result_58.is_err();
            let mut __zr_cleanup_result_60: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some((mut __zr_deferred_50,)) = __zr_pending_53.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_60, __zr_failed_59, || {
                    let mut __zr_deferred_50 = __zr_deferred_50;
                    (*__zr_locked_49).add(2);
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_61) = __zr_cleanup_result_60 { __zr_result_58 = ::std::result::Result::Err(__zr_cleanup_failure_61); }
            match __zr_result_58 {
                Ok(__zr_tmp_55) => {
                    __zr_tmp_55
                },
                Err(__zr_tmp_56) => {
                    ::std::panic::resume_unwind(__zr_tmp_56)
                },
            }
        }
    };
    println!("{}", {
        let mut __zr_access_62 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(c).inner), "c"));
        let __zr_borrow_63 = &mut *__zr_access_62;
        (*__zr_borrow_63).get()
    });
    '__zr_blk_64: for i in 0..4 {
        '__zr_acquire_65: {
            let __zr_key_66 = (c).clone();
            let __zr_held_67 = match crate::zr_rt::Storage::lock(&(**(__zr_key_66).inner), "c", true) { ::std::result::Result::Ok(held) => held, ::std::result::Result::Err(_) => break '__zr_acquire_65 };
            let mut __zr_lock_68 = crate::zr_rt::SharedGuard::new(__zr_held_67);
            let __zr_locked_69 = &mut *__zr_lock_68;
            {
                (*__zr_locked_69).add(1);
                if i == 1 {
                    break '__zr_blk_64;
                }
            }
        };
    }
    '__zr_acquire_70: {
        let __zr_key_71 = (c).clone();
        let __zr_held_72 = match crate::zr_rt::Storage::lock(&(**(__zr_key_71).inner), "c", true) { ::std::result::Result::Ok(held) => held, ::std::result::Result::Err(_) => break '__zr_acquire_70 };
        let mut __zr_lock_73 = crate::zr_rt::SharedGuard::new(__zr_held_72);
        let __zr_locked_74 = &mut *__zr_lock_73;
        {
            (*__zr_locked_74).add(10);
        }
    };
    println!("{}", {
        let mut __zr_access_75 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(c).inner), "c"));
        let __zr_borrow_76 = &mut *__zr_access_75;
        (*__zr_borrow_76).get()
    });
    '__zr_acquire_77: {
        let __zr_key_78 = (c).clone();
        let __zr_held_79 = match crate::zr_rt::Storage::lock(&(**(__zr_key_78).inner), "c", true) { ::std::result::Result::Ok(held) => held, ::std::result::Result::Err(_) => break '__zr_acquire_77 };
        let mut __zr_lock_80 = crate::zr_rt::SharedGuard::new(__zr_held_79);
        let __zr_locked_81 = &mut *__zr_lock_80;
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                (*__zr_locked_81).add(1);
                crate::zr_rt::fail(&("fallo").to_string());
            })) {
                Ok(__zr_tmp_83) => {
                    __zr_tmp_83
                },
                Err(__zr_tmp_84) => {
                    let mut e = crate::zr_rt::caught_error(__zr_tmp_84);
                    println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref(&e)));
                },
            }
        }
    };
    '__zr_acquire_85: {
        let __zr_key_86 = (c).clone();
        let __zr_held_87 = match crate::zr_rt::Storage::lock(&(**(__zr_key_86).inner), "c", true) { ::std::result::Result::Ok(held) => held, ::std::result::Result::Err(_) => break '__zr_acquire_85 };
        let mut __zr_lock_88 = crate::zr_rt::SharedGuard::new(__zr_held_87);
        let __zr_locked_89 = &mut *__zr_lock_88;
        {
            (*__zr_locked_89).add(2);
        }
    };
    println!("{}", {
        let mut __zr_access_90 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(c).inner), "c"));
        let __zr_borrow_91 = &mut *__zr_access_90;
        (*__zr_borrow_91).get()
    });
    let leases: crate::zr_rt::Shared<Leases> = crate::zr_rt::Shared::new(Leases { items: vec![Lease { __zr_payload_7: ::std::option::Option::Some(__zr_fields_6 { id: 1 }) }] });
    println!("{}", {
        let __zr_access_key_92 = (leases).clone();
        let mut __zr_access_93 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_access_key_92).inner).items, "__zr_access_key_92.items"));
        let __zr_borrow_94 = &mut *__zr_access_93;
        let __zr_read_95 = (((*__zr_borrow_94)).len());
        __zr_read_95
    });
    println!("{}", {
        let __zr_access_key_96 = (leases).clone();
        let mut __zr_access_97 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_access_key_96).inner).items, "__zr_access_key_96.items"));
        let __zr_borrow_98 = &mut *__zr_access_97;
        let __zr_read_99 = ((*__zr_borrow_98))[(0) as usize].id;
        __zr_read_99
    } + {
        let __zr_access_key_100 = (leases).clone();
        let mut __zr_access_101 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_access_key_100).inner).items, "__zr_access_key_100.items"));
        let __zr_borrow_102 = &mut *__zr_access_101;
        let __zr_read_103 = ((*__zr_borrow_102))[(0) as usize].id;
        __zr_read_103
    });
    {
        let mut __zr_access_104 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(leases).inner).items, "leases.items"));
        let __zr_borrow_105 = &mut *__zr_access_104;
        inspect(&(*__zr_borrow_105))
    };
    {
        '__zr_blk_106: {
            let copied: Vec<Lease> = {
                let __zr_access_key_107 = (leases).clone();
                let mut __zr_access_108 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_access_key_107).inner).items, "__zr_access_key_107.items"));
                let __zr_borrow_109 = &mut *__zr_access_108;
                let __zr_read_110 = ((*__zr_borrow_109)).clone();
                __zr_read_110
            };
            println!("{}", ((copied).len()));
        }
    };
    println!("read done");
    let numbers: crate::zr_rt::Shared<Vec<i32>> = crate::zr_rt::Shared::new(vec![1]);
    '__zr_acquire_111: {
        let __zr_key_112 = (numbers).clone();
        let __zr_held_113 = match crate::zr_rt::Storage::lock(&(**(__zr_key_112).inner), "numbers", true) { ::std::result::Result::Ok(held) => held, ::std::result::Result::Err(_) => break '__zr_acquire_111 };
        let mut __zr_lock_114 = crate::zr_rt::SharedGuard::new(__zr_held_113);
        let __zr_locked_115 = &mut *__zr_lock_114;
        {
            { let __zr_tmp_116 = 2; let __zr_tmp_117 = &mut ((*__zr_locked_115)); __zr_tmp_117.push(__zr_tmp_116);  };
            {
                let __zr_tmp_119 = (0) as usize;
                let _ = &(((*__zr_locked_115))[__zr_tmp_119]);
                let __zr_tmp_118 = 3;
                ((*__zr_locked_115))[__zr_tmp_119] += __zr_tmp_118;
            }
        }
    };
    println!("{}", {
        let __zr_access_key_120 = (numbers).clone();
        let mut __zr_access_121 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_access_key_120).inner), "__zr_access_key_120"));
        let __zr_borrow_122 = &mut *__zr_access_121;
        let __zr_read_123 = (((*__zr_borrow_122)).len());
        __zr_read_123
    });
    println!("{}", {
        let __zr_access_key_124 = (numbers).clone();
        let mut __zr_access_125 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_access_key_124).inner), "__zr_access_key_124"));
        let __zr_borrow_126 = &mut *__zr_access_125;
        let __zr_read_127 = ((*__zr_borrow_126))[(0) as usize];
        __zr_read_127
    } + {
        let __zr_access_key_128 = (numbers).clone();
        let mut __zr_access_129 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_access_key_128).inner), "__zr_access_key_128"));
        let __zr_borrow_130 = &mut *__zr_access_129;
        let __zr_read_131 = ((*__zr_borrow_130))[(1) as usize];
        __zr_read_131
    });
    let taskKey: crate::zr_rt::Shared<Lease> = crate::zr_rt::Shared::new(Lease { __zr_payload_7: ::std::option::Option::Some(__zr_fields_6 { id: 7 }) });
    let work: crate::zr_rt::Task<()> = {
        let mut __zr_capture_132 = taskKey;
        crate::zr_rt::thread(move || async move {
            '__zr_blk_133: {
                println!("{}", { let __zr_read_key_134 = (__zr_capture_132).clone(); let guard = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_read_key_134).inner).id, "__zr_read_key_134.id")); let value = (*guard).clone(); value });
                println!("task");
            }
        })
    };
    let _ = (work).wait().await;
    println!("task done");
    let callKey: crate::zr_rt::Shared<Lease> = crate::zr_rt::Shared::new(Lease { __zr_payload_7: ::std::option::Option::Some(__zr_fields_6 { id: 8 }) });
    let call: crate::zr_rt::Task<i32> = {
        let mut __zr_capture_135 = callKey;
        crate::zr_rt::thread(move || async move {
            '__zr_blk_136: {
                break '__zr_blk_136 ({
                    let mut __zr_access_137 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_capture_135).inner), "callKey"));
                    let __zr_borrow_138 = &mut *__zr_access_137;
                    (*__zr_borrow_138).get()
                });
            }
        })
    };
    let (callValue, _callErr) = (match (call).wait_copy().await { ::std::result::Result::Ok(__zr_value_139) => (Some(__zr_value_139), None), ::std::result::Result::Err(__zr_error_140) => (None, Some(__zr_error_140)) });
    println!("{}", (callValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}

impl crate::zr_rt::WorkerPool { const SYNC_CALLBACKS: bool = false; }
