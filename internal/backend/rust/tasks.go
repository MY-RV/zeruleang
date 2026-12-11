package rust

import (
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

// Options is internal until zerulean.comp exposes runtime.use.
type Options struct {
	Runtime string
}

func (e *emitter) taskExpr(task *ir.Task) string {
	return strings.TrimSpace(e.buffered(func() {
		e.line("{")
		e.ind++
		priorNames, priorOwned := e.captureNames, e.captureOwned
		e.captureNames = map[*ir.Var]string{}
		e.captureOwned = map[*ir.Var]bool{}
		for v, n := range priorNames {
			e.captureNames[v] = n
		}
		for v, b := range priorOwned {
			e.captureOwned[v] = b
		}
		for _, v := range task.Captures {
			name := e.fresh("capture")
			capture := ir.Expr(&ir.VarRef{Var: v})
			if task.CaptureValues[v] != nil {
				capture = task.CaptureValues[v]
			}
			value := e.expr(capture, owned)
			e.line("let mut %s = %s;", name, value)
			e.captureNames[v], e.captureOwned[v] = name, true
		}

		launch := "spawn"
		if task.Thread {
			launch = "thread"
		}
		e.line("crate::%s::%s(move || async move {", e.runtime, launch)
		e.ind++
		oldLocks := e.sharedLocks
		e.sharedLocks = nil
		catches, checked, async := e.catches, e.checked, e.async

		priorDeferred := e.deferredOrigin
		e.deferredOrigin = ""
		defer func() { e.deferredOrigin = priorDeferred }()
		e.catches, e.checked, e.async = nil, "", true
		e.rescueValue(task.Body, task.T.Elem, task.Label)
		e.catches, e.checked, e.async = catches, checked, async
		e.sharedLocks = oldLocks
		e.ind--
		e.line("})")
		e.captureNames, e.captureOwned = priorNames, priorOwned
		e.ind--
		e.line("}")
	}))
}

func (e *emitter) taskSupport() {
	code := taskRuntime
	code = strings.ReplaceAll(code, "$ERROR", "super::"+e.errorType)
	if e.usesChecked {
		code = strings.ReplaceAll(code, "origin: None } }", "origin: CURRENT_ORIGIN.with(|c| c.get()) } }")
		code = strings.ReplaceAll(code, "// SAVE_PANIC", "let original_panic = PANIC_ORIGIN.with(|p| p.get());")
		code = strings.ReplaceAll(code, "// RESTORE_PANIC", "PANIC_ORIGIN.with(|p| p.set(original_panic));")
		code = strings.ReplaceAll(code, "// SAVE_ORIGIN", "let previous = CURRENT_ORIGIN.with(|c| c.replace(this.origin));")
		code = strings.ReplaceAll(code, "// RESTORE_ORIGIN", "this.origin = CURRENT_ORIGIN.with(|c| c.replace(previous));")
	}
	e.runtimeLines(code)
	if e.taskRuntime == "std" {
		e.runtimeLines(stdTaskRuntime)
	} else {
		e.runtimeLines(tokioTaskRuntime)
	}
}

func (e *emitter) runtimeLines(code string) {
	for _, line := range strings.Split(strings.TrimSpace(code), "\n") {
		if line == "" {
			e.line("")
		} else {
			e.line("%s", line)
		}
	}
}

const taskRuntime = `
use ::std::collections::{HashMap, VecDeque};
use ::std::future::Future;
use ::std::pin::Pin;
use ::std::task::{Context, Poll, Waker};
use ::std::sync::{Arc, Mutex, OnceLock};
use ::std::sync::atomic::{AtomicBool, AtomicUsize, AtomicU64, Ordering};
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
    for waker in wakers { waker.wake(); }
    if let Err(error) = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| drop(state))) {
        eprintln!("tarea huérfana: {}", message(error.as_ref()));
    }
    if ACTIVE.fetch_sub(1, Ordering::SeqCst) == 1 {
        if let Some(main) = MAIN_THREAD.get() { main.unpark(); }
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
    async fn poll_result(&self, extract: fn(&mut Option<T>) -> Option<T>) -> Result<T, $ERROR> {
        ::std::future::poll_fn(|cx| {
            let mut s = self.state.lock().unwrap();
            s.observed = true;
            match &mut s.value {
                Some(Ok(value)) => Poll::Ready(extract(value).ok_or_else(|| $ERROR {
                    msg: "el resultado de la tarea ya fue retirado".to_owned(),
                })),
                Some(Err(error)) => Poll::Ready(Err($ERROR { msg: error.clone() })),
                None => { listen(&mut s, cx); Poll::Pending }
            }
        }).await
    }
    pub(crate) async fn wait(self) -> Result<T, $ERROR> {
        self.poll_result(Option::take).await
    }
    pub(crate) async fn wait_copy(&self) -> Result<T, $ERROR> where T: Copy {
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
        if let Some((_, error)) = failure { fail(&error); }
        let mut values = Vec::with_capacity(tasks.len());
        for task in tasks { values.push(task.poll_result(extract).await.unwrap_or_else(|error| fail(&error.msg))); }
        values
    })
}
pub(super) fn allSettled<T: Send + 'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<Vec<Result<T, $ERROR>>> {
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
        tasks.into_iter().nth(winner).unwrap().poll_result(extract).await.unwrap_or_else(|error| fail(&error.msg))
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
            else { Poll::Ready(Err(last_error.map_or_else(|| "Async:any necesita al menos una tarea".to_owned(), |(_, error)| error))) }
        }).await;
        match winner {
            Ok(index) => tasks.into_iter().nth(index).unwrap().poll_result(extract).await.unwrap_or_else(|error| fail(&error.msg)),
            Err(error) => fail(&error),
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
    MAIN_THREAD.set(::std::thread::current()).unwrap();
    let result = execute(catch_future(main));
    while ACTIVE.load(Ordering::SeqCst) != 0 { ::std::thread::park(); }
    if let Some(pool) = WORKERS.get() { pool.stop(); }
    if let Err(error) = result {
        eprintln!("limitación: {}", message(error.as_ref()));
        ::std::process::exit(1);
    }
}

// A job transfers its captures and receipt before creating its future. Each
// worker then polls its own futures, including futures holding local views.
type LocalFuture = Pin<Box<dyn Future<Output = ()>>>;
type Job = Box<dyn FnOnce() -> LocalFuture + Send>;
static WORK: Mutex<Work> = Mutex::new(Work { jobs: VecDeque::new(), idle: Vec::new() });
static WORKERS: OnceLock<WorkerPool> = OnceLock::new();
static MAIN_THREAD: OnceLock<::std::thread::Thread> = OnceLock::new();
static STOP_WORKERS: AtomicBool = AtomicBool::new(false);
struct Work {
    jobs: VecDeque<Job>,
    idle: Vec<::std::thread::Thread>,
}
struct WorkerPool {
    threads: Vec<::std::thread::Thread>,
    join: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}
impl WorkerPool {
    fn stop(&self) {
        STOP_WORKERS.store(true, Ordering::Release);
        for thread in &self.threads { thread.unpark(); }
        let join = self.join.lock().unwrap().take().unwrap();
        join();
    }
}
fn park_worker() {
    let thread = ::std::thread::current();
    {
        let mut work = WORK.lock().unwrap();
        if !work.jobs.is_empty() || STOP_WORKERS.load(Ordering::Acquire) { return; }
        work.idle.push(thread.clone());
    }
    ::std::thread::park();
    let mut work = WORK.lock().unwrap();
    if let Some(index) = work.idle.iter().position(|t| t.id() == thread.id()) {
        work.idle.swap_remove(index);
    }
}

struct Ready {
    thread: ::std::thread::Thread,
    queue: Mutex<VecDeque<u64>>,
}
struct JobWake {
    id: u64,
    ready: Arc<Ready>,
    queued: AtomicBool,
}
impl ::std::task::Wake for JobWake {
    fn wake(self: Arc<Self>) { self.wake_by_ref(); }
    fn wake_by_ref(self: &Arc<Self>) {
        if !self.queued.swap(true, Ordering::AcqRel) {
            self.ready.queue.lock().unwrap().push_back(self.id);
            self.ready.thread.unpark();
        }
    }
}
struct Worker {
    ready: Arc<Ready>,
    next_id: u64,
    jobs: HashMap<u64, (LocalFuture, Arc<JobWake>)>,
}
::std::thread_local! {
    static WORKER: ::std::cell::RefCell<Option<Worker>> = const { ::std::cell::RefCell::new(None) };
}
fn poll_work() -> bool {
    let job = WORK.lock().unwrap().jobs.pop_front();
    if let Some(job) = job {
        let future = job();
        WORKER.with(|slot| {
            let mut slot = slot.borrow_mut();
            let worker = slot.as_mut().unwrap();
            let id = worker.next_id;
            worker.next_id += 1;
            let signal = Arc::new(JobWake { id, ready: worker.ready.clone(), queued: AtomicBool::new(false) });
            Waker::from(signal.clone()).wake();
            worker.jobs.insert(id, (future, signal));
        });
    }
    let next = WORKER.with(|slot| {
        let mut slot = slot.borrow_mut();
        let worker = slot.as_mut().unwrap();
        let mut queue = worker.ready.queue.lock().unwrap();
        while let Some(id) = queue.pop_front() {
            if let Some(job) = worker.jobs.remove(&id) { return Some(job); }
        }
        None
    });
    let Some((mut future, signal)) = next else { return false; };
    signal.queued.store(false, Ordering::Release);
    let waker = Waker::from(signal.clone());
    if future.as_mut().poll(&mut Context::from_waker(&waker)).is_pending() {
        WORKER.with(|slot| slot.borrow_mut().as_mut().unwrap().jobs.insert(signal.id, (future, signal)));
    }
    true
}

fn run_worker(started: ::std::sync::mpsc::Sender<::std::thread::Thread>) {
    let thread = ::std::thread::current();
    WORKER.with(|slot| {
        *slot.borrow_mut() = Some(Worker {
            ready: Arc::new(Ready { thread: thread.clone(), queue: Mutex::new(VecDeque::new()) }),
            next_id: 0,
            jobs: HashMap::new(),
        });
    });
    started.send(thread).unwrap();
    while !STOP_WORKERS.load(Ordering::Acquire) {
        if !poll_work() { park_worker(); }
    }
}
fn worker_count() -> usize {
    ::std::thread::available_parallelism().map_or(2, |n| n.get().max(2))
}
pub(super) fn spawn<T, F, Fut>(body: F) -> Task<T>
where T: Send + 'static, F: FnOnce() -> Fut + Send + 'static, Fut: Future<Output = T> + 'static {
    WORKERS.get_or_init(start_workers);
    let task = receipt();
    let state = task.state.clone();
    let worker = {
        let mut work = WORK.lock().unwrap();
        work.jobs.push_back(Box::new(move || Box::pin(async move {
            complete(state, catch_future(body()).await);
        })));
        work.idle.pop()
    };
    if let Some(thread) = worker { thread.unpark(); }
    task
}

struct ThreadWake(::std::thread::Thread);
impl ::std::task::Wake for ThreadWake {
    fn wake(self: Arc<Self>) { self.0.unpark(); }
    fn wake_by_ref(self: &Arc<Self>) { self.0.unpark(); }
}
pub(super) fn execute<F: Future>(future: F) -> F::Output {
    let mut future = Box::pin(future);
    let waker = Waker::from(Arc::new(ThreadWake(::std::thread::current())));
    let mut cx = Context::from_waker(&waker);
    let worker = WORKER.with(|slot| slot.borrow().is_some());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) { return value; }
        if worker {
            if !poll_work() { park_worker(); }
        } else {
            ::std::thread::park();
        }
    }
}
`

const tokioTaskRuntime = `
fn start_workers() -> WorkerPool {
    let count = worker_count();
    // Tokio owns the OS workers. Each blocking worker services many lightweight
    // futures and joins after all emitted tasks have completed.
    let runtime = ::tokio::runtime::Builder::new_multi_thread().worker_threads(2).max_blocking_threads(count).build().unwrap();
    let (started, workers) = ::std::sync::mpsc::channel();
    let handles: Vec<_> = (0..count).map(|_| {
        let started = started.clone();
        runtime.spawn_blocking(move || run_worker(started))
    }).collect();
    let threads = workers.iter().take(count).collect();
    let join = move || {
        for handle in handles { runtime.block_on(handle).unwrap(); }
    };
    WorkerPool { threads, join: Mutex::new(Some(Box::new(join))) }
}
`

const stdTaskRuntime = `
fn start_workers() -> WorkerPool {
    let count = worker_count();
    let (started, workers) = ::std::sync::mpsc::channel();
    let handles: Vec<_> = (0..count).map(|_| {
        let started = started.clone();
        ::std::thread::spawn(move || run_worker(started))
    }).collect();
    let threads = workers.iter().take(count).collect();
    let join = move || {
        for handle in handles { handle.join().unwrap(); }
    };
    WorkerPool { threads, join: Mutex::new(Some(Box::new(join))) }
}
`

// The language collapses T?? to T?, whereas a generic callable still returns
// Option<T>. Adapt its concrete optional specialization at the call boundary.
func optionalReturnFlattens(f *ir.Func) bool {
	if f.Origin == nil {
		return false
	}
	ret, ok := f.Origin.Ret.(*ir.Optional)
	if !ok {
		return false
	}
	for i, p := range f.Origin.TypeParams {
		if ret.Elem == p && i < len(f.TypeArgs) && f.TypeArgs[i].Kind() == ir.KOptional {
			return true
		}
	}
	return false
}
