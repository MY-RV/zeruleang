package rust

import (
	"fmt"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

func (e *emitter) timeCall(x *ir.TimeCall, c ctx) string {
	var code string
	switch x.T {
	case ir.Instant:
		code = "crate::zr_rt::Instant::new(crate::zr_rt::boot_nanos())"
	case ir.DateTime:
		code = "crate::zr_rt::DateTime::new(crate::zr_rt::unix_nanos())"
	case ir.Time:
		if x.X.Type() == ir.U128 {
			code = e.mulTimeU128(fmt.Sprintf("%di128", x.Unit), e.expr(x.X, natural))
		} else {
			code = e.timeInteger(x.X)
			if x.Unit != 1 {
				code = e.intBinary(ir.I128, "*", code, fmt.Sprintf("%di128", x.Unit))
			}
		}
		code = "crate::zr_rt::Time::new(" + code + ")"
	default:
		code = e.timeTicks(x.X)
		if x.Unit != 1 {
			code = fmt.Sprintf("%s.div_euclid(%di128)", code, x.Unit)
		}
	}
	return e.valueAdapt(code, x.T, c)
}

func (e *emitter) timeInteger(x ir.Expr) string {
	code := e.expr(x, natural)
	if x.Type() == ir.I128 {
		return "(" + code + ")"
	}
	return "((" + code + ") as i128)"
}

func (e *emitter) timeTicks(x ir.Expr) string {
	return "(" + e.expr(x, natural) + ").ticks()"
}

func (e *emitter) timeBinary(x *ir.Binary, c ctx) string {
	left := e.timeTicks(x.X)
	var code string
	switch {
	case ir.IsTime(x.Y.Type()):
		code = e.intBinary(ir.I128, x.Op, left, e.timeTicks(x.Y))
	case x.Y.Type() == ir.U128:
		right := e.expr(x.Y, natural)
		if x.Op == "/" {
			code = "crate::zr_rt::div_time_u128(" + left + ", " + right + ")"
		} else {
			code = e.mulTimeU128(left, right)
		}
	default:
		code = e.intBinary(ir.I128, x.Op, left, e.timeInteger(x.Y))
	}
	if isCmp(x.Op) {
		return "(" + code + ")"
	}
	return e.valueAdapt(e.rustType(x.T, false)+"::new("+code+")", x.T, c)
}

func (e *emitter) taskSleep(x *ir.TaskSleep, c ctx) string {
	fn := "sleep_async"
	if x.Thread {
		fn = "sleep_thread"
	}
	code := "crate::zr_rt::" + fn + "(" + e.expr(x.Duration, owned) + ")"
	return e.valueAdapt(code, x.Type(), c)
}

func (e *emitter) taskUntil(x *ir.TaskUntil, c ctx) string {
	condition := e.expr(x.Condition, owned)
	timeout := "::std::option::Option::None"
	if e.usesCancelUntil {
		timeout = e.waitPair(x.WaitOptions, true)
	} else if x.Timeout != nil {
		timeout = "::std::option::Option::Some(" + e.expr(x.Timeout, owned) + ")"
	}
	code := "crate::zr_rt::until(" + condition + ", " + timeout + ")"
	return e.valueAdapt(code, x.Type(), c)
}

func (e *emitter) interruptibleTaskJoin(x *ir.TaskJoin, c ctx) string {
	extract := "::std::option::Option::take"
	if x.Repeat {
		extract = "|value| *value"
	}
	code := "(" + e.expr(x.X, natural) + ").wait" + e.waitMethod(x.WaitOptions, ", "+extract) + ".await"
	return e.valueAdapt(code, x.Type(), c)
}

func (e *emitter) timeSupport() {
	if e.usesTime {
		for _, typ := range []*ir.TimeType{ir.Time, ir.Instant, ir.DateTime} {
			e.runtimeLines(strings.ReplaceAll(timeValueRuntime, "$TYPE", typ.String()))
		}
	}
	if e.usesMonotonic || e.usesAsyncSleep || e.usesTimedWait || e.usesUntil {
		e.runtimeLines(monotonicTimeRuntime)
	}
	if e.usesMonotonic {
		e.runtimeLines(bootTimeRuntime)
	}
	if e.usesCalendar {
		e.runtimeLines(calendarTimeRuntime)
	}
	if e.usesWideTimeInt {
		e.runtimeLines(wideTimeIntRuntime)
		if e.usesChecked {
			e.runtimeLines(checkedWideTimeIntRuntime)
		}
	}
	if e.usesThreadSleep || e.usesAsyncSleep || e.usesTimedWait || e.usesUntil {
		e.runtimeLines(sleepStepRuntime)
	}
	if e.usesThreadSleep {
		e.runtimeLines(threadSleepRuntime)
	}
}

func (e *emitter) taskTimeSupport() {
	if e.usesAsyncSleep || e.usesTimedWait || e.usesUntil {
		e.runtimeLines(timerRuntime)
	}
	if e.usesAsyncSleep {
		e.runtimeLines(asyncSleepRuntime)
	}
	if e.usesTimedWait || e.usesUntil {
		e.runtimeLines(strings.ReplaceAll(timeoutErrorRuntime, "$ERROR", "super::"+e.errorType))
	}
	if e.usesTimedWait {
		e.runtimeLines(strings.ReplaceAll(timedWaitRuntime, "$ERROR", "super::"+e.errorType))
	}
	if e.usesCancelWait {
		e.cancelSupport()
	}
	if e.usesUntil {
		e.untilSupport()
	}
}

const timeValueRuntime = `
#[repr(packed(8))]
pub(super) struct $TYPE(i128);
impl $TYPE {
    pub(super) fn new(ticks: i128) -> Self { Self(ticks) }
    pub(super) fn ticks(&self) -> i128 { self.0 }
}
impl Clone for $TYPE {
    fn clone(&self) -> Self { Self::new(self.ticks()) }
}
impl PartialEq for $TYPE {
    fn eq(&self, other: &Self) -> bool { self.ticks() == other.ticks() }
}
impl Eq for $TYPE {}
impl PartialOrd for $TYPE {
    fn partial_cmp(&self, other: &Self) -> Option<::std::cmp::Ordering> { Some(self.cmp(other)) }
}
impl Ord for $TYPE {
    fn cmp(&self, other: &Self) -> ::std::cmp::Ordering { self.ticks().cmp(&other.ticks()) }
}
`

const monotonicTimeRuntime = `
pub(super) fn monotonic_nanos() -> u128 {
    static ORIGIN: ::std::sync::OnceLock<::std::time::Instant> = ::std::sync::OnceLock::new();
    ORIGIN.get_or_init(::std::time::Instant::now).elapsed().as_nanos()
}
`

// Instant cuenta desde el arranque de la máquina. Linux publica ese tiempo en
// /proc/uptime, en centésimas; se lee una vez y desde ahí avanza el reloj
// monotónico. Donde no exista, cuenta desde la primera consulta.
const bootTimeRuntime = `
pub(super) fn boot_nanos() -> i128 {
    static OFFSET: ::std::sync::OnceLock<i128> = ::std::sync::OnceLock::new();
    let offset = *OFFSET.get_or_init(|| {
        let now = monotonic_nanos() as i128;
        let uptime = ::std::fs::read_to_string("/proc/uptime").ok()
            .and_then(|text| text.split_whitespace().next()?.parse::<f64>().ok());
        uptime.map_or(0, |seconds| (seconds * 1e9) as i128 - now)
    });
    offset + monotonic_nanos() as i128
}
`

const calendarTimeRuntime = `
pub(super) fn unix_nanos() -> i128 {
    use ::std::time::SystemTime;
    match SystemTime::now().duration_since(SystemTime::UNIX_EPOCH) {
        Ok(delta) => delta.as_nanos() as i128,
        Err(error) => -(error.duration().as_nanos() as i128),
    }
}
`

const wideTimeIntRuntime = `
pub(super) fn mul_time_u128(value: i128, factor: u128) -> i128 {
    if factor <= i128::MAX as u128 { return value * factor as i128; }
    if value == 0 { return 0; }
    if value == -1 && factor == i128::MIN.unsigned_abs() { return i128::MIN; }
    // Force the same checked overflow / wrapping as i128 arithmetic while
    // retaining the factor's low bits for the wrapping product.
    let low_bits = factor as i128 - i128::MIN;
    (i128::MAX + low_bits + 1).wrapping_mul(value)
}
pub(super) fn div_time_u128(value: i128, divisor: u128) -> i128 {
    if divisor <= i128::MAX as u128 { return value / divisor as i128; }
    if value == i128::MIN && divisor == value.unsigned_abs() { -1 } else { 0 }
}
`

const sleepStepRuntime = `
fn sleep_step(nanos: u128) -> ::std::time::Duration {
    // Bound individual OS waits while preserving the full i128 delay.
    ::std::time::Duration::from_nanos(nanos.min(86_400_000_000_000) as u64)
}
`

const threadSleepRuntime = `
pub(super) fn sleep_thread(duration: Time) {
    let mut remaining = duration.ticks().max(0) as u128;
    while remaining != 0 {
        let step = sleep_step(remaining);
        ::std::thread::sleep(step);
        remaining -= step.as_nanos();
    }
}
`

const timerRuntime = `
type TimerKey = (u128, u64);
#[derive(Default)]
struct TimerQueue {
    entries: ::std::collections::BTreeMap<TimerKey, Waker>,
    next: u64,
}
struct Timers {
    pending: Arc<Mutex<TimerQueue>>,
    worker: ::std::thread::Thread,
}
fn timers() -> &'static Timers {
    static TIMERS: OnceLock<Timers> = OnceLock::new();
    TIMERS.get_or_init(|| {
        let pending = Arc::new(Mutex::new(TimerQueue::default()));
        let queue = pending.clone();
        let worker = ::std::thread::spawn(move || run_timers(queue));
        Timers { pending, worker: worker.thread().clone() }
    })
}
fn run_timers(queue: Arc<Mutex<TimerQueue>>) {
    loop {
        let mut pending = queue.lock().unwrap();
        let Some((&first, _)) = pending.entries.first_key_value() else {
            drop(pending);
            ::std::thread::park();
            continue;
        };
        let remaining = first.0.saturating_sub(monotonic_nanos());
        if remaining != 0 {
            drop(pending);
            ::std::thread::park_timeout(sleep_step(remaining));
            continue;
        }
        let waker = pending.entries.remove(&first).unwrap();
        drop(pending);
        waker.wake();
    }
}
struct Timer { at: u128, key: Option<TimerKey> }
impl Timer {
    fn new(duration: Time) -> Self {
        Self::at(monotonic_nanos() + duration.ticks().max(0) as u128)
    }
    fn at(at: u128) -> Self { Self { at, key: None } }
}
impl Future for Timer {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if monotonic_nanos() >= self.at { return Poll::Ready(()); }
        let service = timers();
        let mut pending = service.pending.lock().unwrap();
        if let Some(key) = self.key {
            let Some(waker) = pending.entries.get_mut(&key) else { return Poll::Ready(()); };
            waker.clone_from(cx.waker());
        } else {
            let key = (self.at, pending.next);
            pending.next = pending.next.wrapping_add(1);
            pending.entries.insert(key, cx.waker().clone());
            self.key = Some(key);
            service.worker.unpark();
        }
        Poll::Pending
    }
}
impl Drop for Timer {
    fn drop(&mut self) {
        if let Some(key) = self.key {
            let service = timers();
            let waker = service.pending.lock().unwrap().entries.remove(&key);
            if waker.is_some() { service.worker.unpark(); }
        }
    }
}
`

const asyncSleepRuntime = `
pub(super) fn sleep_async(duration: Time) -> Task<()> {
    let timer = Timer::new(duration);
    spawn(move || async move { timer.await; })
}
`

const timeoutErrorRuntime = `
fn timeout_error() -> $ERROR { $ERROR::from("se acabó el tiempo".to_owned()) }
`

const taskListenerRuntime = `
// Give each timed wait its own registration, so cancellation can remove it
// without removing another wait that happens to have the same executor waker.
struct TimedWake(Mutex<Waker>);
impl ::std::task::Wake for TimedWake {
    fn wake(self: Arc<Self>) { self.wake_by_ref(); }
    fn wake_by_ref(self: &Arc<Self>) {
        let waker = self.0.lock().unwrap().clone();
        waker.wake();
    }
}
struct TimedListener<'a, T> {
    task: &'a Task<T>,
    wake: Option<(Arc<TimedWake>, Waker)>,
}
impl<T> TimedListener<'_, T> {
    fn listen(&mut self, state: &mut State<T>, cx: &Context<'_>) {
        if let Some((signal, _)) = &self.wake {
            signal.0.lock().unwrap().clone_from(cx.waker());
        } else {
            let signal = Arc::new(TimedWake(Mutex::new(cx.waker().clone())));
            let waker = Waker::from(signal.clone());
            state.wakers.push(waker.clone());
            self.wake = Some((signal, waker));
        }
    }
}
impl<T> Drop for TimedListener<'_, T> {
    fn drop(&mut self) {
        if let Some((_, waker)) = &self.wake {
            self.task.state.lock().unwrap().wakers.retain(|entry| !entry.will_wake(waker));
        }
    }
}
`

const taskDelivery = `|state| match state.value.as_mut()? {
            Ok(value) => Some(extract(value).ok_or_else(|| $ERROR::from("el resultado de la tarea ya fue retirado".to_owned()))),
            Err(error) => Some(Err(error.clone())),
        }`

const timedWaitRuntime = taskListenerRuntime + `impl<T> Task<T> {
    pub(crate) async fn wait_timeout(&self, duration: Time, extract: fn(&mut Option<T>) -> Option<T>) -> Result<T, $ERROR> {
        self.timed_result(duration, ` + taskDelivery + `).await
    }
    async fn timed_result<U>(&self, duration: Time, mut deliver: impl FnMut(&mut State<T>) -> Option<Result<U, $ERROR>>) -> Result<U, $ERROR> {
        let mut timer = Timer::new(duration);
        let mut listener = TimedListener { task: self, wake: None };
        ::std::future::poll_fn(|cx| {
            let mut state = self.state.lock().unwrap();
            state.observed = true;
            // Waking the caller can lag both events. Check which came first
            // before extracting the value, including an immediate deadline.
            if state.finished_at <= timer.at {
                if let Some(result) = deliver(&mut state) { return Poll::Ready(result); }
            }
            if Pin::new(&mut timer).poll(cx).is_ready() { return Poll::Ready(Err(timeout_error())); }
            listener.listen(&mut state, cx);
            Poll::Pending
        }).await
    }
}
`

const untilRuntime = `
pub(super) fn until(mut condition: impl FnMut() -> bool + Send + 'static, $OPTIONS) -> Task<()> {$SETUP
    let started = monotonic_nanos();
    let deadline = timeout.map(|duration| started + duration.ticks().max(0) as u128);
    let immediate = deadline == Some(started);
    spawn(move || async move {
        loop {
            if !immediate && deadline.is_some_and(|at| monotonic_nanos() > at) { raise(timeout_error()); }
            if condition() { return; }
            let now = monotonic_nanos();
            if deadline.is_some_and(|at| now >= at) { raise(timeout_error()); }
            let next_check = now + 1_000_000;
            $SLEEP
        }
    })
}
`
