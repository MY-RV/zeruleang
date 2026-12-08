// Generado por zer desde refs_access.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, unused_unsafe, arithmetic_overflow, unconditional_panic)]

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
    pub(super) struct Defers<'a>(pub ::std::vec::Vec<::std::boxed::Box<dyn FnOnce() + 'a>>);
    impl Drop for Defers<'_> {
        fn drop(&mut self) {
            let unwinding = ::std::thread::panicking();
            let mut failure = None;
            while let Some(action) = self.0.pop() {
                if let Err(error) = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(action)) {
                    failure = Some(error);
                }
            }
            if !unwinding { if let Some(error) = failure { ::std::panic::resume_unwind(error); } }
        }
    }
}

#[derive(Clone)]
struct State {
    n: i32,
    items: Vec<i32>,
}

#[derive(Clone)]
struct Lease {
    id: i32,
}

#[derive(Clone)]
struct Leases {
    items: Vec<Lease>,
}

#[derive(Clone, Copy)]
struct Counter {
    n: i32,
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
    fn drop(&mut self) { self.__zr_dispose(); }
}

fn inspect(items: &[Lease]) {
    println!("{}", ((items).len() as i32));
}

fn echo(n: i32) -> i32 {
    return n;
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let mut __zr_tmp_0: crate::zr_rt::Shared<Counter>;
    let r: crate::zr_rt::Shared<State> = crate::zr_rt::Shared::new(State { n: 2, items: vec![3] }, &["n", "items"]);
    {
        let __zr_access_key_1 = (r).clone();
        let mut __zr_access_2 = unsafe { (__zr_access_key_1).project("n", |p| ::std::ptr::addr_of_mut!((*p).n), "__zr_access_key_1.n") };
        let __zr_borrow_3 = &mut *__zr_access_2;
        (*__zr_borrow_3) += ((*__zr_borrow_3)).clone();
    }
    {
        let __zr_access_key_4 = (r).clone();
        let mut __zr_access_5 = unsafe { (__zr_access_key_4).project("items", |p| ::std::ptr::addr_of_mut!((*p).items), "__zr_access_key_4.items") };
        let __zr_borrow_6 = &mut *__zr_access_5;
        {
            let __zr_tmp_8 = (0) as usize;
            let _ = &(((*__zr_borrow_6))[__zr_tmp_8]);
            let __zr_tmp_7 = ((*__zr_borrow_6))[(0) as usize];
            ((*__zr_borrow_6))[__zr_tmp_8] += __zr_tmp_7;
        }
    }
    println!("{} {}", { let __zr_read_key_9 = (r).clone(); let guard = unsafe { (__zr_read_key_9).project("n", |p| ::std::ptr::addr_of_mut!((*p).n), "__zr_read_key_9.n") }; let value = (*guard).clone(); value }, {
        let __zr_access_key_10 = (r).clone();
        let mut __zr_access_11 = unsafe { (__zr_access_key_10).project("items", |p| ::std::ptr::addr_of_mut!((*p).items), "__zr_access_key_10.items") };
        let __zr_borrow_12 = &mut *__zr_access_11;
        let __zr_read_13 = ((*__zr_borrow_12))[(0) as usize];
        __zr_read_13
    } + {
        let __zr_access_key_14 = (r).clone();
        let mut __zr_access_15 = unsafe { (__zr_access_key_14).project("items", |p| ::std::ptr::addr_of_mut!((*p).items), "__zr_access_key_14.items") };
        let __zr_borrow_16 = &mut *__zr_access_15;
        let __zr_read_17 = ((*__zr_borrow_16))[(0) as usize];
        __zr_read_17
    });
    let t: crate::zr_rt::Task<i32> = {
        let mut __zr_task_arg_4 = {
            let __zr_access_key_18 = (r).clone();
            let mut __zr_access_19 = unsafe { (__zr_access_key_18).project("n", |p| ::std::ptr::addr_of_mut!((*p).n), "__zr_access_key_18.n") };
            let __zr_borrow_20 = &mut *__zr_access_19;
            let __zr_read_21 = ((*__zr_borrow_20)).clone();
            __zr_read_21
        };
        crate::zr_rt::spawn_fn(move || echo(__zr_task_arg_4))
    };
    {
        let __zr_access_key_22 = (r).clone();
        let mut __zr_access_23 = unsafe { (__zr_access_key_22).project("n", |p| ::std::ptr::addr_of_mut!((*p).n), "__zr_access_key_22.n") };
        let __zr_borrow_24 = &mut *__zr_access_23;
        (*__zr_borrow_24) = 9;
    }
    println!("{}", (t).result().await);
    println!("{}", { let __zr_read_key_25 = (r).clone(); let guard = unsafe { (__zr_read_key_25).project("n", |p| ::std::ptr::addr_of_mut!((*p).n), "__zr_read_key_25.n") }; let value = (*guard).clone(); value });
    __zr_tmp_0 = crate::zr_rt::Shared::new(Counter { n: 0 }, &["n"]);
    {
        let __zr_key_27 = (__zr_tmp_0).clone();
        let mut __zr_lock_26 = unsafe { (__zr_key_27).project("", |p| p, "__zr_key_27") };
        let __zr_locked_28 = &mut *__zr_lock_26;
        {
            let mut __zr_tmp_29 = crate::zr_rt::Defers(::std::vec::Vec::new());
            let __zr_defer_lock_30 = &raw mut *__zr_locked_28;
            let __zr_tmp_31 = (__zr_tmp_0).clone();
            __zr_tmp_29.0.push(::std::boxed::Box::new(move || unsafe {
                (*__zr_defer_lock_30).add(2);
            }));
            (*__zr_locked_28).add(1);
        }
    };
    println!("{}", {
        let mut __zr_access_32 = unsafe { (__zr_tmp_0).project("", |p| p, "c") };
        let __zr_borrow_33 = &mut *__zr_access_32;
        (*__zr_borrow_33).get()
    });
    '__zr_blk_34: for i in 0..4 {
        {
            let __zr_key_36 = (__zr_tmp_0).clone();
            let mut __zr_lock_35 = unsafe { (__zr_key_36).project("", |p| p, "__zr_key_36") };
            let __zr_locked_37 = &mut *__zr_lock_35;
            {
                (*__zr_locked_37).add(1);
                if i == 1 {
                    break '__zr_blk_34;
                }
            }
        };
    }
    {
        let __zr_key_39 = (__zr_tmp_0).clone();
        let mut __zr_lock_38 = unsafe { (__zr_key_39).project("", |p| p, "__zr_key_39") };
        let __zr_locked_40 = &mut *__zr_lock_38;
        {
            (*__zr_locked_40).add(10);
        }
    };
    println!("{}", {
        let mut __zr_access_41 = unsafe { (__zr_tmp_0).project("", |p| p, "c") };
        let __zr_borrow_42 = &mut *__zr_access_41;
        (*__zr_borrow_42).get()
    });
    {
        let __zr_key_44 = (__zr_tmp_0).clone();
        let mut __zr_lock_43 = unsafe { (__zr_key_44).project("", |p| p, "__zr_key_44") };
        let __zr_locked_45 = &mut *__zr_lock_43;
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                (*__zr_locked_45).add(1);
                crate::zr_rt::fail(&("fallo").to_string(), None);
            })) {
                Ok(__zr_tmp_47) => {
                    __zr_tmp_47
                },
                Err(__zr_tmp_48) => {
                    let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_48.as_ref()) };
                    println!("{}", e);
                },
            }
        }
    };
    {
        let __zr_key_50 = (__zr_tmp_0).clone();
        let mut __zr_lock_49 = unsafe { (__zr_key_50).project("", |p| p, "__zr_key_50") };
        let __zr_locked_51 = &mut *__zr_lock_49;
        {
            (*__zr_locked_51).add(2);
        }
    };
    println!("{}", {
        let mut __zr_access_52 = unsafe { (__zr_tmp_0).project("", |p| p, "c") };
        let __zr_borrow_53 = &mut *__zr_access_52;
        (*__zr_borrow_53).get()
    });
    let leases: crate::zr_rt::Shared<Leases> = crate::zr_rt::Shared::new(Leases { items: vec![Lease { id: 1 }] }, &["items"]);
    println!("{}", {
        let __zr_access_key_54 = (leases).clone();
        let mut __zr_access_55 = unsafe { (__zr_access_key_54).project("items", |p| ::std::ptr::addr_of_mut!((*p).items), "__zr_access_key_54.items") };
        let __zr_borrow_56 = &mut *__zr_access_55;
        let __zr_read_57 = (((*__zr_borrow_56)).len() as i32);
        __zr_read_57
    });
    println!("{}", {
        let __zr_access_key_58 = (leases).clone();
        let mut __zr_access_59 = unsafe { (__zr_access_key_58).project("items", |p| ::std::ptr::addr_of_mut!((*p).items), "__zr_access_key_58.items") };
        let __zr_borrow_60 = &mut *__zr_access_59;
        let __zr_read_61 = ((*__zr_borrow_60))[(0) as usize].id;
        __zr_read_61
    } + {
        let __zr_access_key_62 = (leases).clone();
        let mut __zr_access_63 = unsafe { (__zr_access_key_62).project("items", |p| ::std::ptr::addr_of_mut!((*p).items), "__zr_access_key_62.items") };
        let __zr_borrow_64 = &mut *__zr_access_63;
        let __zr_read_65 = ((*__zr_borrow_64))[(0) as usize].id;
        __zr_read_65
    });
    {
        let mut __zr_access_66 = unsafe { (leases).project("items", |p| ::std::ptr::addr_of_mut!((*p).items), "leases.items") };
        let __zr_borrow_67 = &mut *__zr_access_66;
        inspect(&(*__zr_borrow_67))
    };
    {
        '__zr_blk_68: {
            let copied: Vec<Lease> = {
                let __zr_access_key_69 = (leases).clone();
                let mut __zr_access_70 = unsafe { (__zr_access_key_69).project("items", |p| ::std::ptr::addr_of_mut!((*p).items), "__zr_access_key_69.items") };
                let __zr_borrow_71 = &mut *__zr_access_70;
                let __zr_read_72 = ((*__zr_borrow_71)).clone();
                __zr_read_72
            };
            println!("{}", ((copied).len() as i32));
        }
    };
    println!("read done");
    let numbers: crate::zr_rt::Shared<Vec<i32>> = crate::zr_rt::Shared::new(vec![1], &[""]);
    {
        let __zr_key_74 = (numbers).clone();
        let mut __zr_lock_73 = unsafe { (__zr_key_74).project("", |p| p, "__zr_key_74") };
        let __zr_locked_75 = &mut *__zr_lock_73;
        {
            { let __zr_tmp_76 = 2; ((*__zr_locked_75)).push(__zr_tmp_76); };
            {
                let __zr_tmp_78 = (0) as usize;
                let _ = &(((*__zr_locked_75))[__zr_tmp_78]);
                let __zr_tmp_77 = 3;
                ((*__zr_locked_75))[__zr_tmp_78] += __zr_tmp_77;
            }
        }
    };
    println!("{}", {
        let __zr_access_key_79 = (numbers).clone();
        let mut __zr_access_80 = unsafe { (__zr_access_key_79).project("", |p| p, "__zr_access_key_79") };
        let __zr_borrow_81 = &mut *__zr_access_80;
        let __zr_read_82 = (((*__zr_borrow_81)).len() as i32);
        __zr_read_82
    });
    println!("{}", {
        let __zr_access_key_83 = (numbers).clone();
        let mut __zr_access_84 = unsafe { (__zr_access_key_83).project("", |p| p, "__zr_access_key_83") };
        let __zr_borrow_85 = &mut *__zr_access_84;
        let __zr_read_86 = ((*__zr_borrow_85))[(0) as usize];
        __zr_read_86
    } + {
        let __zr_access_key_87 = (numbers).clone();
        let mut __zr_access_88 = unsafe { (__zr_access_key_87).project("", |p| p, "__zr_access_key_87") };
        let __zr_borrow_89 = &mut *__zr_access_88;
        let __zr_read_90 = ((*__zr_borrow_89))[(1) as usize];
        __zr_read_90
    });
    let taskKey: crate::zr_rt::Shared<Lease> = crate::zr_rt::Shared::new(Lease { id: 7 }, &["id"]);
    let work: crate::zr_rt::Task<()> = {
        let mut __zr_capture_91 = (taskKey).clone();
        ::std::mem::drop(taskKey);
        crate::zr_rt::thread(move || async move {
            '__zr_blk_92: {
                println!("{}", { let __zr_read_key_93 = (__zr_capture_91).clone(); let guard = unsafe { (__zr_read_key_93).project("id", |p| ::std::ptr::addr_of_mut!((*p).id), "__zr_read_key_93.id") }; let value = (*guard).clone(); value });
                println!("task");
            }
        })
    };
    (work).wait().await;
    println!("task done");
    let callKey: crate::zr_rt::Shared<Lease> = crate::zr_rt::Shared::new(Lease { id: 8 }, &["id"]);
    let call: crate::zr_rt::Task<i32> = {
        let mut __zr_task_key_19 = (callKey).clone();
        ::std::mem::drop(callKey);
        crate::zr_rt::thread_fn(move || {
            let mut __zr_access_94 = unsafe { (__zr_task_key_19).project("", |p| p, "__zr_task_key_19") };
            let __zr_borrow_95 = &mut *__zr_access_94;
            (*__zr_borrow_95).get()
        })
    };
    println!("{}", (call).result().await);
}
