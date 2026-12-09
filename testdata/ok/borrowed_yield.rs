#![forbid(unsafe_code)]
// Generado por zer desde borrowed_yield.zr. No editar.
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
        ::std::thread::spawn(move || { complete(state, execute(catch_future(body()))); });
        task
    }
    pub(super) fn run_tasks<F: Future<Output = ()>>(main: F) {
        run(|| {});
        let result = execute(catch_future(main));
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
        ::tokio::task::spawn_local(async move { complete(state, catch_future(body()).await); });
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

#[derive(Clone)]
struct JobStore {
    jobs: Vec<String>,
}

#[derive(Clone)]
struct Iteration {
}

#[derive(Clone, Copy)]
struct Response {
    remaining: i32,
}

impl JobStore {
    fn __zr_iterator<'zr>(&'zr self) -> crate::zr_rt::Yield<'zr, String> {
        return {
            let __zr_capture_0 = self;
            crate::zr_rt::Yield::new(move |__zr_yield_1| async move {
                '__zr_blk_2: {
                    let cleanup: Iteration = Iteration {  };
                    println!("abrió");
                    for job in (&(__zr_capture_0.jobs)).iter() {
                        __zr_yield_1.emit(job.to_string()).await;
                    }
                    println!("agotó");
                }
            })
        };
    }
}

impl Iteration {
    fn __zr_dispose(&self) {
        println!("cerró");
    }
}

impl Response {
    fn read(&mut self) -> i32 {
        self.remaining -= 1;
        return self.remaining;
    }
}

impl ::std::ops::Drop for Iteration {
    fn drop(&mut self) { self.__zr_dispose(); }
}

fn borrowed<'zr>(value: &'zr str) -> crate::zr_rt::Yield<'zr, String> {
    return {
        let __zr_capture_3 = value;
        crate::zr_rt::Yield::new(move |__zr_yield_4| async move {
            '__zr_blk_5: {
                __zr_yield_4.emit(__zr_capture_3.to_string()).await;
            }
        })
    };
}

fn forward<'zr>(rows: &'zr [String]) -> crate::zr_rt::Yield<'zr, String> {
    return erase(rows);
}

fn erase<'zr>(rows: &'zr [String]) -> crate::zr_rt::Yield<'zr, String> {
    let cursor: crate::zr_rt::Yield<'_, String> = kept(rows);
    return cursor;
}

fn kept<'zr>(rows: &'zr [String]) -> crate::zr_rt::Yield<'zr, String> {
    return {
        let __zr_capture_6 = rows;
        crate::zr_rt::Yield::new(move |__zr_yield_7| async move {
            '__zr_blk_8: {
                for row in (__zr_capture_6).iter() {
                    __zr_yield_7.emit(row.to_string()).await;
                }
            }
        })
    };
}

fn lines<'zr>(res: &'zr mut Response) -> crate::zr_rt::Yield<'zr, i32> {
    return {
        let __zr_capture_9 = &mut *res;
        crate::zr_rt::Yield::new(move |__zr_yield_10| async move {
            '__zr_blk_11: {
                __zr_yield_10.emit(__zr_capture_9.read()).await;
            }
        })
    };
}

fn observe<'zr>(xs: &'zr mut Vec<i32>) -> crate::zr_rt::Yield<'zr, i32> {
    return {
        let __zr_capture_12 = &mut *xs;
        crate::zr_rt::Yield::new(move |__zr_yield_13| async move {
            '__zr_blk_14: {
                for x in (__zr_capture_12).iter() {
                    __zr_yield_13.emit((*x)).await;
                }
            }
        })
    };
}

fn staticWords() -> crate::zr_rt::Yield<'static, String> {
    let text = (("constante")).trim();
    return {
        let __zr_capture_15 = text;
        crate::zr_rt::Yield::new(move |__zr_yield_16| async move {
            '__zr_blk_17: {
                __zr_yield_16.emit((__zr_capture_15).to_owned()).await;
            }
        })
    };
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    {
        match borrowed("literal") { __zr_cursor_18 => {
            while let Some(segment) = __zr_cursor_18.next().await {
                println!("{}", segment);
            }
        } }
    }
    {
        match borrowed(("constante")) { __zr_cursor_19 => {
            while let Some(segment) = __zr_cursor_19.next().await {
                println!("{}", segment);
            }
        } }
    }
    {
        match staticWords() { __zr_cursor_20 => {
            while let Some(segment) = __zr_cursor_20.next().await {
                println!("{}", segment);
            }
        } }
    }
    {
        match kept(&(vec![String::from("temporal")])) { __zr_cursor_21 => {
            while let Some(row) = __zr_cursor_21.next().await {
                println!("{}", row);
            }
        } }
    }
    let mut response: Response = Response { remaining: 3 };
    {
        match lines(&mut response) { __zr_cursor_22 => {
            while let Some(line) = __zr_cursor_22.next().await {
                println!("{}", line);
            }
        } }
    }
    println!("{}", response.remaining);
    let mut numbers: Vec<i32> = vec![7];
    {
        match observe(&mut numbers) { __zr_cursor_23 => {
            while let Some(n) = __zr_cursor_23.next().await {
                println!("{}", n);
            }
        } }
    }
    let text: String = format!("{}{}", "bo", "rrow");
    {
        match borrowed(&text) { __zr_cursor_24 => {
            while let Some(segment) = __zr_cursor_24.next().await {
                println!("{}", segment);
            }
        } }
    }
    let mut values: Vec<String> = vec![String::from("uno"), String::from("dos")];
    let cursor: crate::zr_rt::Yield<'_, String> = forward(&(values));
    println!("{}", (::std::boxed::Box::pin(cursor.next()).await).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    {
        match cursor { __zr_cursor_25 => {
            while let Some(value) = __zr_cursor_25.next().await {
                println!("{}", value);
            }
        } }
    }
    { let __zr_tmp_26 = String::from("tres"); let __zr_tmp_27 = &mut (values); __zr_tmp_27.push(__zr_tmp_26);  };
    let mut store: JobStore = JobStore { jobs: values };
    println!("creado");
    {
        match store.__zr_iterator() { __zr_cursor_28 => {
            while let Some(job) = __zr_cursor_28.next().await {
                println!("{}", job);
                break;
            }
        } }
    }
    { let __zr_tmp_29 = String::from("cuatro"); let __zr_tmp_30 = &mut (store.jobs); __zr_tmp_30.push(__zr_tmp_29);  };
    println!("{}", ((store.jobs).len()));
    let mut released: Vec<i32> = vec![1];
    {
        '__zr_blk_31: {
            let _cursor: crate::zr_rt::Yield<'_, i32> = observe(&mut released);
            let _cursor: crate::zr_rt::Yield<'_, i32> = {
                crate::zr_rt::Yield::new(move |__zr_yield_32| async move {
                    '__zr_blk_33: {
                        __zr_yield_32.emit(0).await;
                    }
                })
            };
        }
    };
    { let __zr_tmp_34 = 2; let __zr_tmp_35 = &mut (released); __zr_tmp_35.push(__zr_tmp_34);  };
    ::std::mem::drop(observe(&mut released));
    { let __zr_tmp_36 = 3; let __zr_tmp_37 = &mut (released); __zr_tmp_37.push(__zr_tmp_36);  };
    let discarded: crate::zr_rt::Yield<'_, i32> = observe(&mut released);
    ::std::mem::drop(discarded);
    { let __zr_tmp_38 = 4; let __zr_tmp_39 = &mut (released); __zr_tmp_39.push(__zr_tmp_38);  };
    println!("{}", ((released).len()));
}
