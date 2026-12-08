package rust

import "strings"

func (e *emitter) awaitPoint(future string) string {
	if e.usesCancel {
		return "crate::zr_rt::wait_point(" + future + ").await"
	}
	return future + ".await"
}

// Keep programs without cancellation on the existing small task runtime.
func cancelTaskRuntime(code string) string {
	code = strings.ReplaceAll(code, "struct Task<T> { state: Arc<Mutex<State<T>>> }", "struct Task<T> { state: Arc<Mutex<State<T>>>, cancel: Arc<CancelState> }")
	code = strings.ReplaceAll(code, "Self { state: self.state.clone() }", "Self { state: self.state.clone(), cancel: self.cancel.clone() }")
	code = strings.ReplaceAll(code, "Task { state: Arc::new", "Task { cancel: task_cancel(), state: Arc::new")
	// Internal aggregate waits are cancellation points too; their own error handlers
	// remain outside the point so they see the ordinary stop payload.
	code = strings.ReplaceAll(code, "::std::future::poll_fn(|cx| {", "wait_point(::std::future::poll_fn(|cx| {")
	code = strings.ReplaceAll(code, "}).await", "})).await")
	return code
}

func cancelLaunchRuntime(code string) string {
	code = strings.ReplaceAll(code, "let state = task.state.clone();", "let state = task.state.clone();\n    let cancel = task.cancel.clone();")
	code = strings.ReplaceAll(code, "catch_future(body())", "catch_future(cancel_context(body(), cancel))")
	code = strings.ReplaceAll(code, "catch_future(shared_task(body()))", "catch_future(shared_task(cancel_context(body(), cancel)))")
	return code
}

const cancelRuntime = `
struct CancelData {
    reason: Option<&'static str>,
    children: Vec<::std::sync::Weak<CancelState>>,
    wakers: Vec<Waker>,
}
pub(crate) struct CancelState { data: Mutex<CancelData> }
impl CancelState {
    fn new() -> Arc<Self> { Arc::new(Self { data: Mutex::new(CancelData { reason: None, children: Vec::new(), wakers: Vec::new() }) }) }
    fn link(&self, child: &Arc<Self>) {
        let reason = {
            let mut data = self.data.lock().unwrap();
            data.children.retain(|child| child.strong_count() != 0);
            data.children.push(Arc::downgrade(child));
            data.reason
        };
        if let Some(reason) = reason { child.cancel(reason); }
    }
    fn cancel(&self, reason: &'static str) {
        let (children, wakers) = {
            let mut data = self.data.lock().unwrap();
            if data.reason.is_some() { return; }
            data.reason = Some(reason);
            (::std::mem::take(&mut data.children), ::std::mem::take(&mut data.wakers))
        };
        for child in children { if let Some(child) = child.upgrade() { child.cancel(reason); } }
        for waker in wakers { waker.wake(); }
    }
    fn check(&self, cx: &Context<'_>) {
        let reason = {
            let mut data = self.data.lock().unwrap();
            if data.reason.is_none() && !data.wakers.iter().any(|w| w.will_wake(cx.waker())) { data.wakers.push(cx.waker().clone()); }
            data.reason
        };
        if let Some(reason) = reason { fail(reason, None); }
    }
}
struct TokenOwner(Arc<CancelState>);
impl Drop for TokenOwner { fn drop(&mut self) { self.0.cancel("tarea cancelada"); } }
#[derive(Clone)]
pub(crate) struct CancelToken { signal: Arc<CancelState>, owner: Option<Arc<TokenOwner>> }
impl CancelToken {
    pub(crate) fn new(parent: Option<&Self>) -> Self {
        let signal = CancelState::new();
        if let Some(parent) = parent { parent.signal.link(&signal); }
        Self { owner: Some(Arc::new(TokenOwner(signal.clone()))), signal }
    }
    pub(crate) fn signal(&self) -> Arc<CancelState> { self.signal.clone() }
    pub(crate) fn task_key(&self) -> Self { Self { signal: self.signal.clone(), owner: None } }
    pub(crate) fn cancel(&self) { self.signal.cancel("tarea cancelada"); }
    pub(crate) fn cancelled(&self) -> bool { self.signal.data.lock().unwrap().reason.is_some() }
}
::std::thread_local! {
    static CURRENT_CANCEL: ::std::cell::RefCell<Option<Arc<CancelState>>> = const { ::std::cell::RefCell::new(None) };
    static LAUNCH_TOKEN: ::std::cell::RefCell<Option<Arc<CancelState>>> = const { ::std::cell::RefCell::new(None) };
}
fn task_cancel() -> Arc<CancelState> {
    let cancel = CancelState::new();
    LAUNCH_TOKEN.with(|parent| { if let Some(parent) = &*parent.borrow() { parent.link(&cancel); } });
    cancel
}
struct CancelContext<F> { future: Pin<Box<F>>, cancel: Arc<CancelState> }
fn cancel_context<F: Future>(future: F, cancel: Arc<CancelState>) -> CancelContext<F> { CancelContext { future: Box::pin(future), cancel } }
struct RestoreCancel(Option<Arc<CancelState>>);
impl Drop for RestoreCancel { fn drop(&mut self) { CURRENT_CANCEL.with(|c| { c.replace(self.0.take()); }); } }
impl<F: Future> Future for CancelContext<F> {
    type Output = F::Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        let _restore = RestoreCancel(CURRENT_CANCEL.with(|c| c.replace(Some(this.cancel.clone()))));
        this.future.as_mut().poll(cx)
    }
}
pub(crate) async fn wait_point<F: Future>(future: F) -> F::Output {
    let cancel = CURRENT_CANCEL.with(|c| c.borrow().clone());
    let mut future = Box::pin(future);
    ::std::future::poll_fn(|cx| {
        if let Some(cancel) = &cancel { cancel.check(cx); }
        future.as_mut().poll(cx)
    }).await
}
struct RestoreLaunch(Option<Arc<CancelState>>);
impl Drop for RestoreLaunch { fn drop(&mut self) { LAUNCH_TOKEN.with(|c| { c.replace(self.0.take()); }); } }
pub(super) fn spawn_with_token<T: 'static, F, Fut>(token: Arc<CancelState>, body: F) -> Task<T>
where F: FnOnce() -> Fut + 'static, Fut: Future<Output = T> + 'static {
    let _restore = RestoreLaunch(LAUNCH_TOKEN.with(|c| c.replace(Some(token))));
    spawn(body)
}
pub(super) fn thread_with_token<T, F, Fut>(token: Arc<CancelState>, body: F) -> Task<T>
where T: Send + 'static, F: FnOnce() -> Fut + Send + 'static, Fut: Future<Output = T> {
    let _restore = RestoreLaunch(LAUNCH_TOKEN.with(|c| c.replace(Some(token))));
    thread(body)
}
struct Deadline {
    shared: Arc<(Mutex<(bool, bool, Option<Waker>)>, ::std::sync::Condvar)>,
}
impl Deadline {
    fn new(duration: ::std::time::Duration, waker: Waker) -> Self {
        let shared = Arc::new((Mutex::new((false, false, Some(waker))), ::std::sync::Condvar::new()));
        let timer = shared.clone();
        ::std::thread::spawn(move || {
            let (lock, wake) = &*timer;
            let (mut state, expired) = wake.wait_timeout_while(lock.lock().unwrap(), duration, |s| !s.0).unwrap();
            if expired.timed_out() && !state.0 {
                state.1 = true;
                let waker = state.2.take();
                drop(state);
                if let Some(waker) = waker { waker.wake(); }
            }
        });
        Self { shared }
    }
    fn expired(&self, cx: &Context<'_>) -> bool {
        let mut state = self.shared.0.lock().unwrap();
        state.2 = Some(cx.waker().clone());
        state.1
    }
}
impl Drop for Deadline {
    fn drop(&mut self) { self.shared.0.lock().unwrap().0 = true; self.shared.1.notify_one(); }
}
impl<T> Task<T> {
    pub(crate) async fn wait_timeout(&self, duration: ::std::time::Duration) -> Option<$ERROR> {
        let mut deadline = None;
        let mut timed_out = false;
        ::std::future::poll_fn(|cx| {
            {
                let mut state = self.state.lock().unwrap();
                state.observed = true;
                if let Some(value) = &state.value {
                    return Poll::Ready(match value { Ok(_) => None, Err(error) => Some($ERROR { msg: error.clone() }) });
                }
                listen(&mut state, cx);
            }
            if !timed_out && (duration.is_zero() || deadline.get_or_insert_with(|| Deadline::new(duration, cx.waker().clone())).expired(cx)) {
                timed_out = true;
                self.cancel.cancel("tiempo agotado");
            }
            Poll::Pending
        }).await
    }
}
pub(super) fn any<T: 'static>(tasks: Vec<Task<T>>) -> Task<T> {
    for task in &tasks { task.state.lock().unwrap().observed = true; }
    spawn(move || async move {
        let winner = wait_point(::std::future::poll_fn(|cx| {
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
        })).await;
        match winner {
            Ok(index) => {
                for (i, task) in tasks.iter().enumerate() { if i != index { task.cancel.cancel("tarea cancelada"); } }
                tasks.into_iter().nth(index).unwrap().result().await
            }
            Err(error) => fail(&error, None),
        }
    })
}
`
