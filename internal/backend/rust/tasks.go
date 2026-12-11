package rust

import (
	"github.com/my-rv/zeruleang/internal/ir"
	"strings"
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

func (e *emitter) taskCallExpr(task *ir.TaskCall) string {
	return strings.TrimSpace(e.buffered(func() {
		e.line("{")
		e.ind++
		for _, input := range task.Inputs {
			e.line("let mut %s = %s;", e.varName(input.Var), e.expr(input.Value, owned))
		}
		// Inputs are evaluated before transferring the launcher's owning keys.
		for _, input := range task.Inputs {
			if clone, ok := input.Value.(*ir.Clone); ok {
				if _, key := clone.Type().(*ir.Ref); key {
					e.line("::std::mem::drop(%s);", e.expr(clone.X, owned))
				}
			}
		}
		oldLocks := e.sharedLocks
		e.sharedLocks = nil
		defer func() { e.sharedLocks = oldLocks }()
		launch := "spawn"
		if task.Thread {
			launch = "thread"
		}
		directFuture := task.Call != nil && ir.FuncWaits(task.Call.Func) && !task.Thread && task.Call.Receiver == nil
		if task.Call != nil && optionalReturnFlattens(task.Call.Func) {
			directFuture = false
		}
		if directFuture {
			for _, param := range task.Call.Func.Params {
				if param.Mode != "*" && (param.Generic || !ir.IsCopy(param.Type) || param.Type.Kind() == ir.KStruct) {
					directFuture = false
				}
			}
		}
		adaptResult := task.Call != nil && task.Call.Type() != task.T.Elem || task.Invoke != nil && task.Invoke.Type() != task.T.Elem
		if task.Rescue == nil && directFuture && !adaptResult {
			old := e.taskFuture
			e.taskFuture = task.Call
			code := e.expr(task.Call, owned)
			e.taskFuture = old
			e.line("crate::zr_rt::spawn_future(%s)", code)
		} else if task.Rescue == nil && task.Call != nil && !ir.FuncWaits(task.Call.Func) && !adaptResult {
			callback := "move || " + e.expr(task.Call, owned)
			if task.Call.Func.Owner == nil && len(task.Call.Args) == 0 && len(task.Call.Func.TypeArgs) == 0 {
				callback = e.declarationName(task.Call.Func)
			}
			e.line("crate::zr_rt::%s_fn(%s)", launch, callback)
		} else {
			body := &ir.Block{Rescue: task.Rescue}
			if task.YieldNext != nil {
				body.Stmts = []ir.Stmt{&ir.Return{Label: task.Label, Value: taskValue(task.YieldNext, task.T.Elem)}}
			} else if task.Invoke != nil {
				body.Stmts = []ir.Stmt{&ir.Return{Label: task.Label, Value: taskValue(task.Invoke, task.T.Elem)}}
			} else if task.Call != nil {
				body.Stmts = []ir.Stmt{&ir.Return{Label: task.Label, Value: taskValue(task.Call, task.T.Elem)}}
			} else {
				body.Stmts = []ir.Stmt{task.Print}
			}
			e.line("%s", e.taskExpr(&ir.Task{T: task.T, Thread: task.Thread, Body: body, Label: task.Label, Captures: task.Captures, CaptureValues: task.CaptureValues}))
		}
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
	emit := func(code string) {
		if e.usesRefs {
			code = strings.ReplaceAll(code, "catch_future(body())", "catch_future(shared_task(body()))")
			code = strings.ReplaceAll(code, "catch_future(main)", "catch_future(shared_task(main))")
		}
		for _, line := range strings.Split(strings.TrimSpace(code), "\n") {
			e.line("%s", line)
		}
	}
	emit(code)
	if e.taskRuntime == "std" {
		emit(stdTaskRuntime)
	} else {
		emit(tokioTaskRuntime)
	}
}

const taskRuntime = `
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
pub(super) fn allSettled<T: 'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<Vec<Result<T, $ERROR>>> {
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
`

const tokioTaskRuntime = `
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
`

// A local cooperative executor built solely on std threads, futures and wakers.
const stdTaskRuntime = `
::std::thread_local! {
    static READY: ::std::cell::RefCell<Vec<Pin<Box<dyn Future<Output = ()>>>>> = ::std::cell::RefCell::new(Vec::new());
}
struct ThreadWake(::std::thread::Thread);
impl ::std::task::Wake for ThreadWake { fn wake(self: Arc<Self>) { self.0.unpark(); } }
pub(super) fn spawn<T: 'static, F, Fut>(body: F) -> Task<T>
where F: FnOnce() -> Fut + 'static, Fut: Future<Output = T> + 'static {
    let task = receipt();
    let state = task.state.clone();
    READY.with(|q| q.borrow_mut().push(Box::pin(async move { complete(state, catch_future(body()).await); })));
    task
}
fn execute<F: Future>(future: F) -> F::Output {
    let mut future = Box::pin(future);
    let waker = Waker::from(Arc::new(ThreadWake(::std::thread::current())));
    let mut cx = Context::from_waker(&waker);
    let mut value = None;
    loop {
        if value.is_none() { if let Poll::Ready(v) = future.as_mut().poll(&mut cx) { value = Some(v); } }
        let pending = READY.with(|q| ::std::mem::take(&mut *q.borrow_mut()));
        for mut task in pending {
            if task.as_mut().poll(&mut cx).is_pending() { READY.with(|q| q.borrow_mut().push(task)); }
        }
        if value.is_some() && READY.with(|q| q.borrow().is_empty()) { return value.unwrap(); }
        ::std::thread::park_timeout(::std::time::Duration::from_millis(1));
    }
}
`

func taskValue(x ir.Expr, t ir.Type) ir.Expr {
	if o, ok := t.(*ir.Optional); ok && o.Elem == x.Type() {
		return &ir.Some{X: x}
	}
	return x
}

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
