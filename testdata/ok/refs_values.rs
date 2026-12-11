#![forbid(unsafe_code)]
// Generado por zer desde refs_values.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

#[derive(Clone, Debug)]
struct ZrError { msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}
impl crate::zr_rt::SharedValue for crate::ZrError { type Storage = crate::zr_rt::Leaf<Self>; }

mod zr_rt {
    pub(super) struct Failure { pub message: ::std::string::String }
    pub(super) fn fail(message: &str) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string() })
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
    // Each leaf owns its value behind a mutex. Aggregate guards move the values
    // out while all descendant mutexes are held, then restore them before unlocking.
    pub(crate) trait SharedValue: Sized { type Storage: Storage<Value = Self>; }
    pub(crate) trait Storage: Sized {
        type Value;
        type Held<'a>: Held<Value = Self::Value> where Self: 'a;
        fn new(value: Self::Value) -> Self;
        fn into_value(self) -> Self::Value;
        fn lock(&self, name: &'static str) -> Self::Held<'_>;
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
        pub(crate) fn new(value: T) -> Self { Self { inner: ::std::sync::Arc::new(SharedInner { storage: Some(T::Storage::new(value)) }) } }
    }
    pub(crate) struct Leaf<T> { value: ::std::sync::Mutex<Option<T>>, #[cfg(debug_assertions)] id: usize }
    pub(crate) struct PieceGuard<'a, T> { held: ::std::sync::MutexGuard<'a, Option<T>>, #[cfg(debug_assertions)] id: usize }
    impl<T> Storage for Leaf<T> {
        type Value = T;
        type Held<'a> = PieceGuard<'a, T> where T: 'a;
        fn new(value: T) -> Self { Self { value: ::std::sync::Mutex::new(Some(value)), #[cfg(debug_assertions)] id: NEXT_PIECE.fetch_add(1, ::std::sync::atomic::Ordering::Relaxed) } }
        fn into_value(self) -> T { self.value.into_inner().unwrap_or_else(|e| e.into_inner()).unwrap() }
        fn lock(&self, name: &'static str) -> Self::Held<'_> {
            #[cfg(debug_assertions)] before_piece(self.id, name);
            let held = self.value.lock().unwrap_or_else(|e| e.into_inner());
            #[cfg(debug_assertions)] acquired_piece(self.id, name);
            PieceGuard { held, #[cfg(debug_assertions)] id: self.id }
        }
    }
    impl<T> Held for PieceGuard<'_, T> {
        type Value = T;
        fn take(&mut self) -> T { self.held.take().unwrap() }
        fn put(&mut self, value: T) { *self.held = Some(value); }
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
    #[cfg(debug_assertions)]
    impl<T> Drop for PieceGuard<'_, T> {
        fn drop(&mut self) { graph().lock().unwrap_or_else(|e| e.into_inner()).owners.remove(&self.id); }
    }
    macro_rules! shared_leaf { ($($t:ty),*) => { $(impl SharedValue for $t { type Storage = Leaf<Self>; })* }; }
    shared_leaf!((), bool, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64, char, ::std::string::String);
    impl<T> SharedValue for Vec<T> { type Storage = Leaf<Self>; }
    impl<T> SharedValue for Option<T> { type Storage = Leaf<Self>; }
    impl<T: ?Sized> SharedValue for Box<T> { type Storage = Leaf<Self>; }
    impl<T: ?Sized> SharedValue for ::std::rc::Rc<T> { type Storage = Leaf<Self>; }
    impl<T: ?Sized> SharedValue for ::std::sync::Arc<T> { type Storage = Leaf<Self>; }
    impl<T: SharedValue> SharedValue for Shared<T> { type Storage = Leaf<Self>; }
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
        while let Some(&(owner, _)) = g.owners.get(&next) {
            if owner == me {
                let mut chain = format!("deadlock: tarea {} espera candado {} ({})", me, id, name);
                let mut lock = id;
                while let Some(&(task, held_name)) = g.owners.get(&lock) {
                    chain.push_str(&format!("; candado {} ({}) pertenece a tarea {}", lock, held_name, task));
                    if task == me { break; }
                    match g.waits.get(&task) {
                        Some(&(waiting, waiting_name)) => { lock = waiting; chain.push_str(&format!(" que espera candado {} ({})", lock, waiting_name)); }
                        None => break,
                    }
                }
                g.waits.remove(&me); drop(g); panic!("{}", chain);
            }
            match g.waits.get(&owner) { Some(&(lock, _)) => next = lock, None => break }
        }
    }
    #[cfg(debug_assertions)]
    fn acquired_piece(id: usize, name: &'static str) {
        let me = shared_task_id();
        let mut g = graph().lock().unwrap_or_else(|e| e.into_inner());
        g.waits.remove(&me);
        g.owners.insert(id, (me, name));
    }
    impl<T, E> SharedValue for ::std::result::Result<T, E> { type Storage = Leaf<Self>; }
    impl<T> SharedValue for Task<T> { type Storage = Leaf<Self>; }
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
        async fn poll_result(&self, extract: fn(&mut Option<T>) -> Option<T>) -> Result<T, super::ZrError> {
            ::std::future::poll_fn(|cx| {
                let mut s = self.state.lock().unwrap();
                s.observed = true;
                match &mut s.value {
                    Some(Ok(value)) => Poll::Ready(extract(value).ok_or_else(|| super::ZrError {
                        msg: "el resultado de la tarea ya fue retirado".to_owned(),
                    })),
                    Some(Err(error)) => Poll::Ready(Err(super::ZrError { msg: error.clone() })),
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
    pub(super) fn all<T: 'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<Vec<T>> {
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
            if let Some((_, error)) = failure { fail(&error); }
            let mut values = Vec::with_capacity(tasks.len());
            for task in tasks { values.push(task.poll_result(extract).await.unwrap_or_else(|error| fail(&error.msg))); }
            values
        })
    }
    pub(super) fn allSettled<T: 'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<Vec<Result<T, super::ZrError>>> {
        for task in &tasks { task.state.lock().unwrap().observed = true; }
        spawn(move || async move {
            let mut values = Vec::with_capacity(tasks.len());
            for task in tasks { values.push(task.poll_result(extract).await); }
            values
        })
    }
    pub(super) fn race<T: 'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<T> {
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
            tasks.into_iter().nth(winner).unwrap().poll_result(extract).await.unwrap_or_else(|error| fail(&error.msg))
        })
    }
    pub(super) fn any<T: 'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<T> {
        for task in &tasks { task.state.lock().unwrap().observed = true; }
        spawn(move || async move {
            let winner = ::std::future::poll_fn(|cx| {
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
            }).await;
            match winner {
                Ok(index) => tasks.into_iter().nth(index).unwrap().poll_result(extract).await.unwrap_or_else(|error| fail(&error.msg)),
                Err(error) => fail(&error),
            }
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
pub(crate) struct __zr_pieces_0 {
    pub(crate) n: <i32 as crate::zr_rt::SharedValue>::Storage,
}
pub(crate) struct __zr_held_1<'a> {
    n: <<i32 as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::Held<'a>,
}
impl crate::zr_rt::SharedValue for Counter { type Storage = __zr_pieces_0; }
impl crate::zr_rt::Storage for __zr_pieces_0 {
    type Value = Counter;
    type Held<'a> = __zr_held_1<'a> where Self: 'a;
    fn new(mut value: Self::Value) -> Self {
        let Counter { n } = value;
        Self {
            n: crate::zr_rt::Storage::new(n),
        }
    }
    fn into_value(self) -> Self::Value {
        Counter { n: crate::zr_rt::Storage::into_value(self.n) }
    }
    fn lock(&self, name: &'static str) -> Self::Held<'_> {
        __zr_held_1 {
            n: crate::zr_rt::Storage::lock(&self.n, name),
        }
    }
}
impl<'a> crate::zr_rt::Held for __zr_held_1<'a> {
    type Value = Counter;
    fn take(&mut self) -> Self::Value {
        Counter { n: crate::zr_rt::Held::take(&mut self.n) }
    }
    fn put(&mut self, mut value: Self::Value) {
        let Counter { n } = value;
        crate::zr_rt::Held::put(&mut self.n, n);
    }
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
pub(crate) struct __zr_pieces_4 {
    pub(crate) a: <Counter as crate::zr_rt::SharedValue>::Storage,
    pub(crate) b: <Counter as crate::zr_rt::SharedValue>::Storage,
}
pub(crate) struct __zr_held_5<'a> {
    a: <<Counter as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::Held<'a>,
    b: <<Counter as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::Held<'a>,
}
impl crate::zr_rt::SharedValue for Pair { type Storage = __zr_pieces_4; }
impl crate::zr_rt::Storage for __zr_pieces_4 {
    type Value = Pair;
    type Held<'a> = __zr_held_5<'a> where Self: 'a;
    fn new(mut value: Self::Value) -> Self {
        let Pair { a, b } = value;
        Self {
            a: crate::zr_rt::Storage::new(a),
            b: crate::zr_rt::Storage::new(b),
        }
    }
    fn into_value(self) -> Self::Value {
        Pair { a: crate::zr_rt::Storage::into_value(self.a), b: crate::zr_rt::Storage::into_value(self.b) }
    }
    fn lock(&self, name: &'static str) -> Self::Held<'_> {
        __zr_held_5 {
            a: crate::zr_rt::Storage::lock(&self.a, name),
            b: crate::zr_rt::Storage::lock(&self.b, name),
        }
    }
}
impl<'a> crate::zr_rt::Held for __zr_held_5<'a> {
    type Value = Pair;
    fn take(&mut self) -> Self::Value {
        Pair { a: crate::zr_rt::Held::take(&mut self.a), b: crate::zr_rt::Held::take(&mut self.b) }
    }
    fn put(&mut self, mut value: Self::Value) {
        let Pair { a, b } = value;
        crate::zr_rt::Held::put(&mut self.a, a);
        crate::zr_rt::Held::put(&mut self.b, b);
    }
}

#[derive(Clone, Copy)]
struct Holder<T: ::std::clone::Clone + 'static + crate::zr_rt::SharedValue> {
    value: T,
    other: i32,
}
pub(crate) struct __zr_pieces_8<T: ::std::clone::Clone + 'static + crate::zr_rt::SharedValue> {
    pub(crate) value: <T as crate::zr_rt::SharedValue>::Storage,
    pub(crate) other: <i32 as crate::zr_rt::SharedValue>::Storage,
}
pub(crate) struct __zr_held_9<'a, T: ::std::clone::Clone + 'static + crate::zr_rt::SharedValue> {
    value: <<T as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::Held<'a>,
    other: <<i32 as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::Held<'a>,
}
impl<T: ::std::clone::Clone + 'static + crate::zr_rt::SharedValue> crate::zr_rt::SharedValue for Holder<T> { type Storage = __zr_pieces_8<T>; }
impl<T: ::std::clone::Clone + 'static + crate::zr_rt::SharedValue> crate::zr_rt::Storage for __zr_pieces_8<T> {
    type Value = Holder<T>;
    type Held<'a> = __zr_held_9<'a, T> where Self: 'a;
    fn new(mut value: Self::Value) -> Self {
        let Holder::<T> { value, other } = value;
        Self {
            value: crate::zr_rt::Storage::new(value),
            other: crate::zr_rt::Storage::new(other),
        }
    }
    fn into_value(self) -> Self::Value {
        Holder::<T> { value: crate::zr_rt::Storage::into_value(self.value), other: crate::zr_rt::Storage::into_value(self.other) }
    }
    fn lock(&self, name: &'static str) -> Self::Held<'_> {
        __zr_held_9 {
            value: crate::zr_rt::Storage::lock(&self.value, name),
            other: crate::zr_rt::Storage::lock(&self.other, name),
        }
    }
}
impl<'a, T: ::std::clone::Clone + 'static + crate::zr_rt::SharedValue> crate::zr_rt::Held for __zr_held_9<'a, T> {
    type Value = Holder<T>;
    fn take(&mut self) -> Self::Value {
        Holder::<T> { value: crate::zr_rt::Held::take(&mut self.value), other: crate::zr_rt::Held::take(&mut self.other) }
    }
    fn put(&mut self, mut value: Self::Value) {
        let Holder::<T> { value, other } = value;
        crate::zr_rt::Held::put(&mut self.value, value);
        crate::zr_rt::Held::put(&mut self.other, other);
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

fn advance<T: ::std::clone::Clone + 'static + crate::zr_rt::SharedValue>(r: &crate::zr_rt::Shared<Holder<T>>) {
    {
        let __zr_key_13 = (r).clone();
        let mut __zr_lock_12 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_key_13).inner).other, "__zr_key_13.other"));
        let __zr_locked_14 = &mut *__zr_lock_12;
        {
            (*__zr_locked_14) += 1;
        }
    };
}

fn change(a: &mut Counter, b: &mut Counter) {
    a.add(2);
    b.add(3);
}

fn increment(c: crate::zr_rt::Shared<Counter>) {
    {
        let __zr_key_16 = (c).clone();
        let mut __zr_lock_15 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_key_16).inner), "__zr_key_16"));
        let __zr_locked_17 = &mut *__zr_lock_15;
        {
            (*__zr_locked_17).add(1);
        }
    };
}

fn read(c: &crate::zr_rt::Shared<Counter>) -> i32 {
    return {
        let __zr_access_key_18 = (c).clone();
        let mut __zr_access_19 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_access_key_18).inner).n, "__zr_access_key_18.n"));
        let __zr_borrow_20 = &mut *__zr_access_19;
        let __zr_read_21 = ((*__zr_borrow_20)).clone();
        __zr_read_21
    };
}

fn answer() -> i32 {
    let x: crate::zr_rt::Shared<Counter> = crate::zr_rt::Shared::new(Counter { n: 5 });
    {
        let __zr_key_23 = (x).clone();
        let mut __zr_lock_22 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_key_23).inner), "__zr_key_23"));
        let __zr_locked_24 = &mut *__zr_lock_22;
        {
            return ((*__zr_locked_24).n).clone();
        }
    };
    return 0;
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let n: i32 = 1;
    let n: crate::zr_rt::Shared<i32> = crate::zr_rt::Shared::new(n);
    let shared: crate::zr_rt::Shared<i32> = (n).clone();
    {
        let __zr_key_26 = (shared).clone();
        let mut __zr_lock_25 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_key_26).inner), "__zr_key_26"));
        let __zr_locked_27 = &mut *__zr_lock_25;
        {
            (*__zr_locked_27) += 1;
        }
    };
    println!("{}", { let __zr_read_key_28 = (n).clone(); let guard = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_read_key_28).inner), "__zr_read_key_28")); let value = (*guard).clone(); value });
    println!("{}", { let __zr_read_key_29 = (shared).clone(); let guard = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_read_key_29).inner), "__zr_read_key_29")); let value = (*guard).clone(); value });
    println!("{}", { let __zr_read_key_30 = (shared).clone(); let guard = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_read_key_30).inner), "__zr_read_key_30")); let value = (*guard).clone(); value } + { let __zr_read_key_31 = (shared).clone(); let guard = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_read_key_31).inner), "__zr_read_key_31")); let value = (*guard).clone(); value });
    let storage: crate::zr_rt::Shared<Counter> = crate::zr_rt::Shared::new(Counter { n: 1 });
    let team: Team = Team { name: String::from("a"), store: (storage).clone() };
    let copy: Team = team.clone();
    {
        let __zr_key_33 = (copy.store).clone();
        let mut __zr_lock_32 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_key_33).inner), "__zr_key_33"));
        let __zr_locked_34 = &mut *__zr_lock_32;
        {
            (*__zr_locked_34).add(4);
        }
    };
    println!("{}", {
        let mut __zr_access_35 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(storage).inner), "storage"));
        let __zr_borrow_36 = &mut *__zr_access_35;
        (*__zr_borrow_36).get()
    } + {
        let mut __zr_access_37 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(storage).inner), "storage"));
        let __zr_borrow_38 = &mut *__zr_access_37;
        (*__zr_borrow_38).get()
    });
    let pair: crate::zr_rt::Shared<Pair> = crate::zr_rt::Shared::new(Pair { a: Counter { n: 0 }, b: Counter { n: 0 } });
    {
        let __zr_key_40 = (pair).clone();
        let mut __zr_lock_39 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_key_40).inner), "__zr_key_40"));
        let __zr_locked_41 = &mut *__zr_lock_39;
        {
            change(&mut (*__zr_locked_41).a, &mut (*__zr_locked_41).b);
        }
    };
    println!("{}", { let __zr_read_key_42 = (pair).clone(); let guard = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_read_key_42).inner).a.n, "__zr_read_key_42.a.n")); let value = (*guard).clone(); value } + { let __zr_read_key_43 = (pair).clone(); let guard = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_read_key_43).inner).b.n, "__zr_read_key_43.b.n")); let value = (*guard).clone(); value });
    println!("{}", answer());
    let task: crate::zr_rt::Task<()> = {
        let mut __zr_task_arg_13 = (storage).clone();
        crate::zr_rt::thread_fn(move || increment(__zr_task_arg_13))
    };
    let _ = (task).wait().await;
    println!("{}", read(&storage));
    let raw: crate::zr_rt::Shared<Counter> = crate::zr_rt::Shared::new(Counter { n: 3 });
    let auto: crate::zr_rt::Shared<Counter> = (raw).clone();
    {
        let mut __zr_access_44 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(auto).inner), "auto"));
        let __zr_borrow_45 = &mut *__zr_access_44;
        (*__zr_borrow_45).add(1)
    };
    println!("{}", read(&auto));
    let generic: crate::zr_rt::Shared<Holder<Pair>> = crate::zr_rt::Shared::new(Holder::<Pair> { value: Pair { a: Counter { n: 0 }, b: Counter { n: 0 } }, other: 0 });
    advance::<Pair>(&generic);
    println!("{}", { let __zr_read_key_46 = (generic).clone(); let guard = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_read_key_46).inner).other, "__zr_read_key_46.other")); let value = (*guard).clone(); value });
}
