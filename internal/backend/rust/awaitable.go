package rust

import (
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

func callbackTuple(parts []string) string {
	if len(parts) == 0 {
		return "()"
	}
	return "(" + strings.Join(parts, ", ") + ",)"
}

func (e *emitter) awaitableBound(f *ir.Function, mode string) string {
	trait := "Arrow"
	switch mode {
	case "&":
		trait = "ArrowMut"
	case "*":
		trait = "ArrowOnce"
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
	return binder + "crate::zr_rt::" + trait + "<" + args + ", " + e.rustType(f.Ret, false) + ">"
}

func (e *emitter) awaitableBox(f *ir.Function, mode string, local bool) string {
	bound := e.awaitableBound(f, mode) + " + Send + Sync"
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
	var names, ps []string
	for _, p := range x.T.Params {
		name := e.fresh("arg")
		names = append(names, name)
		ps = append(ps, name+": "+e.paramType(p))
	}
	call := "(" + e.functionReference(x) + ")(" + strings.Join(names, ", ") + ")"
	return "(::std::boxed::Box::new(async move |" + e.awaitableParameters(x.T.Params, ps) + "| { " + call + " }) as " + e.awaitableBox(x.T, x.T.Mode, true) + ")"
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

// This is the only synchronous entry to execute from generated Zerulean code.
// Without such a bridge, thread-local futures can safely share a worker.
func (e *emitter) blockOnCallback(future string) string {
	e.syncCallbacks = true
	return "crate::zr_rt::execute(" + future + ")"
}

const awaitableRuntime = `
type ArrowFuture<'a, R> = Pin<Box<dyn Future<Output = R> + 'a>>;
// AsyncFn lends its captures to each call. Erase that future, preserving the
// same lifetime as the argument reborrows and the borrow of the callable.
pub(crate) trait ArrowOnce<A, R> {
    fn call_once<'a>(self: Box<Self>, args: A) -> ArrowFuture<'a, R> where Self: 'a, A: 'a, R: 'a;
}
pub(crate) trait ArrowMut<A, R>: ArrowOnce<A, R> {
    fn call_mut<'a>(&'a mut self, args: A) -> ArrowFuture<'a, R> where A: 'a, R: 'a;
}
pub(crate) trait Arrow<A, R>: ArrowMut<A, R> {
    fn call<'a>(&'a self, args: A) -> ArrowFuture<'a, R> where A: 'a, R: 'a;
}
impl<A, R, F: ::std::ops::AsyncFnOnce(A) -> R> ArrowOnce<A, R> for F {
    fn call_once<'a>(self: Box<Self>, args: A) -> ArrowFuture<'a, R> where Self: 'a, A: 'a, R: 'a {
        Box::pin(async move { (*self)(args).await })
    }
}
impl<A, R, F: ::std::ops::AsyncFnMut(A) -> R> ArrowMut<A, R> for F {
    fn call_mut<'a>(&'a mut self, args: A) -> ArrowFuture<'a, R> where A: 'a, R: 'a {
        Box::pin(async move { self(args).await })
    }
}
impl<A, R, F: ::std::ops::AsyncFn(A) -> R> Arrow<A, R> for F {
    fn call<'a>(&'a self, args: A) -> ArrowFuture<'a, R> where A: 'a, R: 'a {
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
	if v.Awaitable {
		return e.awaitableBox(f, f.Mode, true)
	}
	return strings.TrimSuffix(e.functionObjectType(f, v.ThreadSafe), ">") + " + '_>"
}

// A generator can move between workers between yields. At its boundary, drive
// calls with a thread-local erased future to completion before yielding again.
func callbackFutures(p *ir.Program) map[*ir.Func]bool {
	local := map[*ir.Func]bool{}
	for changed := true; changed; {
		changed = false
		for _, f := range p.Funcs {
			if local[f] || !ir.FuncWaits(f) {
				continue
			}
			ir.Walk(f.Body, func(node any) bool {
				switch x := node.(type) {
				case *ir.Task, *ir.Generator, *ir.Arrow:
					return false
				case *ir.Invoke:
					local[f] = local[f] || x.Waits
				case *ir.Call:
					local[f] = local[f] || local[baseFunc(x.Func)]
				case *ir.Stringify:
					local[f] = local[f] || local[baseFunc(x.Method)]
				}
				return !local[f]
			})
			changed = changed || local[f]
		}
	}
	return local
}
