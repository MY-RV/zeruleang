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

		launch := "launch_task!"
		if task.Thread {
			launch = "thread"
		} else if task.Fiber {
			launch = "fiber"
		}
		e.line("crate::%s::%s(move || async move {", e.runtime, launch)
		e.ind++
		for _, v := range task.Captures {
			if keep := e.keepCapture(v); keep != "" {
				e.line("%s", keep)
			}
		}
		catches, checked, async, sink := e.catches, e.checked, e.async, e.generatorSink

		priorDeferred := e.deferredOrigin
		e.deferredOrigin = ""
		defer func() { e.deferredOrigin = priorDeferred }()
		e.catches, e.checked, e.async, e.generatorSink = nil, "", true, ""
		wasFiber := e.inFiber
		e.inFiber = task.Fiber
		e.rescueValue(task.Body, task.T.Elem, task.Label)
		e.inFiber = wasFiber
		e.catches, e.checked, e.async, e.generatorSink = catches, checked, async, sink
		e.ind--
		e.line("})")
		e.captureNames, e.captureOwned = priorNames, priorOwned
		e.ind--
		e.line("}")
	}))
}

// keepCapture captura el valor entero. Si el cuerpo solo lee un campo que se
// copia, Rust capturaría ese campo y correría el [dispose] antes de tiempo.
func (e *emitter) keepCapture(v *ir.Var) string {
	if !e.captureOwned[v] || !ir.RunsDispose(v.Type) {
		return ""
	}
	return "let _ = &" + e.captureNames[v] + ";"
}

func (e *emitter) taskSupport() {
	localJobs, localStep := localJobsRuntime, localWorkerStep
	canRetire, drain, stop, leave, park := "", "", "", "", "::std::thread::park();"
	send := "Send + "
	sharedField, sharedInit, sharedClone := "", "", ""
	if e.usesSharedTasks {
		// Los combinadores trasladan el recibo con su publicación. El trabajador
		// solo recibe State<T>, por lo que lanzar una tarea sigue pidiendo Send.
		send = "Send + Sync + "
		sharedField = ", published: Arc<OnceLock<Publication<T>>>"
		sharedInit = ", published: Arc::new(OnceLock::new())"
		sharedClone = ", published: self.published.clone()"
	}
	combiners := taskCombiners("", send, "spawn")
	if e.usesFibers {
		localJobs, localStep = fiberJobsRuntime, fiberWorkerStep
		canRetire = " && !has_local()"
		drain = " drain_local();"
		// Pending fibers are cut off with main, without running their cleanups.
		forget := "LOCAL.with(|slot| ::std::mem::forget(slot.take()));"
		stop, leave = "\n    "+forget, "\n            "+forget
		if e.errorWaits() {
			// El informe del fallo aún puede necesitar una fibra de main.
			stop = "\n    if result.is_ok() { " + forget + " }"
		}
		park = "drive_local();"
		if e.usesBoundCombiners {
			combiners += "\n" + taskCombiners("local_", "", "fiber")
		}
	}
	code := strings.NewReplacer(
		"$SHARED_FIELD", sharedField, "$SHARED_INIT", sharedInit, "$SHARED_CLONE", sharedClone,
		"$LOCAL_JOBS", localJobs, "$LOCAL_STEP", localStep, "$CAN_RETIRE", canRetire,
		"$DRAIN", drain, "$STOP", stop, "$LEAVE", leave, "$PARK", park, "$COMBINERS", combiners,
	).Replace(taskRuntime)
	task, thread, main := "catch_future(body())", "catch_future(body())", "catch_future(main)"
	if e.usesHandles {
		// Solo las raíces cambian la identidad en cada poll. Los puentes
		// síncronos de callbacks y lock usan execute dentro de la misma tarea.
		task = "::zrrt::task::__zr_task(" + task + ")"
		thread = task
		main = "::zrrt::task::__zr_task(" + main + ")"
	}
	code = strings.NewReplacer("$TASK_ROOT", task, "$THREAD_ROOT", thread, "$MAIN_ROOT", main).Replace(code)
	code = strings.ReplaceAll(code, "$ERROR", "super::"+e.errorType)
	if e.usesDefer {
		code = strings.ReplaceAll(code, `eprintln!("tarea huérfana: {}", error);`, `eprintln!("tarea huérfana: {}", error.as_ref().__zr_report());`)
	} else if e.errorWaits() {
		// Resolver antes de que eprintln! tome el bloqueo de stderr.
		code = strings.ReplaceAll(code, `eprintln!("tarea huérfana: {}", error);`, `eprintln!("tarea huérfana: {}", error.to_string());`)
	}
	finishedField, finishedInit, finishedAssign := "", "", ""
	if e.usesTimedWait {
		finishedField = "\n    finished_at: u128,"
		finishedInit = " finished_at: 0,"
		finishedAssign = "\n        s.finished_at = monotonic_nanos();"
	}
	code = strings.NewReplacer("$FINISHED_FIELD", finishedField, "$FINISHED_INIT", finishedInit, "$FINISHED_ASSIGN", finishedAssign).Replace(code)
	if e.usesChecked {
		code = strings.ReplaceAll(code, "origin: None } }", "origin: CURRENT_ORIGIN.with(|c| c.get()) } }")
		code = strings.ReplaceAll(code, "// SAVE_PANIC", "let original_panic = PANIC_ORIGIN.with(|p| p.get());")
		code = strings.ReplaceAll(code, "// RESTORE_PANIC", "PANIC_ORIGIN.with(|p| p.set(original_panic));")
		code = strings.ReplaceAll(code, "// SAVE_ORIGIN", "let previous = CURRENT_ORIGIN.with(|c| c.replace(this.origin));")
		code = strings.ReplaceAll(code, "// RESTORE_ORIGIN", "this.origin = CURRENT_ORIGIN.with(|c| c.replace(previous));")
	}
	e.runtimeLines(code)
	if e.borrowedTaskWait {
		e.line("impl<T> Task<T> {")
		e.line("    pub(crate) async fn wait_borrowed(&self) -> Result<T, super::%s> { self.poll_result(Option::take).await }", e.errorType)
		e.line("}")
	}
	if e.usesSharedTasks {
		e.sharedTaskSupport()
	}
	e.taskTimeSupport()
	if !e.needsTokio {
		e.runtimeLines(stdTaskRuntime)
	} else {
		builder := "::tokio::runtime::Builder::new_multi_thread().worker_threads(2).max_blocking_threads(count).build().unwrap()"
		if e.usesAsyncBridge {
			e.runtimeLines(rustFutureRuntime)
			builder = "rust_runtime()"
		}
		e.runtimeLines(strings.Replace(tokioTaskRuntime, "$RUNTIME", builder, 1))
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

func taskCombiners(prefix, send, spawn string) string {
	return strings.NewReplacer("$PREFIX", prefix, "$SEND", send, "$SPAWN", spawn).Replace(taskCombinerRuntime)
}

const taskCombinerRuntime = `pub(super) fn $PREFIXall<T: $SEND'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<Vec<T>> {
    for t in &tasks { t.state.lock().unwrap().observed = true; }
    $SPAWN(move || async move {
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
pub(super) fn $PREFIXallSettled<T: $SEND'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<Vec<Result<T, $ERROR>>> {
    for task in &tasks { task.state.lock().unwrap().observed = true; }
    $SPAWN(move || async move {
        let mut values = Vec::with_capacity(tasks.len());
        for task in tasks { values.push(task.poll_result(extract).await); }
        values
    })
}
pub(super) fn $PREFIXrace<T: $SEND'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<T> {
    for t in &tasks { t.state.lock().unwrap().observed = true; }
    $SPAWN(move || async move {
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
pub(super) fn $PREFIXany<T: $SEND'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<T> {
    for task in &tasks { task.state.lock().unwrap().observed = true; }
    $SPAWN(move || async move {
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
            else { Poll::Ready(Err(last_error.map_or_else(|| $ERROR::from("Async:any necesita al menos una tarea".to_owned()), |(_, error)| error))) }
        }).await;
        match winner {
            Ok(index) => tasks.into_iter().nth(index).unwrap().poll_result(extract).await.unwrap_or_else(|error| raise(error)),
            Err(error) => raise(error),
        }
    })
}`

const localWorkerStep = `        let local = if WorkerPool::SYNC_CALLBACKS { None } else { take_local() };
        let job = work.jobs.pop_front();
        if local.is_some() || job.is_some() {
            drop(work);
            if let Some((future, signal)) = local { poll_local(future, signal); }
            if let Some(job) = job { job(); }`

const fiberWorkerStep = `        if let Some((future, signal)) = take_local() {
            // Don't reserve a pool job across a reentrant wait for that job.
            // Its notification may have chosen this thread, so pass it on.
            if !work.jobs.is_empty() {
                if let Some(thread) = work.idle.pop() { thread.unpark(); }
            }
            drop(work);
            poll_local(future, signal);
            work = WORK.lock().unwrap();
            if work.jobs.is_empty() { continue; }
        }
        if let Some(job) = work.jobs.pop_front() {
            drop(work);
            job();`

const localJobsRuntime = `#[derive(Default)]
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
}`

const fiberJobsRuntime = `type LocalJob = (LocalFuture, Arc<LocalWake>);
#[derive(Default)]
struct LocalJobs {
    next_id: u64,
    ready: Arc<Mutex<VecDeque<u64>>>,
    // None means the future is already on this thread's poll stack.
    jobs: ::std::collections::HashMap<u64, Option<LocalJob>>,
}
::std::thread_local! { static LOCAL: ::std::cell::RefCell<LocalJobs> = Default::default(); }
pub(super) fn fiber<T: 'static, Fut: Future<Output = T> + 'static>(body: impl FnOnce() -> Fut + 'static) -> Task<T> {
    let task = receipt();
    let state = task.state.clone();
    start_local(Box::pin(async move { complete(state, $TASK_ROOT.await); }));
    task
}
fn start_local(future: LocalFuture) {
    LOCAL.with(|slot| {
        let mut local = slot.borrow_mut();
        let id = local.next_id;
        local.next_id += 1;
        let signal = Arc::new(LocalWake { id, thread: ::std::thread::current(), ready: local.ready.clone(), queued: AtomicBool::new(true) });
        local.jobs.insert(id, Some((future, signal)));
        local.ready.lock().unwrap().push_back(id);
    });
}
fn take_local() -> Option<LocalJob> {
    LOCAL.with(|slot| {
        let mut local = slot.borrow_mut();
        let LocalJobs { jobs, ready, .. } = &mut *local;
        let mut ready = ready.lock().unwrap();
        for _ in 0..ready.len() {
            let id = ready.pop_front().unwrap();
            if let Some(job) = jobs.get_mut(&id) {
                if job.is_some() { return job.take(); }
                // A nested execute must leave this wake for the outer poll.
                ready.push_back(id);
            }
        }
        None
    })
}
fn poll_local(mut future: LocalFuture, signal: Arc<LocalWake>) {
    signal.queued.store(false, Ordering::Release);
    let waker = Waker::from(signal.clone());
    let pending = future.as_mut().poll(&mut Context::from_waker(&waker)).is_pending();
    LOCAL.with(|slot| {
        let mut local = slot.borrow_mut();
        let id = signal.id;
        if pending {
            local.jobs.insert(id, Some((future, signal)));
        } else {
            local.jobs.remove(&id);
        }
    });
}
fn has_local() -> bool { LOCAL.with(|slot| !slot.borrow().jobs.is_empty()) }
fn drive_local() {
    if let Some((future, signal)) = take_local() { poll_local(future, signal); }
    else { ::std::thread::park(); }
}
fn drain_local() {
    while has_local() { drive_local(); }
}`

const taskRuntime = `
use ::std::collections::VecDeque;
use ::std::future::Future;
use ::std::pin::Pin;
use ::std::task::{Context, Poll, Waker};
use ::std::sync::{Arc, Mutex, OnceLock};
use ::std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
static FINISHED: AtomicU64 = AtomicU64::new(1);
struct State<T> {
    value: Option<Result<Option<T>, $ERROR>>,
    order: u64,$FINISHED_FIELD
    observed: bool,
    handles: usize,
    wakers: Vec<Waker>,
}
pub(crate) struct Task<T> { state: Arc<Mutex<State<T>>>$SHARED_FIELD }
impl<T> Clone for Task<T> {
    fn clone(&self) -> Self {
        self.state.lock().unwrap().handles += 1;
        Self { state: self.state.clone()$SHARED_CLONE }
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
fn receipt<T>() -> Task<T> { Task { state: Arc::new(Mutex::new(State { value: None, order: 0,$FINISHED_INIT observed: false, handles: 1, wakers: Vec::new() }))$SHARED_INIT } }
fn complete<T>(state: Arc<Mutex<State<T>>>, value: Result<T, Box<dyn ::std::any::Any + Send>>) {
    let value = value.map(Some).map_err(caught_error);
    let (orphan, wakers) = {
        let mut s = state.lock().unwrap();
        let orphan = if s.handles == 0 && !s.observed { value.as_ref().err().cloned() } else { None };
        s.order = FINISHED.fetch_add(1, Ordering::SeqCst);$FINISHED_ASSIGN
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
    async fn poll_result(&self, extract: fn(&mut Option<T>) -> Option<T>) -> Result<T, $ERROR> {
        ::std::future::poll_fn(|cx| {
            let mut s = self.state.lock().unwrap();
            s.observed = true;
            match &mut s.value {
                Some(Ok(value)) => Poll::Ready(extract(value).ok_or_else(|| $ERROR::from("el resultado de la tarea ya fue retirado".to_owned()))),
                Some(Err(error)) => Poll::Ready(Err(error.clone())),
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
$COMBINERS
pub(super) fn thread<T, F, Fut>(body: F) -> Task<T>
where T: Send + 'static, F: FnOnce() -> Fut + Send + 'static, Fut: Future<Output = T> {
    let task = receipt();
    let state = task.state.clone();
    ::std::thread::spawn(move || { complete(state, execute($THREAD_ROOT));$DRAIN });
    task
}
pub(super) fn run_tasks<F: Future<Output = ()>>(main: F) {
    run(|| {});
    let result = execute($MAIN_ROOT);$STOP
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
        if STOP_WORKERS.load(Ordering::Acquire) || replacement && work.replacements > work.blocked$CAN_RETIRE {
            if replacement { work.replacements -= 1; }
            if !work.jobs.is_empty() {
                if let Some(thread) = work.idle.pop() { thread.unpark(); }
            }$LEAVE
            return;
        }
$LOCAL_STEP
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
        let future = Box::pin(async move { complete(state, $TASK_ROOT.await); });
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
$LOCAL_JOBS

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
            let future = async move { complete(state, $TASK_ROOT.await); };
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
        while !signal.ready.swap(false, Ordering::AcqRel) { $PARK }
    }
}
`

// zerulean polls the entry future and thread-local tasks on their own threads.
// Enter Tokio only during a poll, so a suspended future can move to a different
// worker without moving an EnterGuard or holding it while unrelated code runs.
const rustFutureRuntime = `
fn rust_runtime() -> &'static ::tokio::runtime::Runtime {
    static RUNTIME: OnceLock<::tokio::runtime::Runtime> = OnceLock::new();
    // Each zerulean worker occupies a blocking thread. Keep Tokio's default blocking
    // budget available as well (e.g. DNS and filesystem calls inside a crate).
    RUNTIME.get_or_init(|| ::tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2).max_blocking_threads(worker_count() + 512).enable_all().build().unwrap())
}
pub(super) async fn poll_rust<F: Future>(future: F) -> F::Output {
    let mut future = Box::pin(future);
    ::std::future::poll_fn(move |cx| {
        let _context = rust_runtime().enter();
        future.as_mut().poll(cx)
    }).await
}
`

const tokioTaskRuntime = `
fn start_workers() -> WorkerPool {
    let count = worker_count();
    // Tokio owns the OS workers. Each blocking worker services many lightweight
    // futures until the process ends.
    let runtime = $RUNTIME;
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
`

const stdTaskRuntime = `
fn start_workers() -> WorkerPool {
    let count = worker_count();
    let (started, workers) = ::std::sync::mpsc::channel();
    let handles: Vec<_> = (0..count).map(|_| {
        let started = started.clone();
        ::std::thread::spawn(move || run_worker(started))
    }).collect();
    for _ in 0..count { workers.recv().unwrap(); }
    let join = move || {
        for handle in handles { handle.join().unwrap(); }
    };
    WorkerPool { join: Mutex::new(Some(Box::new(join))) }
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

func (e *emitter) taskJoin(x *ir.TaskJoin, c ctx) string {
	if x.SharedResult != nil {
		return e.sharedTaskJoin(x, c)
	}
	if x.Interruptible() {
		return e.interruptibleTaskJoin(x, c)
	}
	method := "wait"
	mode := owned
	if x.Repeat {
		method, mode = "wait_copy", natural
	} else if x.Borrowed {
		method, mode = "wait_borrowed", view
	}
	code := "(" + e.expr(x.X, mode) + ")." + method + "().await"
	return e.valueAdapt(code, x.Type(), c)
}

func (e *emitter) taskCombine(x *ir.TaskCombine) string {
	elem := x.X.Type().(*ir.Array).Elem.(*ir.Async).Elem
	extract := "::std::option::Option::take"
	if ir.RepeatableTaskResult(elem) {
		extract = "|value| *value"
	}
	name := x.Name
	if e.usesFibers && x.ThreadBound {
		name = "local_" + name
	}
	return "crate::zr_rt::" + name + "(" + e.expr(x.X, owned) + ", " + extract + ")"
}

func (e *scanState) scanTask(x *ir.Task) {
	e.usesAsyncTasks = e.usesAsyncTasks || !x.Thread
	e.usesFibers = e.usesFibers || x.Fiber
	for _, v := range x.Captures {
		e.scanVariable(v)
	}
	e.nestedBody(x.Body)
}

func (e *scanState) scanTaskJoin(x *ir.TaskJoin) {
	e.usesSharedTasks = e.usesSharedTasks || x.SharedResult != nil
	e.borrowedTaskWait = e.borrowedTaskWait || x.Borrowed && !x.Repeat && !x.Interruptible()
	e.usesTimedWait = e.usesTimedWait || x.Timeout != nil
	e.usesCancelWait = e.usesCancelWait || x.Cancel != nil
	e.scanExpr(x.Timeout)
	e.scanExpr(x.Cancel)
	e.scanExpr(x.X)
}
