package rust

import (
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

func (e *emitter) sharedTaskJoin(x *ir.TaskJoin, c ctx) string {
	code := "(" + e.expr(x.X, natural) + ").wait_shared"
	if x.Timeout != nil {
		code += "_timeout(" + e.expr(x.Timeout, owned) + ")"
	} else {
		code += "()"
	}
	code += ".await"
	if x.SharedResult == ir.Void {
		code += ".map(|_| ())"
	}
	return e.valueAdapt(code, x.Type(), c)
}

func (e *emitter) sharedTaskSupport() {
	runtime := sharedTaskRuntime
	message := e.errorMessageImpl(false)
	if e.usesDefer && e.errorWaits() {
		message += "\n    fn __zr_report(&self) -> String { self.0.as_ref().__zr_report() }"
	}
	if e.usesTimedWait {
		runtime += timedSharedTaskRuntime
	}
	e.runtimeLines(strings.NewReplacer(
		"$ERROR", "super::"+e.errorType, "$TRAIT", "super::"+e.errorTrait,
		"$CLONE", e.errorClone, "$VIEW_MUT", e.errorViews[1], "$VIEW", e.errorViews[0],
		"$MESSAGE", message,
	).Replace(runtime))
}

const sharedTaskRuntime = `
// Cada espera recibe una fachada del mismo error. No se ejecuta el clon
// del tipo que lo produjo.
#[derive(Clone)]
struct SharedFailure(Arc<dyn $TRAIT>);
impl $TRAIT for SharedFailure {
    fn $CLONE(&self) -> $ERROR { Box::new(self.clone()) }
    fn $VIEW(&self) -> &dyn $TRAIT { self }
    fn $VIEW_MUT(&mut self) -> &mut dyn $TRAIT { self }
    $MESSAGE
}
type Publication<T> = Result<::zrrt::refs::IRef<T>, SharedFailure>;
fn deliver<T>(value: &Publication<T>) -> Result<::zrrt::refs::IRef<T>, $ERROR> {
    value.clone().map_err(|error| Box::new(error) as $ERROR)
}
impl<T> Task<T> {
    // La primera espera que llega a tiempo publica bajo el mismo mutex
    // que complete, aunque la tarea terminara antes de crear el iref.
    fn publish(&self, state: &mut State<T>) -> Option<Result<::zrrt::refs::IRef<T>, $ERROR>> {
        let slot = state.value.as_mut()?;
        let result = self.published.get_or_init(|| match ::std::mem::replace(slot, Ok(None)) {
            Ok(Some(value)) => Ok(::zrrt::refs::IRef::__zr_new(value)),
            Ok(None) => Err(SharedFailure(Arc::from($ERROR::from("el resultado de la tarea ya fue retirado".to_owned())))),
            Err(error) => Err(SharedFailure(Arc::from(error))),
        });
        Some(deliver(result))
    }
    pub(crate) async fn wait_shared(&self) -> Result<::zrrt::refs::IRef<T>, $ERROR> {
        if let Some(result) = self.published.get() { return deliver(result); }
        ::std::future::poll_fn(|cx| {
            let mut state = self.state.lock().unwrap();
            state.observed = true;
            match self.publish(&mut state) {
                Some(result) => Poll::Ready(result),
                None => { listen(&mut state, cx); Poll::Pending }
            }
        }).await
    }
}
`

const timedSharedTaskRuntime = `
impl<T> Task<T> {
    pub(crate) async fn wait_shared_timeout(&self, duration: Time) -> Result<::zrrt::refs::IRef<T>, $ERROR> {
        self.timed_result(duration, |state| self.publish(state)).await
    }
}
`
