#![forbid(unsafe_code)]
// Generado por zer desde time.zr. No editar.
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
        monotonic_nanos();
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
    #[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
    pub(super) struct Time(i128);
    impl Time {
        pub(super) fn new(ticks: i128) -> Self { Self(ticks) }
        pub(super) fn ticks(&self) -> i128 { self.0 }
    }
    impl SharedValue for Time { type Storage = Leaf<Self>; }
    #[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
    pub(super) struct Instant(i128);
    impl Instant {
        pub(super) fn new(ticks: i128) -> Self { Self(ticks) }
        pub(super) fn ticks(&self) -> i128 { self.0 }
    }
    impl SharedValue for Instant { type Storage = Leaf<Self>; }
    #[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
    pub(super) struct DateTime(i128);
    impl DateTime {
        pub(super) fn new(ticks: i128) -> Self { Self(ticks) }
        pub(super) fn ticks(&self) -> i128 { self.0 }
    }
    impl SharedValue for DateTime { type Storage = Leaf<Self>; }
    pub(super) fn monotonic_nanos() -> u128 {
        static ORIGIN: ::std::sync::OnceLock<::std::time::Instant> = ::std::sync::OnceLock::new();
        ORIGIN.get_or_init(::std::time::Instant::now).elapsed().as_nanos()
    }
    pub(super) fn unix_nanos() -> i128 {
        use ::std::time::SystemTime;
        match SystemTime::now().duration_since(SystemTime::UNIX_EPOCH) {
            Ok(delta) => delta.as_nanos() as i128,
            Err(error) => -(error.duration().as_nanos() as i128),
        }
    }
    fn sleep_step(nanos: u128) -> ::std::time::Duration {
        // Bound individual OS waits while preserving the full i128 delay.
        ::std::time::Duration::from_nanos(nanos.min(86_400_000_000_000) as u64)
    }
    pub(super) fn sleep_thread(duration: Time) {
        let mut remaining = duration.0.max(0) as u128;
        while remaining != 0 {
            let step = sleep_step(remaining);
            ::std::thread::sleep(step);
            remaining -= step.as_nanos();
        }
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
            Self::at(monotonic_nanos() + duration.0.max(0) as u128)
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
    pub(super) fn sleep_async(duration: Time) -> Task<()> {
        let timer = Timer::new(duration);
        spawn(move || async move { timer.await; })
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
            let mut timer = Timer::new(duration);
            let mut listener = TimedListener { task: self, wake: None };
            ::std::future::poll_fn(|cx| {
                let mut state = self.state.lock().unwrap();
                state.observed = true;
                // Waking the caller can lag both events. Check which came first
                // before extracting the value, including an immediate deadline.
                if state.finished_at <= timer.at {
                    match &mut state.value {
                        Some(Ok(value)) => return Poll::Ready(extract(value).ok_or_else(|| super::ZrError::from("el resultado de la tarea ya fue retirado".to_owned()))),
                        Some(Err(error)) => return Poll::Ready(Err(error.clone())),
                        None => {}
                    }
                }
                if Pin::new(&mut timer).poll(cx).is_ready() { return Poll::Ready(Err(timeout_error())); }
                listener.listen(&mut state, cx);
                Poll::Pending
            }).await
        }
    }
    pub(super) fn until(mut condition: impl FnMut() -> bool + Send + 'static, timeout: Option<Time>) -> Task<()> {
        let started = monotonic_nanos();
        let deadline = timeout.map(|duration| started + duration.0.max(0) as u128);
        let immediate = deadline == Some(started);
        spawn(move || async move {
            loop {
                if !immediate && deadline.is_some_and(|at| monotonic_nanos() > at) { raise(timeout_error()); }
                if condition() { return; }
                let now = monotonic_nanos();
                if deadline.is_some_and(|at| now >= at) { raise(timeout_error()); }
                let next_check = now + 1_000_000;
                Timer::at(deadline.map_or(next_check, |at| next_check.min(at))).await;
            }
        })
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

fn timeByValue(t: crate::zr_rt::Time) -> i128 {
    let __zr_call_origin_0 = crate::zr_rt::arrow_origin();
    let __zr_origin_1 = crate::zr_rt::Origin::enter(__zr_call_origin_0);
    return (t).ticks();
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let __zr_call_origin_2 = crate::zr_rt::arrow_origin();
    let __zr_origin_3 = crate::zr_rt::Origin::enter(__zr_call_origin_2);
    let nano: crate::zr_rt::Time = crate::zr_rt::Time::new((-1i128));
    println!("{} {} {} {}", (nano).ticks(), (nano).ticks().div_euclid(1000i128), (nano).ticks().div_euclid(1000000i128), (nano).ticks().div_euclid(1000000000i128));
    println!("{} {} {}", (crate::zr_rt::Time::new((2i128) * 1000i128)).ticks(), (crate::zr_rt::Time::new((3i128) * 1000000i128)).ticks().div_euclid(1000i128), (crate::zr_rt::Time::new((4i128) * 1000000000i128)).ticks().div_euclid(1000000i128));
    println!("{} {} {}", (crate::zr_rt::Time::new((2i128) * 60000000000i128)).ticks().div_euclid(1000000000i128), (crate::zr_rt::Time::new((3i128) * 3600000000000i128)).ticks().div_euclid(60000000000i128), (crate::zr_rt::Time::new((4i128) * 86400000000000i128)).ticks().div_euclid(3600000000000i128));
    println!("{} {}", (crate::zr_rt::Time::new((1i128) * 2629800000000000i128)).ticks().div_euclid(1000000i128), (crate::zr_rt::Time::new((1i128) * 31557600000000000i128)).ticks().div_euclid(1000000i128));
    println!("{} {} {}", (crate::zr_rt::Time::new((5i128) * 86400000000000i128)).ticks().div_euclid(86400000000000i128), (crate::zr_rt::Time::new((6i128) * 2629800000000000i128)).ticks().div_euclid(2629800000000000i128), (crate::zr_rt::Time::new((7i128) * 31557600000000000i128)).ticks().div_euclid(31557600000000000i128));
    let one: crate::zr_rt::Time = crate::zr_rt::Time::new((1i128) * 1000000000i128);
    let two: crate::zr_rt::Time = crate::zr_rt::Time::new((i128::from(2000u64)) * 1000000i128);
    let three: crate::zr_rt::Time = crate::zr_rt::Time::new((one).ticks() + (two).ticks());
    println!("{} {} {} {}", ((three).ticks() == (crate::zr_rt::Time::new((3i128) * 1000000000i128)).ticks()), ((two).ticks() > (one).ticks()), ((one).ticks() < (two).ticks()), ((two).ticks() != (three).ticks()));
    let difference: crate::zr_rt::Time = crate::zr_rt::Time::new((crate::zr_rt::Time::new((crate::zr_rt::Time::new((one).ticks() - (two).ticks())).ticks() * (4i128))).ticks() / (2i128));
    println!("{}", (difference).ticks().div_euclid(1000000000i128));
    println!("{}", timeByValue((*(&one)).clone()));
    let (small, err) = (match (match <i64 as ::std::convert::TryFrom<i128>>::try_from((one).ticks().div_euclid(1000000i128)) { ::std::result::Result::Ok(__zr_tmp_4) => ::std::result::Result::Ok(__zr_tmp_4), ::std::result::Result::Err(__zr_tmp_5) => ::std::result::Result::Err(ZrError::from(__zr_tmp_5.to_string())) }) { ::std::result::Result::Ok(__zr_value_6) => (Some(__zr_value_6), None), ::std::result::Result::Err(__zr_error_7) => (None, Some(__zr_error_7)) });
    if !(err).is_some() {
        println!("{}", (small).unwrap());
    }
    let (_, tooWide) = (match (match <i64 as ::std::convert::TryFrom<i128>>::try_from((crate::zr_rt::Time::new((9223372036854775808i128) * 1000000i128)).ticks().div_euclid(1000000i128)) { ::std::result::Result::Ok(__zr_tmp_8) => ::std::result::Result::Ok(__zr_tmp_8), ::std::result::Result::Err(__zr_tmp_9) => ::std::result::Result::Err(ZrError::from(__zr_tmp_9.to_string())) }) { ::std::result::Result::Ok(__zr_value_10) => (Some(__zr_value_10), None), ::std::result::Result::Err(__zr_error_11) => (None, Some(__zr_error_11)) });
    println!("{}", (tooWide).is_some());
    let longest: crate::zr_rt::Time = crate::zr_rt::Time::new((170141183460469231731687303715884105727i128));
    let (_, overflow) = (match {
        let __zr_origin_12 = crate::zr_rt::origin();
        match crate::zr_rt::catch_future(async {
            let __zr_origin_14 = crate::zr_rt::Origin::enter(Some(__zr_origin_12));
            '__zr_blk_15: {
                break '__zr_blk_15 crate::zr_rt::Time::new((longest).ticks() + (crate::zr_rt::Time::new((1i128))).ticks());
            }
        }).await {
            Ok(__zr_tmp_16) => {
                ::std::result::Result::Ok(__zr_tmp_16)
            },
            Err(__zr_tmp_17) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_17.as_ref(), __zr_origin_12) { ::std::panic::resume_unwind(__zr_tmp_17); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_17))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_18) => (Some(__zr_value_18), None), ::std::result::Result::Err(__zr_error_19) => (None, Some(__zr_error_19)) });
    println!("{}", (overflow).is_some());
    let moment: crate::zr_rt::DateTime = crate::zr_rt::DateTime::new(crate::zr_rt::unix_nanos());
    let later: crate::zr_rt::DateTime = crate::zr_rt::DateTime::new((moment).ticks() + (one).ticks());
    let earlier: crate::zr_rt::DateTime = crate::zr_rt::DateTime::new((moment).ticks() - (one).ticks());
    println!("{} {}", ((crate::zr_rt::Time::new((later).ticks() - (moment).ticks())).ticks() == (one).ticks()), (crate::zr_rt::Time::new((earlier).ticks() - (moment).ticks())).ticks().div_euclid(1000000000i128));
    let instant: crate::zr_rt::Instant = crate::zr_rt::Instant::new(crate::zr_rt::monotonic_nanos() as i128);
    println!("{} {}", (crate::zr_rt::Time::new((crate::zr_rt::Instant::new((instant).ticks() + (one).ticks())).ticks() - (instant).ticks())).ticks().div_euclid(1000000000i128), ((crate::zr_rt::Time::new((instant).ticks() - (moment).ticks())).ticks() != (crate::zr_rt::Time::new((instant).ticks() - (later).ticks())).ticks()));
    let onThread: crate::zr_rt::Task<()> = {
        crate::zr_rt::thread(move || async move {
            '__zr_blk_20: {
                let start: crate::zr_rt::Instant = crate::zr_rt::Instant::new(crate::zr_rt::monotonic_nanos() as i128);
                crate::zr_rt::sleep_thread(crate::zr_rt::Time::new((2i128) * 1000000i128));
                println!("{}", ((crate::zr_rt::Time::new((crate::zr_rt::Instant::new(crate::zr_rt::monotonic_nanos() as i128)).ticks() - (start).ticks())).ticks() >= (crate::zr_rt::Time::new((1i128) * 1000000i128)).ticks()));
            }
        })
    };
    let _ = (onThread).wait().await;
    let onTask: crate::zr_rt::Task<()> = {
        crate::zr_rt::launch_task!(move || async move {
            '__zr_blk_21: {
                let start: crate::zr_rt::Instant = crate::zr_rt::Instant::new(crate::zr_rt::monotonic_nanos() as i128);
                let _ = (crate::zr_rt::sleep_async(crate::zr_rt::Time::new((2i128) * 1000000i128))).wait().await;
                println!("{}", ((crate::zr_rt::Time::new((crate::zr_rt::Instant::new(crate::zr_rt::monotonic_nanos() as i128)).ticks() - (start).ticks())).ticks() >= (crate::zr_rt::Time::new((1i128) * 1000000i128)).ticks()));
            }
        })
    };
    let _ = (onTask).wait().await;
    let gate: crate::zr_rt::Shared<bool> = crate::zr_rt::Shared::new(false);
    let workerGate: crate::zr_rt::Shared<bool> = (gate).clone();
    let delayed: crate::zr_rt::Task<String> = {
        let mut __zr_capture_22 = workerGate;
        crate::zr_rt::launch_task!(move || async move {
            '__zr_blk_23: {
                '__zr_blk_24: loop {
                    let (open, lockErr) = (match '__zr_acquire_25: {
                        let __zr_key_26 = (__zr_capture_22).clone();
                        let __zr_held_27 = match crate::zr_rt::Storage::lock(&(**(__zr_key_26).inner), "workerGate", true) { ::std::result::Result::Ok(held) => held, ::std::result::Result::Err(msg) => break '__zr_acquire_25 ::std::result::Result::Err(ZrError::from(msg)) };
                        let mut __zr_lock_28 = crate::zr_rt::SharedGuard::new(__zr_held_27);
                        let __zr_locked_29 = &mut *__zr_lock_28;
                        ::std::result::Result::<_, ZrError>::Ok({
                            '__zr_blk_30: {
                                break '__zr_blk_30 ((*__zr_locked_29)).clone();
                            }
                        })
                    } { ::std::result::Result::Ok(__zr_value_31) => (Some(__zr_value_31), None), ::std::result::Result::Err(__zr_error_32) => (None, Some(__zr_error_32)) });
                    if (lockErr).is_some() {
                        crate::zr_rt::raise((*((lockErr).as_ref().unwrap())).clone());
                    }
                    if (open).unwrap_or(false) {
                        break '__zr_blk_24;
                    }
                    let _ = (crate::zr_rt::sleep_async(crate::zr_rt::Time::new((1i128) * 1000000i128))).wait().await;
                }
                break '__zr_blk_23 String::from("listo");
            }
        })
    };
    let __zr_group_17: crate::zr_rt::Time = crate::zr_rt::Time::new((-1i128));
    let (missing, timeout) = (match (delayed).wait_timeout(__zr_group_17, ::std::option::Option::take).await { ::std::result::Result::Ok(__zr_value_33) => (Some(__zr_value_33), None), ::std::result::Result::Err(__zr_error_34) => (None, Some(__zr_error_34)) });
    println!("{}", !(missing).is_some());
    if (timeout).is_some() {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((timeout).as_ref().unwrap())));
    }
    '__zr_acquire_35: {
        let __zr_key_36 = (gate).clone();
        let __zr_held_37 = match crate::zr_rt::Storage::lock(&(**(__zr_key_36).inner), "gate", true) { ::std::result::Result::Ok(held) => held, ::std::result::Result::Err(_) => break '__zr_acquire_35 };
        let mut __zr_lock_38 = crate::zr_rt::SharedGuard::new(__zr_held_37);
        let __zr_locked_39 = &mut *__zr_lock_38;
        {
            (*__zr_locked_39) = true;
        }
    };
    let (result, waitErr) = (match (delayed).wait().await { ::std::result::Result::Ok(__zr_value_40) => (Some(__zr_value_40), None), ::std::result::Result::Err(__zr_error_41) => (None, Some(__zr_error_41)) });
    if !(waitErr).is_some() {
        println!("{}", (result).as_deref().unwrap());
    }
    let pending: crate::zr_rt::Task<()> = crate::zr_rt::until((::std::boxed::Box::new(move || { let __zr_arrow_origin_42 = crate::zr_rt::arrow_origin(); let __zr_origin_43 = crate::zr_rt::Origin::enter(__zr_arrow_origin_42); false }) as ::std::boxed::Box<dyn Fn() -> bool + Send + Sync>), ::std::option::Option::Some(crate::zr_rt::Time::new((-1i128))));
    let errUntil: Option<ZrError> = ((pending).wait().await).err();
    println!("{}", (errUntil).is_some());
    let ready: crate::zr_rt::Task<()> = crate::zr_rt::until((::std::boxed::Box::new(move || { let __zr_arrow_origin_44 = crate::zr_rt::arrow_origin(); let __zr_origin_45 = crate::zr_rt::Origin::enter(__zr_arrow_origin_44); true }) as ::std::boxed::Box<dyn Fn() -> bool + Send + Sync>), ::std::option::Option::Some(crate::zr_rt::Time::new((0i128))));
    let errReady: Option<ZrError> = ((ready).wait().await).err();
    println!("{}", !(errReady).is_some());
}

impl crate::zr_rt::WorkerPool { const SYNC_CALLBACKS: bool = false; }
