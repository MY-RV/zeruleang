package rust

import (
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

func callbackTuple(parts []string) string {
	if len(parts) == 0 {
		return "()"
	}
	return "(" + strings.Join(parts, ", ") + ",)"
}

func (e *emitter) awaitableBound(f *ir.Function, mode string, send bool) string {
	prefix := "LocalArrow"
	if send {
		prefix = "Arrow"
	}
	trait := prefix
	switch mode {
	case "&":
		trait = prefix + "Mut"
	case "*":
		trait = prefix + "Once"
	}
	var params []string
	for _, p := range f.Params {
		params = append(params, e.paramType(p))
	}
	args := callbackTuple(params)
	binder := ""
	if strings.Contains(args, "&") {
		binder = "for<'cb> "
		args = strings.ReplaceAll(args, "&", "&'cb ")
	}
	ret := e.rustType(f.Ret, false)
	if callbackBorrow(f) != nil {
		args = strings.ReplaceAll(args, "UtfView<'_>", "UtfView<'cb>")
		binder = "for<'cb> "
		ret = e.callbackReturn(f, "'cb")
	}
	return binder + "crate::zr_rt::" + trait + "<" + args + ", " + ret + ">"
}

func (e *emitter) awaitableObjectBound(f *ir.Function, mode string, sendFuture bool) string {
	bound := e.awaitableBound(f, mode, sendFuture)
	// The callable can move to another task even when a lending future must
	// be polled on one thread. Keep those properties separate at erasure.
	if e.usesTasks || sendFuture {
		bound += " + Send + Sync"
	}
	return bound
}

func (e *emitter) awaitableBox(f *ir.Function, mode string, sendFuture, local bool) string {
	bound := e.awaitableObjectBound(f, mode, sendFuture)
	if local {
		bound += " + '_"
	}
	return "::std::boxed::Box<dyn " + bound + ">"
}

// One tuple argument lets every arity share the same object-safe lending trait.
func (e *emitter) awaitableParameters(params []*ir.Var, declarations []string) string {
	var names, types []string
	for i, p := range params {
		names = append(names, strings.SplitN(declarations[i], ": ", 2)[0])
		types = append(types, e.paramType(p))
	}
	return callbackTuple(names) + ": " + callbackTuple(types)
}

func (e *emitter) awaitableReference(x *ir.FuncRef) string {
	var names, ps, copies []string
	for _, p := range x.T.Params {
		name := e.fresh("arg")
		ps = append(ps, name+": "+e.paramType(p))
		if x.AwaitableSend && !x.RustCallback && ir.BorrowedInput(p) {
			// The Send ABI moves owned inputs into a 'static future. Reborrow
			// those copies at the named function's original signature.
			param := &ir.Var{Name: name, Type: p.Type, Param: true}
			input := &ir.Var{Name: e.fresh("input"), Type: p.Type}
			copies = append(copies, "let "+input.Name+" = "+e.expr(&ir.VarRef{Var: param}, owned)+"; ")
			name = e.argument(&ir.VarRef{Var: input}, p)
		}
		names = append(names, name)
	}
	call := "(" + e.functionTarget(x) + ")(" + strings.Join(names, ", ") + ")"
	if ir.FuncWaits(x.Func) {
		call += ".await"
	}
	call = e.adaptBorrowedResult(call, x.T.Ret, x.Func.ReturnBorrow, x.T.ReturnBorrow)
	if x.AwaitableSend {
		return "(::std::boxed::Box::new(move |" + e.awaitableParameters(x.T.Params, ps) + "| -> crate::zr_rt::ArrowFuture<'static, " + e.rustType(x.T.Ret, false) + "> { " + strings.Join(copies, "") + "::std::boxed::Box::pin(async move { " + call + " }) }) as " + e.awaitableBox(x.T, x.T.Mode, true, true) + ")"
	}
	params := e.awaitableParameters(x.T.Params, ps)
	callback := "async move |" + params + "| { " + call + " }"
	if callbackBorrow(x.T) != nil && len(x.Func.TypeArgs) == 0 {
		// La firma borrada liga el resultado a la entrada prestada,
		// incluso si la implementación entrega siempre un valor propio.
		name := e.fresh("callback")
		params = callbackLifetime(params, "'cb")
		ret := e.callbackReturn(x.T, "'cb")
		callback = "{ async fn " + name + "<'cb>(" + params + ") -> " + ret + " { " + call + " } " + name + " }"
	}
	return "(::std::boxed::Box::new(" + callback + ") as " + e.awaitableBox(x.T, x.T.Mode, false, true) + ")"
}

// Una fibra también puede suspenderse en una flecha cuyo futuro no es Send.
// Bloquear aquí impediría que la tarea que la invocó recuperara el control.
func (e *emitter) suspendInvoke(x *ir.Invoke) bool {
	return e.async && e.generatorSink == "" && (e.inFiber || x.AwaitableSend || x.AtomicWait)
}

func (e *emitter) awaitableInvoke(fun string, args []string, mode string, checked, suspend bool) string {
	method := "call"
	switch mode {
	case "&":
		method = "call_mut"
	case "*":
		method = "call_once"
	}
	future := "(" + fun + ")." + method + "(" + callbackTuple(args) + ")"
	if e.usesChecked {
		origin := "None"
		if checked {
			origin = "Some(" + e.expr(e.checkedCallOrigin(), natural) + ")"
		}
		future = "crate::zr_rt::arrow_future(" + origin + ", " + future + ")"
	}
	if suspend {
		return future + ".await"
	}
	return e.blockOnCallback(future)
}

// Identify synchronous callback bridges for the pool's non-Send fallback.
func (e *emitter) blockOnCallback(future string) string {
	e.emittedSyncCallback = true
	return "crate::zr_rt::execute(" + future + ")"
}

const awaitableRuntime = `
pub(crate) type ArrowFuture<'a, R> = Pin<Box<dyn Future<Output = R> + Send + 'a>>;
type LocalArrowFuture<'a, R> = Pin<Box<dyn Future<Output = R> + 'a>>;
// Send callbacks move a fresh copy of each capture and input into the
// returned future. Rust stable cannot put a Send bound on an AsyncFn's
// anonymous return future, so borrowing callbacks retain the lending
// AsyncFn representation below.
pub(crate) trait ArrowOnce<A, R> {
    fn call_once<'a>(self: Box<Self>, args: A) -> ArrowFuture<'a, R> where Self: 'a, A: 'a, R: 'a;
}
pub(crate) trait ArrowMut<A, R>: ArrowOnce<A, R> {
    fn call_mut<'a>(&'a mut self, args: A) -> ArrowFuture<'a, R> where A: 'a, R: 'a;
}
pub(crate) trait Arrow<A, R>: ArrowMut<A, R> {
    fn call<'a>(&'a self, args: A) -> ArrowFuture<'a, R> where A: 'a, R: 'a;
}
impl<A, R, F: FnOnce(A) -> ArrowFuture<'static, R> + Send> ArrowOnce<A, R> for F {
    fn call_once<'a>(self: Box<Self>, args: A) -> ArrowFuture<'a, R> where Self: 'a, A: 'a, R: 'a {
        (*self)(args)
    }
}
impl<A, R, F: FnMut(A) -> ArrowFuture<'static, R> + Send> ArrowMut<A, R> for F {
    fn call_mut<'a>(&'a mut self, args: A) -> ArrowFuture<'a, R> where A: 'a, R: 'a {
        self(args)
    }
}
impl<A, R, F: Fn(A) -> ArrowFuture<'static, R> + Send> Arrow<A, R> for F {
    fn call<'a>(&'a self, args: A) -> ArrowFuture<'a, R> where A: 'a, R: 'a {
        self(args)
    }
}
pub(crate) trait LocalArrowOnce<A, R> {
    fn call_once<'a>(self: Box<Self>, args: A) -> LocalArrowFuture<'a, R> where Self: 'a, A: 'a, R: 'a;
}
pub(crate) trait LocalArrowMut<A, R>: LocalArrowOnce<A, R> {
    fn call_mut<'a>(&'a mut self, args: A) -> LocalArrowFuture<'a, R> where A: 'a, R: 'a;
}
pub(crate) trait LocalArrow<A, R>: LocalArrowMut<A, R> {
    fn call<'a>(&'a self, args: A) -> LocalArrowFuture<'a, R> where A: 'a, R: 'a;
}
impl<A, R, F: ::std::ops::AsyncFnOnce(A) -> R> LocalArrowOnce<A, R> for F {
    fn call_once<'a>(self: Box<Self>, args: A) -> LocalArrowFuture<'a, R> where Self: 'a, A: 'a, R: 'a {
        Box::pin(async move { (*self)(args).await })
    }
}
impl<A, R, F: ::std::ops::AsyncFnMut(A) -> R> LocalArrowMut<A, R> for F {
    fn call_mut<'a>(&'a mut self, args: A) -> LocalArrowFuture<'a, R> where A: 'a, R: 'a {
        Box::pin(async move { self(args).await })
    }
}
impl<A, R, F: ::std::ops::AsyncFn(A) -> R> LocalArrow<A, R> for F {
    fn call<'a>(&'a self, args: A) -> LocalArrowFuture<'a, R> where A: 'a, R: 'a {
        Box::pin(async move { self(args).await })
    }
}
`

const awaitableOriginRuntime = `
pub(super) fn current_origin() -> Option<u64> { CURRENT_ORIGIN.with(|c| c.get()) }
pub(super) async fn arrow_future<F: Future>(mut origin: Option<u64>, future: F) -> F::Output {
    let mut future = Box::pin(future);
    ::std::future::poll_fn(move |cx| {
        let _restore = Origin::enter(origin);
        let poll = future.as_mut().poll(cx);
        origin = current_origin();
        poll
    }).await
}
`

func (e *emitter) localFunctionType(v *ir.Var, f *ir.Function) string {
	if v.CloneCallback {
		return e.cloneCallbackType(f)
	}
	if v.Awaitable {
		return e.awaitableBox(f, f.Mode, v.AwaitableSend, true)
	}
	return strings.TrimSuffix(e.functionObjectType(f, v.ThreadSafe), ">") + " + '_>"
}
