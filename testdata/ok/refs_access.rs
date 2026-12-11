#![forbid(unsafe_code)]
// Generado por zer desde refs_access.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

#[derive(Clone, Debug)]
struct ZrError { msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}
impl crate::zr_rt::SharedValue for crate::ZrError { type Storage = crate::zr_rt::Leaf<Self>; }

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
    pub(super) fn any<T: 'static>(tasks: Vec<Task<T>>) -> Task<T> {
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
                Ok(index) => tasks.into_iter().nth(index).unwrap().result().await,
                Err(error) => fail(&error, None),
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
    fn new(mut value: Self::Value) -> Self {
        let State { n, items } = value;
        Self {
            n: crate::zr_rt::Storage::new(n),
            items: crate::zr_rt::Storage::new(items),
        }
    }
    fn into_value(self) -> Self::Value {
        State { n: crate::zr_rt::Storage::into_value(self.n), items: crate::zr_rt::Storage::into_value(self.items) }
    }
    fn lock(&self, name: &'static str) -> Self::Held<'_> {
        __zr_held_1 {
            n: crate::zr_rt::Storage::lock(&self.n, name),
            items: crate::zr_rt::Storage::lock(&self.items, name),
        }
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
    fn new(mut value: Self::Value) -> Self {
        let value = value.__zr_payload_7.take().unwrap();
        let __zr_fields_6 { id } = value;
        Self {
            id: crate::zr_rt::Storage::new(id),
        }
    }
    fn into_value(self) -> Self::Value {
        Lease { __zr_payload_7: ::std::option::Option::Some(__zr_fields_6 { id: crate::zr_rt::Storage::into_value(self.id) }) }
    }
    fn lock(&self, name: &'static str) -> Self::Held<'_> {
        __zr_held_5 {
            id: crate::zr_rt::Storage::lock(&self.id, name),
        }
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
    fn new(mut value: Self::Value) -> Self {
        let Leases { items } = value;
        Self {
            items: crate::zr_rt::Storage::new(items),
        }
    }
    fn into_value(self) -> Self::Value {
        Leases { items: crate::zr_rt::Storage::into_value(self.items) }
    }
    fn lock(&self, name: &'static str) -> Self::Held<'_> {
        __zr_held_9 {
            items: crate::zr_rt::Storage::lock(&self.items, name),
        }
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
        __zr_held_13 {
            n: crate::zr_rt::Storage::lock(&self.n, name),
        }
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
        let mut __zr_access_17 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_access_key_16).inner).n, "__zr_access_key_16.n"));
        let __zr_borrow_18 = &mut *__zr_access_17;
        (*__zr_borrow_18) += ((*__zr_borrow_18)).clone();
    }
    {
        let __zr_access_key_19 = (r).clone();
        let mut __zr_access_20 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_access_key_19).inner).items, "__zr_access_key_19.items"));
        let __zr_borrow_21 = &mut *__zr_access_20;
        {
            let __zr_tmp_23 = (0) as usize;
            let _ = &(((*__zr_borrow_21))[__zr_tmp_23]);
            let __zr_tmp_22 = ((*__zr_borrow_21))[(0) as usize];
            ((*__zr_borrow_21))[__zr_tmp_23] += __zr_tmp_22;
        }
    }
    println!("{} {}", { let __zr_read_key_24 = (r).clone(); let guard = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_read_key_24).inner).n, "__zr_read_key_24.n")); let value = (*guard).clone(); value }, {
        let __zr_access_key_25 = (r).clone();
        let mut __zr_access_26 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_access_key_25).inner).items, "__zr_access_key_25.items"));
        let __zr_borrow_27 = &mut *__zr_access_26;
        let __zr_read_28 = ((*__zr_borrow_27))[(0) as usize];
        __zr_read_28
    } + {
        let __zr_access_key_29 = (r).clone();
        let mut __zr_access_30 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_access_key_29).inner).items, "__zr_access_key_29.items"));
        let __zr_borrow_31 = &mut *__zr_access_30;
        let __zr_read_32 = ((*__zr_borrow_31))[(0) as usize];
        __zr_read_32
    });
    let t: crate::zr_rt::Task<i32> = {
        let mut __zr_task_arg_4 = {
            let __zr_access_key_33 = (r).clone();
            let mut __zr_access_34 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_access_key_33).inner).n, "__zr_access_key_33.n"));
            let __zr_borrow_35 = &mut *__zr_access_34;
            let __zr_read_36 = ((*__zr_borrow_35)).clone();
            __zr_read_36
        };
        crate::zr_rt::spawn_fn(move || echo(__zr_task_arg_4))
    };
    {
        let __zr_access_key_37 = (r).clone();
        let mut __zr_access_38 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_access_key_37).inner).n, "__zr_access_key_37.n"));
        let __zr_borrow_39 = &mut *__zr_access_38;
        (*__zr_borrow_39) = 9;
    }
    println!("{}", (t).result().await);
    println!("{}", { let __zr_read_key_40 = (r).clone(); let guard = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_read_key_40).inner).n, "__zr_read_key_40.n")); let value = (*guard).clone(); value });
    let c: crate::zr_rt::Shared<Counter> = crate::zr_rt::Shared::new(Counter { n: 0 });
    {
        let __zr_key_42 = (c).clone();
        let mut __zr_lock_41 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_key_42).inner), "__zr_key_42"));
        let __zr_locked_43 = &mut *__zr_lock_41;
        {
            let mut __zr_pending_47: ::std::option::Option<(crate::zr_rt::Shared<Counter>,)> = ::std::option::Option::None;
            let __zr_once_51 = crate::zr_rt::Once;
            let mut __zr_result_52 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                ::std::mem::drop(__zr_once_51);
                __zr_pending_47 = ::std::option::Option::Some(((c).clone(),));
                (*__zr_locked_43).add(1);
            }));
            let __zr_failed_53 = __zr_result_52.is_err();
            let mut __zr_cleanup_result_54: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
            if let ::std::option::Option::Some((mut __zr_deferred_44,)) = __zr_pending_47.take() {
                crate::zr_rt::cleanup(&mut __zr_cleanup_result_54, __zr_failed_53, || {
                    let mut __zr_deferred_44 = __zr_deferred_44;
                    (*__zr_locked_43).add(2);
                });
            }
            if let ::std::result::Result::Err(__zr_cleanup_failure_55) = __zr_cleanup_result_54 { __zr_result_52 = ::std::result::Result::Err(__zr_cleanup_failure_55); }
            match __zr_result_52 {
                Ok(__zr_tmp_49) => {
                    __zr_tmp_49
                },
                Err(__zr_tmp_50) => {
                    ::std::panic::resume_unwind(__zr_tmp_50)
                },
            }
        }
    };
    println!("{}", {
        let mut __zr_access_56 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(c).inner), "c"));
        let __zr_borrow_57 = &mut *__zr_access_56;
        (*__zr_borrow_57).get()
    });
    '__zr_blk_58: for i in 0..4 {
        {
            let __zr_key_60 = (c).clone();
            let mut __zr_lock_59 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_key_60).inner), "__zr_key_60"));
            let __zr_locked_61 = &mut *__zr_lock_59;
            {
                (*__zr_locked_61).add(1);
                if i == 1 {
                    break '__zr_blk_58;
                }
            }
        };
    }
    {
        let __zr_key_63 = (c).clone();
        let mut __zr_lock_62 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_key_63).inner), "__zr_key_63"));
        let __zr_locked_64 = &mut *__zr_lock_62;
        {
            (*__zr_locked_64).add(10);
        }
    };
    println!("{}", {
        let mut __zr_access_65 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(c).inner), "c"));
        let __zr_borrow_66 = &mut *__zr_access_65;
        (*__zr_borrow_66).get()
    });
    {
        let __zr_key_68 = (c).clone();
        let mut __zr_lock_67 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_key_68).inner), "__zr_key_68"));
        let __zr_locked_69 = &mut *__zr_lock_67;
        {
            match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                (*__zr_locked_69).add(1);
                crate::zr_rt::fail(&("fallo").to_string(), None);
            })) {
                Ok(__zr_tmp_71) => {
                    __zr_tmp_71
                },
                Err(__zr_tmp_72) => {
                    let mut e = ZrError { msg: crate::zr_rt::message(__zr_tmp_72.as_ref()) };
                    println!("{}", e);
                },
            }
        }
    };
    {
        let __zr_key_74 = (c).clone();
        let mut __zr_lock_73 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_key_74).inner), "__zr_key_74"));
        let __zr_locked_75 = &mut *__zr_lock_73;
        {
            (*__zr_locked_75).add(2);
        }
    };
    println!("{}", {
        let mut __zr_access_76 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(c).inner), "c"));
        let __zr_borrow_77 = &mut *__zr_access_76;
        (*__zr_borrow_77).get()
    });
    let leases: crate::zr_rt::Shared<Leases> = crate::zr_rt::Shared::new(Leases { items: vec![Lease { __zr_payload_7: ::std::option::Option::Some(__zr_fields_6 { id: 1 }) }] });
    println!("{}", {
        let __zr_access_key_78 = (leases).clone();
        let mut __zr_access_79 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_access_key_78).inner).items, "__zr_access_key_78.items"));
        let __zr_borrow_80 = &mut *__zr_access_79;
        let __zr_read_81 = (((*__zr_borrow_80)).len());
        __zr_read_81
    });
    println!("{}", {
        let __zr_access_key_82 = (leases).clone();
        let mut __zr_access_83 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_access_key_82).inner).items, "__zr_access_key_82.items"));
        let __zr_borrow_84 = &mut *__zr_access_83;
        let __zr_read_85 = ((*__zr_borrow_84))[(0) as usize].id;
        __zr_read_85
    } + {
        let __zr_access_key_86 = (leases).clone();
        let mut __zr_access_87 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_access_key_86).inner).items, "__zr_access_key_86.items"));
        let __zr_borrow_88 = &mut *__zr_access_87;
        let __zr_read_89 = ((*__zr_borrow_88))[(0) as usize].id;
        __zr_read_89
    });
    {
        let mut __zr_access_90 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(leases).inner).items, "leases.items"));
        let __zr_borrow_91 = &mut *__zr_access_90;
        inspect(&(*__zr_borrow_91))
    };
    {
        '__zr_blk_92: {
            let copied: Vec<Lease> = {
                let __zr_access_key_93 = (leases).clone();
                let mut __zr_access_94 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_access_key_93).inner).items, "__zr_access_key_93.items"));
                let __zr_borrow_95 = &mut *__zr_access_94;
                let __zr_read_96 = ((*__zr_borrow_95)).clone();
                __zr_read_96
            };
            println!("{}", ((copied).len()));
        }
    };
    println!("read done");
    let numbers: crate::zr_rt::Shared<Vec<i32>> = crate::zr_rt::Shared::new(vec![1]);
    {
        let __zr_key_98 = (numbers).clone();
        let mut __zr_lock_97 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_key_98).inner), "__zr_key_98"));
        let __zr_locked_99 = &mut *__zr_lock_97;
        {
            { let __zr_tmp_100 = 2; let __zr_tmp_101 = &mut ((*__zr_locked_99)); __zr_tmp_101.push(__zr_tmp_100);  };
            {
                let __zr_tmp_103 = (0) as usize;
                let _ = &(((*__zr_locked_99))[__zr_tmp_103]);
                let __zr_tmp_102 = 3;
                ((*__zr_locked_99))[__zr_tmp_103] += __zr_tmp_102;
            }
        }
    };
    println!("{}", {
        let __zr_access_key_104 = (numbers).clone();
        let mut __zr_access_105 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_access_key_104).inner), "__zr_access_key_104"));
        let __zr_borrow_106 = &mut *__zr_access_105;
        let __zr_read_107 = (((*__zr_borrow_106)).len());
        __zr_read_107
    });
    println!("{}", {
        let __zr_access_key_108 = (numbers).clone();
        let mut __zr_access_109 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_access_key_108).inner), "__zr_access_key_108"));
        let __zr_borrow_110 = &mut *__zr_access_109;
        let __zr_read_111 = ((*__zr_borrow_110))[(0) as usize];
        __zr_read_111
    } + {
        let __zr_access_key_112 = (numbers).clone();
        let mut __zr_access_113 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_access_key_112).inner), "__zr_access_key_112"));
        let __zr_borrow_114 = &mut *__zr_access_113;
        let __zr_read_115 = ((*__zr_borrow_114))[(1) as usize];
        __zr_read_115
    });
    let taskKey: crate::zr_rt::Shared<Lease> = crate::zr_rt::Shared::new(Lease { __zr_payload_7: ::std::option::Option::Some(__zr_fields_6 { id: 7 }) });
    let work: crate::zr_rt::Task<()> = {
        let mut __zr_capture_116 = taskKey;
        crate::zr_rt::thread(move || async move {
            '__zr_blk_117: {
                println!("{}", { let __zr_read_key_118 = (__zr_capture_116).clone(); let guard = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_read_key_118).inner).id, "__zr_read_key_118.id")); let value = (*guard).clone(); value });
                println!("task");
            }
        })
    };
    (work).wait().await;
    println!("task done");
    let callKey: crate::zr_rt::Shared<Lease> = crate::zr_rt::Shared::new(Lease { __zr_payload_7: ::std::option::Option::Some(__zr_fields_6 { id: 8 }) });
    let call: crate::zr_rt::Task<i32> = {
        let mut __zr_task_key_20 = (callKey).clone();
        ::std::mem::drop(callKey);
        crate::zr_rt::thread_fn(move || {
            let mut __zr_access_119 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_task_key_20).inner), "__zr_task_key_20"));
            let __zr_borrow_120 = &mut *__zr_access_119;
            (*__zr_borrow_120).get()
        })
    };
    println!("{}", (call).result().await);
}
