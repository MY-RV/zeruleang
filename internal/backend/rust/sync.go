package rust

import (
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

func (e *emitter) syncNew(x *ir.SyncNew) string {
	if x.T.Flavor == "CancelToken" {
		parent := "None"
		if x.Parent != nil {
			parent = "Some(&(" + e.expr(x.Parent, natural) + "))"
		}
		return "crate::zr_rt::CancelToken::new(" + parent + ")"
	}
	values := map[string]string{}
	var setup []string
	for _, name := range x.OptionOrder {
		var value ir.Expr
		switch name {
		case "size":
			value = x.Size
		case "preserve":
			value = x.PreserveValue
		case "consume":
			value = x.ConsumeValue
		}
		if value != nil {
			local := e.fresh("option")
			setup = append(setup, "let "+local+" = "+e.expr(value, owned)+";")
			values[name] = local
		}
	}
	size := "Some(0)"
	if x.Unbounded {
		size = "None"
	} else if x.Size != nil {
		value := values["size"]
		if u, ok := x.Size.Type().(*ir.Union); ok {
			var arms []string
			for i, member := range u.Members {
				pattern := e.declarationName(u) + "::" + unionCase(i)
				if member.Literal == nil {
					name := e.fresh("size")
					arms = append(arms, pattern+"("+name+") => Some("+name+")")
				} else {
					arms = append(arms, pattern+" => None")
				}
			}
			size = "match " + value + " { " + strings.Join(arms, ", ") + " }"
		} else {
			size = "Some(" + value + ")"
		}
	}
	preserve := "0"
	if x.Preserve == "oldest" {
		preserve = "1"
	} else if x.Preserve == "newest" {
		preserve = "2"
	}
	if x.PreserveValue != nil {
		preserve = e.syncChoice(x.PreserveValue.Type(), values["preserve"], map[string]string{"oldest": "1", "newest": "2"})
	}
	last := "false"
	if x.Consume == "last" {
		last = "true"
	}
	if x.ConsumeValue != nil {
		last = e.syncChoice(x.ConsumeValue.Type(), values["consume"], map[string]string{"first": "false", "last": "true"})
	}
	code := "crate::zr_rt::" + x.T.Flavor + "::new(crate::zr_rt::SyncOptions::new(" + size + ", " + preserve + ", " + last + "))"
	if len(setup) > 0 {
		code = "{ " + strings.Join(setup, " ") + " " + code + " }"
	}
	return code
}

func (e *emitter) syncChoice(t ir.Type, value string, choices map[string]string) string {
	u := t.(*ir.Union)
	var arms []string
	for i, member := range u.Members {
		arms = append(arms, e.declarationName(u)+"::"+unionCase(i)+" => "+choices[member.Literal.(*ir.Str).Value])
	}
	return "match " + value + " { " + strings.Join(arms, ", ") + " }"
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

func (e *emitter) syncCall(x *ir.SyncCall, c ctx) string {
	if x.Name == "subscribe" {
		receiver := e.fresh("topic")
		callback := e.fresh("subscriber")
		value := e.fresh("event")
		fn := x.Args[0].Type().(*ir.Function)
		v := &ir.Var{Name: value, Type: x.X.Type().(*ir.Sync).Elem, Borrowed: true}
		arg := e.argument(&ir.VarRef{Var: v}, fn.Params[0])
		return "{ let " + receiver + " = &(" + e.expr(x.X, natural) + "); let mut " + callback + " = " + e.expr(x.Args[0], owned) + "; " + receiver + ".subscribe(move |" + value + ": &" + e.rustType(v.Type, false) + "| (" + callback + ")(" + arg + ")); }"
	}
	var args []string
	for _, arg := range x.Args {
		args = append(args, e.expr(arg, owned))
	}
	code := "(" + e.expr(x.X, natural) + ")." + x.Name + "(" + strings.Join(args, ", ") + ")"
	if x.Name == "post" || x.Name == "next" {
		code = e.awaitPoint(code)
	}
	if x.Name == "next" && x.X.Type().(*ir.Sync).Elem.Kind() == ir.KOptional {
		code += ".flatten()"
	}
	return e.valueAdapt(code, x.Type(), c)
}

func (e *emitter) generatorExpr(g *ir.Generator) string {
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
		for _, v := range g.Captures {
			name := e.fresh("capture")
			if mode, borrowed := g.Borrowed[v]; borrowed {
				value := e.varName(v)
				if v.Mode == "&" {
					prefix := "&*"
					if mode == "&" {
						prefix = "&mut *"
					}
					value = prefix + value
				}
				e.line("let %s = %s;", name, value)
				e.captureNames[v], e.captureOwned[v] = name, false
			} else {
				e.line("let mut %s = %s;", name, e.expr(&ir.VarRef{Var: v}, owned))
				e.captureNames[v], e.captureOwned[v] = name, true
			}
		}
		sink := e.fresh("yield")
		e.line("crate::zr_rt::Yield::new(move |%s| async move {", sink)
		e.ind++
		catches, checked, async, priorSink := e.catches, e.checked, e.async, e.generatorSink

		priorDeferred := e.deferredOrigin
		e.deferredOrigin = ""
		defer func() { e.deferredOrigin = priorDeferred }()
		e.catches, e.checked, e.async, e.generatorSink = nil, "", true, sink
		e.rescueValue(g.Body, ir.Void, g.Label)
		e.catches, e.checked, e.async, e.generatorSink = catches, checked, async, priorSink
		e.ind--
		e.line("})")
		e.captureNames, e.captureOwned = priorNames, priorOwned
		e.ind--
		e.line("}")
	}))
}

func (e *emitter) syncSupport() {
	for _, line := range strings.Split(strings.TrimSpace(syncRuntime), "\n") {
		e.line("%s", line)
	}
	signal := stdSyncSignal
	if e.taskRuntime != "std" {
		signal = tokioSyncSignal
	}
	for _, line := range strings.Split(strings.TrimSpace(signal), "\n") {
		e.line("%s", line)
	}
}

func (e *emitter) syncLoop(loop *ir.Loop, label string) {
	e.line("{")
	e.ind++
	cursor := e.fresh("cursor")
	e.line("match %s { %s => {", e.expr(loop.Iter, owned), cursor)
	e.ind++
	index := ""
	if loop.Key != nil {
		index = e.fresh("index")
		e.line("let mut %s: i32 = 0;", index)
	}
	e.line("%swhile let %s(%s) = %s {", label, e.some, ident(loop.Var.Name), e.awaitPoint(cursor+".next()"))
	if index != "" {
		e.ind++
		e.line("let %s: i32 = %s;", ident(loop.Key.Name), index)
		e.line("%s += 1;", index)
		e.ind--
	}
	e.stmts(loop.Body)
	e.line("}")
	e.ind--
	e.line("} }")
	e.ind--
	e.line("}")
}

const syncRuntime = `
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
`

const tokioSyncSignal = `
struct SyncSignal(::tokio::sync::Notify);
impl SyncSignal {
    fn new() -> Self { Self(::tokio::sync::Notify::new()) }
    fn wait(&self) -> impl Future<Output = ()> + '_ { self.0.notified() }
    fn notify(&self) { self.0.notify_waiters(); }
}
`

const stdSyncSignal = `
struct SyncSignal(Mutex<(u64, Vec<Waker>)>);
impl SyncSignal {
    fn new() -> Self { Self(Mutex::new((0, Vec::new()))) }
    fn wait(&self) -> impl Future<Output = ()> + '_ {
        let epoch = self.0.lock().unwrap().0;
        ::std::future::poll_fn(move |cx| {
            let mut state = self.0.lock().unwrap();
            if state.0 != epoch { Poll::Ready(()) }
            else { sync_listen(&mut state.1, cx); Poll::Pending }
        })
    }
    fn notify(&self) {
        let wakers = {
            let mut state = self.0.lock().unwrap();
            state.0 = state.0.wrapping_add(1);
            ::std::mem::take(&mut state.1)
        };
        for waker in wakers { waker.wake(); }
    }
}
`
