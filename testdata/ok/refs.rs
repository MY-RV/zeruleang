// Generado por zer desde refs.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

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
                if let Some(Err(error)) = &s.value { eprintln!("tarea huérfana: {}", error); }
            }
        }
    }
    fn receipt<T>() -> Task<T> {
        ACTIVE.fetch_add(1, Ordering::SeqCst);
        Task { state: Arc::new(Mutex::new(State { value: None, order: 0, observed: false, handles: 1, wakers: Vec::new() })) }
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
            ::std::future::poll_fn(|cx| {
                let mut s = self.state.lock().unwrap();
                s.observed = true;
                match &s.value {
                    Some(Ok(_)) => Poll::Ready(None),
                    Some(Err(error)) => Poll::Ready(Some(super::ZrError { msg: error.clone() })),
                    None => { listen(&mut s, cx); Poll::Pending }
                }
            }).await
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
            let failure = ::std::future::poll_fn(|cx| {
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
            }).await;
            if let Some((_, error)) = failure { fail(&error, None); }
            let mut values = Vec::with_capacity(tasks.len());
            for task in tasks { values.push(task.result().await); }
            values
        })
    }
    pub(super) fn race<T: 'static>(tasks: Vec<Task<T>>) -> Task<T> {
        for t in &tasks { t.state.lock().unwrap().observed = true; }
        spawn(move || async move {
            let winner = ::std::future::poll_fn(|cx| {
                let mut winner = None;
                for (index, task) in tasks.iter().enumerate() {
                    let mut s = task.state.lock().unwrap();
                    if s.value.is_some() {
                        if winner.map_or(true, |(_, order)| s.order < order) { winner = Some((index, s.order)); }
                    } else { listen(&mut s, cx); }
                }
                match winner { Some((index, _)) => Poll::Ready(index), None => Poll::Pending }
            }).await;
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
        ::std::thread::spawn(move || { complete(state, execute(catch_future(shared_task(body())))); });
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
    pub(super) fn spawn<T: 'static, F, Fut>(body: F) -> Task<T>
    where F: FnOnce() -> Fut + 'static, Fut: Future<Output = T> + 'static {
        let task = receipt();
        let state = task.state.clone();
        ::tokio::task::spawn_local(async move { complete(state, catch_future(shared_task(body())).await); });
        task
    }
    fn execute<F: Future>(future: F) -> F::Output {
        let runtime = ::tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let local = ::tokio::task::LocalSet::new();
        let value = local.block_on(&runtime, future);
        runtime.block_on(local);
        value
    }
}

#[derive(Clone, Copy)]
struct Counter {
    n: i32,
}

#[derive(Clone)]
struct State {
    left: Counter,
    right: Counter,
}

impl Counter {
    fn add(&mut self, v: i32) {
        self.n += v;
    }

    fn get(&self) -> i32 {
        return self.n;
    }
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let c: Counter = Counter { n: 0 };
    println!("{}", c.get());
    let c: crate::zr_rt::Shared<Counter> = crate::zr_rt::Shared::new(c, &["n"]);
    let shared: crate::zr_rt::Shared<Counter> = (c).clone();
    let first: crate::zr_rt::Shared<Counter> = (shared).clone();
    let second: crate::zr_rt::Shared<Counter> = (shared).clone();
    let a: crate::zr_rt::Task<()> = {
        let mut __zr_capture_0 = (first).clone();
        ::std::mem::drop(first);
        crate::zr_rt::thread(move || async move {
            '__zr_blk_1: {
                for _ in 0..100 {
                    {
                        let __zr_key_3 = (__zr_capture_0).clone();
                        let mut __zr_lock_2 = unsafe { (__zr_key_3).project("", |p| p, "__zr_key_3") };
                        let __zr_locked_4 = &mut *__zr_lock_2;
                        {
                            (*__zr_locked_4).add(1);
                        }
                    };
                }
            }
        })
    };
    let b: crate::zr_rt::Task<()> = {
        let mut __zr_capture_5 = (second).clone();
        ::std::mem::drop(second);
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_6: {
                for _ in 0..100 {
                    {
                        let __zr_key_8 = (__zr_capture_5).clone();
                        let mut __zr_lock_7 = unsafe { (__zr_key_8).project("n", |p| ::std::ptr::addr_of_mut!((*p).n), "__zr_key_8.n") };
                        let __zr_locked_9 = &mut *__zr_lock_7;
                        {
                            (*__zr_locked_9) += 1;
                        }
                    };
                }
            }
        })
    };
    (a).wait().await;
    (b).wait().await;
    println!("{}", {
        let mut __zr_access_10 = unsafe { (c).project("", |p| p, "c") };
        let __zr_borrow_11 = &mut *__zr_access_10;
        (*__zr_borrow_11).get()
    });
    println!("{}", {
        let mut __zr_access_12 = unsafe { (shared).project("", |p| p, "shared") };
        let __zr_borrow_13 = &mut *__zr_access_12;
        (*__zr_borrow_13).get()
    });
    let value: i32 = {
        let __zr_key_15 = (shared).clone();
        let mut __zr_lock_14 = unsafe { (__zr_key_15).project("", |p| p, "__zr_key_15") };
        let __zr_locked_16 = &mut *__zr_lock_14;
        '__zr_blk_17: {
            break '__zr_blk_17 ((*__zr_locked_16).n).clone() + 1;
        }
    };
    println!("{}", value);
    let mut copy: Counter = {
        let __zr_access_key_18 = (shared).clone();
        let mut __zr_access_19 = unsafe { (__zr_access_key_18).project("", |p| p, "__zr_access_key_18") };
        let __zr_borrow_20 = &mut *__zr_access_19;
        let __zr_read_21 = ((*__zr_borrow_20)).clone();
        __zr_read_21
    };
    copy.add(2);
    println!("{}", copy.get());
    println!("{}", {
        let mut __zr_access_22 = unsafe { (shared).project("", |p| p, "shared") };
        let __zr_borrow_23 = &mut *__zr_access_22;
        (*__zr_borrow_23).get()
    });
    let state: crate::zr_rt::Shared<State> = crate::zr_rt::Shared::new(State { left: Counter { n: 1 }, right: Counter { n: 2 } }, &["left.n", "right.n"]);
    {
        let __zr_key_25 = (state).clone();
        let mut __zr_lock_24 = unsafe { (__zr_key_25).project("left", |p| ::std::ptr::addr_of_mut!((*p).left), "__zr_key_25.left") };
        let __zr_locked_26 = &mut *__zr_lock_24;
        {
            (*__zr_locked_26).add(10);
            {
                let __zr_key_28 = (state).clone();
                let mut __zr_lock_27 = unsafe { (__zr_key_28).project("right", |p| ::std::ptr::addr_of_mut!((*p).right), "__zr_key_28.right") };
                let __zr_locked_29 = &mut *__zr_lock_27;
                {
                    (*__zr_locked_29).add(20);
                }
            };
        }
    };
    println!("{}", {
        let mut __zr_access_30 = unsafe { (state).project("left", |p| ::std::ptr::addr_of_mut!((*p).left), "state.left") };
        let __zr_borrow_31 = &mut *__zr_access_30;
        (*__zr_borrow_31).get()
    });
    println!("{}", {
        let mut __zr_access_32 = unsafe { (state).project("right", |p| ::std::ptr::addr_of_mut!((*p).right), "state.right") };
        let __zr_borrow_33 = &mut *__zr_access_32;
        (*__zr_borrow_33).get()
    });
    let raw: Counter = Counter { n: 5 };
    let raw: crate::zr_rt::Shared<Counter> = crate::zr_rt::Shared::new(raw, &["n"]);
    let auto: crate::zr_rt::Shared<Counter> = (raw).clone();
    let key: crate::zr_rt::Shared<Counter> = (auto).clone();
    let task: crate::zr_rt::Task<()> = {
        let mut __zr_task_key_14 = (key).clone();
        let mut __zr_task_arg_15 = 3;
        ::std::mem::drop(key);
        crate::zr_rt::spawn_fn(move || {
            let mut __zr_access_34 = unsafe { (__zr_task_key_14).project("", |p| p, "__zr_task_key_14") };
            let __zr_borrow_35 = &mut *__zr_access_34;
            (*__zr_borrow_35).add(__zr_task_arg_15)
        })
    };
    (task).wait().await;
    println!("{}", {
        let mut __zr_access_36 = unsafe { (auto).project("", |p| p, "auto") };
        let __zr_borrow_37 = &mut *__zr_access_36;
        (*__zr_borrow_37).get()
    });
}
