// Generado por zer desde refs_values.zr. No editar.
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
struct Team {
    name: String,
    store: crate::zr_rt::Shared<Counter>,
}

#[derive(Clone)]
struct Pair {
    a: Counter,
    b: Counter,
}

#[derive(Clone, Copy)]
struct Holder<T: ::std::clone::Clone + 'static> {
    value: T,
    other: i32,
}

impl Counter {
    fn add(&mut self, n: i32) {
        self.n += n;
    }

    fn get(&self) -> i32 {
        return self.n;
    }
}

fn advance<T: ::std::clone::Clone + 'static>(r: &crate::zr_rt::Shared<Holder<T>>) {
    {
        let __zr_key_1 = (r).clone();
        let mut __zr_lock_0 = unsafe { (__zr_key_1).project("other", |p| ::std::ptr::addr_of_mut!((*p).other), "__zr_key_1.other") };
        let __zr_locked_2 = &mut *__zr_lock_0;
        {
            (*__zr_locked_2) += 1;
        }
    };
}

fn change(a: &mut Counter, b: &mut Counter) {
    a.add(2);
    b.add(3);
}

fn increment(c: crate::zr_rt::Shared<Counter>) {
    {
        let __zr_key_4 = (c).clone();
        let mut __zr_lock_3 = unsafe { (__zr_key_4).project("", |p| p, "__zr_key_4") };
        let __zr_locked_5 = &mut *__zr_lock_3;
        {
            (*__zr_locked_5).add(1);
        }
    };
}

fn read(c: &crate::zr_rt::Shared<Counter>) -> i32 {
    return {
        let __zr_access_key_6 = (c).clone();
        let mut __zr_access_7 = unsafe { (__zr_access_key_6).project("n", |p| ::std::ptr::addr_of_mut!((*p).n), "__zr_access_key_6.n") };
        let __zr_borrow_8 = &mut *__zr_access_7;
        let __zr_read_9 = ((*__zr_borrow_8)).clone();
        __zr_read_9
    };
}

fn answer() -> i32 {
    let x: crate::zr_rt::Shared<Counter> = crate::zr_rt::Shared::new(Counter { n: 5 }, &["n"]);
    {
        let __zr_key_11 = (x).clone();
        let mut __zr_lock_10 = unsafe { (__zr_key_11).project("", |p| p, "__zr_key_11") };
        let __zr_locked_12 = &mut *__zr_lock_10;
        {
            return ((*__zr_locked_12).n).clone();
        }
    };
    return 0;
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let n: i32 = 1;
    let n: crate::zr_rt::Shared<i32> = crate::zr_rt::Shared::new(n, &[""]);
    let shared: crate::zr_rt::Shared<i32> = (n).clone();
    {
        let __zr_key_14 = (shared).clone();
        let mut __zr_lock_13 = unsafe { (__zr_key_14).project("", |p| p, "__zr_key_14") };
        let __zr_locked_15 = &mut *__zr_lock_13;
        {
            (*__zr_locked_15) += 1;
        }
    };
    println!("{}", { let __zr_read_key_16 = (n).clone(); let guard = unsafe { (__zr_read_key_16).project("", |p| p, "__zr_read_key_16") }; let value = (*guard).clone(); value });
    println!("{}", { let __zr_read_key_17 = (shared).clone(); let guard = unsafe { (__zr_read_key_17).project("", |p| p, "__zr_read_key_17") }; let value = (*guard).clone(); value });
    println!("{}", { let __zr_read_key_18 = (shared).clone(); let guard = unsafe { (__zr_read_key_18).project("", |p| p, "__zr_read_key_18") }; let value = (*guard).clone(); value } + { let __zr_read_key_19 = (shared).clone(); let guard = unsafe { (__zr_read_key_19).project("", |p| p, "__zr_read_key_19") }; let value = (*guard).clone(); value });
    let storage: crate::zr_rt::Shared<Counter> = crate::zr_rt::Shared::new(Counter { n: 1 }, &["n"]);
    let team: Team = Team { name: String::from("a"), store: (storage).clone() };
    let copy: Team = team.clone();
    {
        let __zr_key_21 = (copy.store).clone();
        let mut __zr_lock_20 = unsafe { (__zr_key_21).project("", |p| p, "__zr_key_21") };
        let __zr_locked_22 = &mut *__zr_lock_20;
        {
            (*__zr_locked_22).add(4);
        }
    };
    println!("{}", {
        let mut __zr_access_23 = unsafe { (storage).project("", |p| p, "storage") };
        let __zr_borrow_24 = &mut *__zr_access_23;
        (*__zr_borrow_24).get()
    } + {
        let mut __zr_access_25 = unsafe { (storage).project("", |p| p, "storage") };
        let __zr_borrow_26 = &mut *__zr_access_25;
        (*__zr_borrow_26).get()
    });
    let pair: crate::zr_rt::Shared<Pair> = crate::zr_rt::Shared::new(Pair { a: Counter { n: 0 }, b: Counter { n: 0 } }, &["a.n", "b.n"]);
    {
        let __zr_key_28 = (pair).clone();
        let mut __zr_lock_27 = unsafe { (__zr_key_28).project("", |p| p, "__zr_key_28") };
        let __zr_locked_29 = &mut *__zr_lock_27;
        {
            change(&mut (*__zr_locked_29).a, &mut (*__zr_locked_29).b);
        }
    };
    println!("{}", { let __zr_read_key_30 = (pair).clone(); let guard = unsafe { (__zr_read_key_30).project("a.n", |p| ::std::ptr::addr_of_mut!((*p).a.n), "__zr_read_key_30.a.n") }; let value = (*guard).clone(); value } + { let __zr_read_key_31 = (pair).clone(); let guard = unsafe { (__zr_read_key_31).project("b.n", |p| ::std::ptr::addr_of_mut!((*p).b.n), "__zr_read_key_31.b.n") }; let value = (*guard).clone(); value });
    println!("{}", answer());
    let task: crate::zr_rt::Task<()> = {
        let mut __zr_task_arg_13 = (storage).clone();
        crate::zr_rt::thread_fn(move || increment(__zr_task_arg_13))
    };
    (task).wait().await;
    println!("{}", read(&storage));
    let raw: crate::zr_rt::Shared<Counter> = crate::zr_rt::Shared::new(Counter { n: 3 }, &["n"]);
    let auto: crate::zr_rt::Shared<Counter> = (raw).clone();
    {
        let mut __zr_access_32 = unsafe { (auto).project("", |p| p, "auto") };
        let __zr_borrow_33 = &mut *__zr_access_32;
        (*__zr_borrow_33).add(1)
    };
    println!("{}", read(&auto));
    let generic: crate::zr_rt::Shared<Holder<Pair>> = crate::zr_rt::Shared::new(Holder::<Pair> { value: Pair { a: Counter { n: 0 }, b: Counter { n: 0 } }, other: 0 }, &["value.a.n", "value.b.n", "other"]);
    advance::<Pair>(&generic);
    println!("{}", { let __zr_read_key_34 = (generic).clone(); let guard = unsafe { (__zr_read_key_34).project("other", |p| ::std::ptr::addr_of_mut!((*p).other), "__zr_read_key_34.other") }; let value = (*guard).clone(); value });
}
