// Generado por zer desde sync_flow_blocks.zr. No editar.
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
struct Job {
    id: i32,
    ok: bool,
    name: String,
}

async fn jobs() -> crate::zr_rt::Queue<Job> {
    let queue: crate::zr_rt::Queue<Job> = crate::zr_rt::Queue::new(crate::zr_rt::SyncOptions::new(None, 0, false));
    (queue).post(Job { id: 1, ok: false, name: String::from("pending") }).await;
    (queue).post(Job { id: 2, ok: true, name: String::from("ready") }).await;
    (queue).close();
    return queue;
}

fn numbers() -> crate::zr_rt::Yield<'static, i32> {
    return {
        crate::zr_rt::Yield::new(move |__zr_yield_0| async move {
            '__zr_blk_1: {
                let mut __zr_tmp_2 = crate::zr_rt::Defers(::std::vec::Vec::new());
                let mut __zr_task_arg_4 = String::from("yield closed");
                __zr_tmp_2.0.push(::std::boxed::Box::new(move || unsafe {
                    println!("{}", __zr_task_arg_4);
                }));
                '__zr_blk_3: for n in 0.. {
                    __zr_yield_0.emit(n).await;
                }
            }
        })
    };
}

fn empty() -> crate::zr_rt::Yield<'static, i32> {
    return {
        crate::zr_rt::Yield::new(move |__zr_yield_4| async move {
            '__zr_blk_5: {
                let picked: Option<i32> = {
                    '__zr_blk_6: {
                        '__zr_blk_7: for n in (&(vec![1, 2])).iter() {
                            if (*n) > 1 {
                                break '__zr_blk_6 Some((*n));
                            }
                        }
                        break '__zr_blk_6 None;
                    }
                };
                println!("empty body {}", (picked).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
            }
        })
    };
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let queue: crate::zr_rt::Queue<Job> = ::std::boxed::Box::pin(jobs()).await;
    let first: Option<Job> = {
        '__zr_blk_8: {
            {
                match queue { __zr_cursor_10 => {
                    '__zr_blk_9: while let Some(j) = __zr_cursor_10.next().await {
                        if j.ok {
                            break '__zr_blk_8 Some(j);
                        }
                    }
                } }
            }
            break '__zr_blk_8 None;
        }
    };
    if (first).is_some() {
        println!("{}:{}", (first).as_ref().unwrap().id, (first).as_ref().unwrap().name);
    }
    let exhausted: crate::zr_rt::Queue<Job> = crate::zr_rt::Queue::new(crate::zr_rt::SyncOptions::new(Some(0), 0, false));
    (exhausted).close();
    let missing: Option<Job> = {
        '__zr_blk_11: {
            {
                match exhausted { __zr_cursor_13 => {
                    '__zr_blk_12: while let Some(j) = __zr_cursor_13.next().await {
                        if j.ok {
                            break '__zr_blk_11 Some(j);
                        }
                    }
                } }
            }
            break '__zr_blk_11 None;
        }
    };
    println!("{}", !(missing).is_some());
    let direct: i32 = (match {
        '__zr_blk_15: {
            {
                match ::std::boxed::Box::pin(jobs()).await { __zr_cursor_17 => {
                    '__zr_blk_16: while let Some(j) = __zr_cursor_17.next().await {
                        if j.ok {
                            break '__zr_blk_15 Some(j.id);
                        }
                    }
                } }
            }
            break '__zr_blk_15 None;
        }
    } { Some(__zr_tmp_14) => __zr_tmp_14, None => -1 });
    let relay: i32 = (match {
        '__zr_blk_19: {
            {
                match ::std::boxed::Box::pin(jobs()).await { __zr_cursor_21 => {
                    '__zr_blk_20: while let Some(j) = __zr_cursor_21.next().await {
                        break '__zr_blk_19 ({
                            '__zr_blk_22: {
                                if j.ok {
                                    break '__zr_blk_22 Some(j.id);
                                }
                                break '__zr_blk_22 None;
                            }
                        });
                    }
                } }
            }
            break '__zr_blk_19 None;
        }
    } { Some(__zr_tmp_18) => __zr_tmp_18, None => -1 });
    let typed: Option<Job> = {
        '__zr_blk_23: {
            {
                match ::std::boxed::Box::pin(jobs()).await { __zr_cursor_25 => {
                    '__zr_blk_24: while let Some(j) = __zr_cursor_25.next().await {
                        if j.ok {
                            break '__zr_blk_23 Some(j);
                        }
                    }
                } }
            }
            break '__zr_blk_23 None;
        }
    };
    println!("{} {}", direct, relay);
    if (typed).is_some() {
        println!("{}", (typed).as_ref().unwrap().name);
    }
    let found: i32 = (match {
        '__zr_blk_27: {
            {
                match numbers() { __zr_cursor_29 => {
                    '__zr_blk_28: while let Some(n) = __zr_cursor_29.next().await {
                        if n == 2 {
                            break '__zr_blk_27 Some(n);
                        }
                    }
                } }
            }
            break '__zr_blk_27 None;
        }
    } { Some(__zr_tmp_26) => __zr_tmp_26, None => -1 });
    println!("{}", found);
    let stopped: Option<i32> = {
        '__zr_blk_30: {
            {
                match numbers() { __zr_cursor_32 => {
                    '__zr_blk_31: while let Some(n) = __zr_cursor_32.next().await {
                        if n == 0 {
                            break '__zr_blk_31;
                        }
                        break '__zr_blk_30 Some(n);
                    }
                } }
            }
            break '__zr_blk_30 None;
        }
    };
    println!("{}", (stopped).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let handled: Option<i32> = {
        '__zr_blk_33: {
            {
                match numbers() { __zr_cursor_35 => {
                    '__zr_blk_34: while let Some(n) = __zr_cursor_35.next().await {
                        enum __zr_flow_36<Value, Exit0> {
                            Value(Value),
                            Exit0(Exit0),
                        }
                        match crate::zr_rt::catch_future(async {
                            __zr_flow_36::<(), Option<i32>>::Value({
                                crate::zr_rt::fail(&("broken").to_string(), None);
                                return __zr_flow_36::Exit0(Some(n));
                            })
                        }).await {
                            Ok(__zr_flow_36::Value(__zr_tmp_37)) => {
                                unreachable!()
                            },
                            Ok(__zr_flow_36::Exit0(__zr_tmp_37)) => {
                                break '__zr_blk_33 __zr_tmp_37;
                            },
                            Err(__zr_tmp_38) => {
                                let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_38.as_ref()) };
                                break '__zr_blk_33 Some(7);
                            },
                        }
                    }
                } }
            }
            break '__zr_blk_33 None;
        }
    };
    println!("{}", (handled).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let source: crate::zr_rt::Queue<Job> = ::std::boxed::Box::pin(jobs()).await;
    let task: crate::zr_rt::Task<Option<Job>> = {
        let mut __zr_capture_39 = source;
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_40: {
                {
                    match __zr_capture_39 { __zr_cursor_42 => {
                        '__zr_blk_41: while let Some(j) = __zr_cursor_42.next().await {
                            if j.ok {
                                break '__zr_blk_40 Some(j);
                            }
                        }
                    } }
                }
                break '__zr_blk_40 None;
            }
        })
    };
    let result: Option<Job> = (task).result().await;
    if (result).is_some() {
        println!("{}", (result).as_ref().unwrap().name);
    }
    let stream: crate::zr_rt::Queue<i32> = crate::zr_rt::Queue::new(crate::zr_rt::SyncOptions::new(Some(0), 0, false));
    let sender: crate::zr_rt::Queue<i32> = (*(&stream)).clone();
    let producer: crate::zr_rt::Task<()> = {
        let mut __zr_capture_43 = sender;
        crate::zr_rt::thread(move || async move {
            '__zr_blk_44: {
                (__zr_capture_43).post(8).await;
                (__zr_capture_43).close();
            }
        })
    };
    let received: Option<i32> = {
        '__zr_blk_45: {
            {
                match stream { __zr_cursor_47 => {
                    '__zr_blk_46: while let Some(n) = __zr_cursor_47.next().await {
                        break '__zr_blk_45 Some(n);
                    }
                } }
            }
            break '__zr_blk_45 None;
        }
    };
    println!("{}", (received).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    (producer).wait().await;
    let events: crate::zr_rt::Topic<i32> = { let __zr_option_48 = 1u32; crate::zr_rt::Topic::new(crate::zr_rt::SyncOptions::new(Some(__zr_option_48), 0, false)) };
    let view: crate::zr_rt::View<i32> = (events).view();
    (events).post(9).await;
    (events).close();
    let observed: Option<i32> = {
        '__zr_blk_49: {
            {
                match view { __zr_cursor_51 => {
                    '__zr_blk_50: while let Some(n) = __zr_cursor_51.next().await {
                        break '__zr_blk_49 Some(n);
                    }
                } }
            }
            break '__zr_blk_49 None;
        }
    };
    println!("{}", (observed).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let collected: crate::zr_rt::Yield<'_, i32> = empty();
    println!("created empty");
    println!("{}", ((collected).next().await).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}
