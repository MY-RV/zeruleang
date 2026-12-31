package rust

import (
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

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
		for _, v := range g.Captures {
			if keep := e.keepCapture(v); keep != "" {
				e.line("%s", keep)
			}
		}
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

func (e *emitter) yieldSupport() {
	for _, line := range strings.Split(strings.TrimSpace(yieldRuntime), "\n") {
		e.line("%s", line)
	}
}

func (e *emitter) yieldLoop(loop *ir.Loop, label string) {
	e.line("{")
	e.ind++
	cursor := e.fresh("cursor")
	binding := cursor
	if ir.FuncWaits(loop.Next) {
		binding = "mut " + cursor
	}
	e.line("match %s { %s => {", e.expr(loop.Iter, owned), binding)
	e.ind++
	index := ""
	if loop.Key != nil {
		index = e.fresh("index")
		e.line("let mut %s: usize = 0;", index)
	}
	e.line("%swhile let %s(%s) = %s {", label, e.some, loopBinding(loop.Var), e.cursorStep(cursor, loop.Next))
	if index != "" {
		e.ind++
		e.line("let %s: usize = %s;", loopBinding(loop.Key), index)
		e.line("%s += 1;", index)
		e.ind--
	}
	e.loopBody(loop)
	e.line("}")
	e.ind--
	e.line("} }")
	e.ind--
	e.line("}")
}

// Un next de zerulean devuelve (valor, terminado), incluso cuando el valor es nil.
func (e *emitter) cursorStep(cursor string, next *ir.Func) string {
	if next == nil {
		if !e.async {
			return e.blockOnCallback(cursor + ".next()")
		}
		return cursor + ".next().await"
	}
	call := cursor + "." + e.funcName(next) + "()"
	if next.Extension {
		call = e.extensionPath(next) + "::" + e.funcName(next) + "(&mut " + cursor + ")"
	}
	value := e.temp()
	return "match " + e.awaitCall(next, call) + " { (" + value + ", false) => " + e.some + "(" + value + "), _ => " + e.none + " }"
}

const yieldRuntime = `
struct YieldSlot<T> { value: Option<T> }
pub(crate) struct YieldSender<T> { slot: Arc<Mutex<YieldSlot<T>>> }
impl<T> YieldSender<T> {
    pub(crate) async fn emit(&self, value: T) {
        let mut value = Some(value);
        let mut offered = false;
        ::std::future::poll_fn(|_| {
            let mut slot = self.slot.lock().unwrap_or_else(|error| error.into_inner());
            if !offered { slot.value = value.take(); offered = true; Poll::Pending }
            else if slot.value.is_none() { Poll::Ready(()) }
            else { Poll::Pending }
        }).await
    }
}
trait YieldCursor<T>: Send + Sync {
    fn poll_next(&self, cx: &mut ::std::task::Context<'_>) -> Poll<Option<T>>;
}
struct YieldState<T, F> {
    slot: Arc<Mutex<YieldSlot<T>>>,
    future: Mutex<Option<Pin<Box<F>>>>,
}
impl<T, F> YieldCursor<T> for YieldState<T, F>
where T: Send, F: Future<Output = Result<(), Box<dyn ::std::any::Any + Send>>> + Send {
    fn poll_next(&self, cx: &mut ::std::task::Context<'_>) -> Poll<Option<T>> {
        let mut future = self.future.lock().unwrap_or_else(|error| error.into_inner());
        let Some(producer) = future.as_mut() else { return Poll::Ready(None); };
        let result = producer.as_mut().poll(cx);
        if let Some(value) = self.slot.lock().unwrap_or_else(|error| error.into_inner()).value.take() { return Poll::Ready(Some(value)); }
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
    pub(crate) fn new<F, Fut>(body: F) -> Self where T: Send, F: FnOnce(YieldSender<T>) -> Fut, Fut: Future<Output = ()> + Send + 'a {
        let slot = Arc::new(Mutex::new(YieldSlot { value: None }));
        let future = catch_future(body(YieldSender { slot: slot.clone() }));
        Self(Box::new(YieldState { slot, future: Mutex::new(Some(Box::pin(future))) }))
    }
    pub(crate) async fn next(&self) -> Option<T> {
        ::std::future::poll_fn(|cx| self.0.poll_next(cx)).await
    }
}
`
