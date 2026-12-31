package rust

import (
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/ir"
)

const cancelTokenType = "::zrrt::cancel::CancelToken"

func (e *emitter) cancelCall(x *ir.CancelCall, c ctx) string {
	code := cancelTokenType + "::new()"
	if x.Receiver != nil {
		code = "(" + e.readPlace(x.Receiver) + ")." + x.Name + "()"
	}
	return e.valueAdapt(code, x.Type(), c)
}

// Una espera puede durar más que el préstamo de su argumento. Conservar una
// manija propia también permite soltar el lugar antes de evaluar la otra opción.
func (e *emitter) cancelOptions(o ir.WaitOptions) string {
	return e.waitPair(o, false)
}

func (e *emitter) waitPair(o ir.WaitOptions, optional bool) string {
	token, timeout := e.none, e.none
	if o.Cancel != nil {
		token = cancelTokenType + "::clone(&(" + e.readPlace(o.Cancel) + "))"
		if optional {
			token = e.some + "(" + token + ")"
		}
	}
	if o.Timeout != nil {
		timeout = e.some + "(" + e.timeTicks(o.Timeout) + ")"
	}
	if o.CancelFirst {
		name := e.fresh("cancel")
		return "{ let " + name + " = " + token + "; (" + timeout + ", " + name + ") }"
	}
	return "(" + timeout + ", " + token + ")"
}

func (e *emitter) waitMethod(o ir.WaitOptions, extra string) string {
	if o.Cancel != nil {
		return "_cancel(" + e.cancelOptions(o) + extra + ")"
	}
	return "_timeout(" + e.expr(o.Timeout, owned) + extra + ")"
}

func (e *emitter) cancelSupport() {
	code := cancelWaitRuntime
	deadline := ""
	if e.usesTimedWait {
		deadline = "\n            if let Some(ns) = timeout { return self.timed_result(Time::new(ns), deliver).await; }"
	} else {
		e.runtimeLines(taskListenerRuntime)
	}
	if e.usesSharedTasks {
		code += cancelSharedRuntime
	}
	e.runtimeLines(strings.NewReplacer("$ERROR", "super::"+e.errorType, "$DEADLINE", deadline).Replace(code))
}

const cancelWaitRuntime = `
type CancelOptions = (Option<i128>, ::zrrt::cancel::CancelToken);
impl<T> Task<T> {
    pub(crate) async fn wait_cancel(&self, options: CancelOptions, extract: fn(&mut Option<T>) -> Option<T>) -> Result<T, $ERROR> {
        self.cancel_result(options, ` + taskDelivery + `).await
    }
    async fn cancel_result<U>(&self, (timeout, token): CancelOptions, mut deliver: impl FnMut(&mut State<T>) -> Option<Result<U, $ERROR>>) -> Result<U, $ERROR> {
        token.__zr_wait(async {$DEADLINE
            let mut listener = TimedListener { task: self, wake: None };
            ::std::future::poll_fn(|cx| {
                let mut state = self.state.lock().unwrap();
                state.observed = true;
                if let Some(result) = deliver(&mut state) { return Poll::Ready(result); }
                listener.listen(&mut state, cx);
                Poll::Pending
            }).await
        }).await.unwrap_or_else(|msg| Err($ERROR::from(msg.to_owned())))
    }
}
`

const cancelSharedRuntime = `
impl<T> Task<T> {
    pub(crate) async fn wait_shared_cancel(&self, options: CancelOptions) -> Result<::zrrt::refs::IRef<T>, $ERROR> {
        self.cancel_result(options, |state| self.publish(state)).await
    }
}
`

// Solo Async:until fuera de lock sondea su condición con Timer. El aviso
// despierta directamente la tarea aunque aún falte para el siguiente sondeo.
func (e *emitter) untilSupport() {
	const timer = "Timer::at(deadline.map_or(next_check, |at| next_check.min(at)))"
	options, setup, sleep := "timeout: Option<Time>", "", timer+".await;"
	if e.usesCancelUntil {
		options = "(ns, cancel): (Option<i128>, Option<" + cancelTokenType + ">)"
		setup = "\n    let timeout = ns.map(Time::new);"
		sleep = `let timer = ` + timer + `;
            if let Some(token) = &cancel {
                if let Err(msg) = token.__zr_wait(timer).await { raise($ERROR::from(msg.to_owned())); }
            } else {
                timer.await;
            }`
		sleep = strings.ReplaceAll(sleep, "$ERROR", "super::"+e.errorType)
	}
	e.runtimeLines(strings.NewReplacer("$OPTIONS", options, "$SETUP", setup, "$SLEEP", sleep).Replace(untilRuntime))
}
