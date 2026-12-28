package rust

import (
	"fmt"
	"strings"

	"github.com/my-rv/zeruleang/internal/ir"
)

func (e *emitter) timeCall(x *ir.TimeCall, c ctx) string {
	var code string
	switch {
	case x.T == ir.Instant:
		code = "crate::zr_rt::Instant::new(crate::zr_rt::boot_nanos())"
	case ir.IsTime(x.T) && x.X == nil:
		code = "crate::zr_rt::DateTime::new(crate::zr_rt::unix_nanos())"
	case ir.IsTime(x.T):
		if x.X.Type() == ir.U128 {
			code = e.mulTimeU128(fmt.Sprintf("%di128", x.Unit), e.expr(x.X, natural))
		} else {
			code = e.timeInteger(x.X)
			if x.Unit != 1 {
				code = e.intBinary(ir.I128, "*", code, fmt.Sprintf("%di128", x.Unit))
			}
		}
		code = "crate::zr_rt::" + x.T.String() + "::new(" + code + ")"
	default:
		code = e.timeTicks(x.X)
		if x.Unit != 1 {
			code = fmt.Sprintf("%s.div_euclid(%di128)", code, x.Unit)
		}
		if x.Cycle != 0 {
			code = fmt.Sprintf("(%s.rem_euclid(%di128) as i32)", code, x.Cycle)
		}
	}
	return e.valueAdapt(code, x.T, c)
}

func (e *emitter) dateCall(x *ir.DateCall, c ctx) string {
	const module = "crate::zr_rt::dates::"
	var code string
	switch x.Name {
	case "from", "parse":
		var args []string
		for _, arg := range x.Args {
			if x.Name == "parse" {
				args = append(args, "&("+e.textView(arg)+")[..]")
			} else {
				args = append(args, e.timeInteger(arg))
			}
		}
		if x.Name == "from" {
			args = []string{"[" + strings.Join(args, ", ") + "]"}
		}
		code = module + x.Name + "(" + strings.Join(args, ", ") + ").map(crate::zr_rt::DateTime::new).map_err(" + e.errorName() + "::from)"
	case "addMonths", "addYears":
		n := e.timeInteger(x.Args[0])
		if x.Name == "addYears" {
			n = "12 * " + n
		}
		code = fmt.Sprintf("crate::zr_rt::DateTime::new(%sadd_months(%s, %s, %t))", module, e.timeTicks(x.X), n, x.Carry)
	default:
		name := map[string]string{"years": "years", "months": "months", "days": "days", "yearDays": "year_days", "totalMonths": "total_months", "totalYears": "total_years"}[x.Name]
		code = module + name + "(" + e.timeTicks(x.X) + ")"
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
	if e.usesDates {
		e.runtimeLines(datesRuntime)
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

// El calendario gregoriano de hoy, también hacia atrás. Los días se cuentan
// desde 1970 y el año empieza en marzo, así febrero queda al final. No hace
// falta ninguna tabla: 400 años son 146 097 días justos.
const datesRuntime = `
pub(super) mod dates {
    const DAY: i128 = 86_400_000_000_000;
    fn civil(days: i128) -> (i128, i128, i128) {
        let z = days + 719_468;
        let cycle = z.div_euclid(146_097);
        let d = z.rem_euclid(146_097);
        let a = (d - d / 1_460 + d / 36_524 - d / 146_096) / 365;
        let n = d - (365 * a + a / 4 - a / 100);
        let m = (5 * n + 2) / 153;
        let month = if m < 10 { m + 3 } else { m - 9 };
        (a + cycle * 400 + (month <= 2) as i128, month, n - (153 * m + 2) / 5 + 1)
    }
    fn days_from(year: i128, month: i128, day: i128) -> i128 {
        let a = year - (month <= 2) as i128;
        let m = if month <= 2 { month + 9 } else { month - 3 };
        365 * a + a.div_euclid(4) - a.div_euclid(100) + a.div_euclid(400) + (153 * m + 2) / 5 + day - 719_469
    }
    fn month_len(year: i128, month: i128) -> i128 {
        if month != 2 { return 30 + (month + month / 8) % 2; }
        28 + (year.rem_euclid(4) == 0 && (year.rem_euclid(100) != 0 || year.rem_euclid(400) == 0)) as i128
    }
    pub(crate) fn years(ticks: i128) -> i64 { i64::try_from(civil(ticks.div_euclid(DAY)).0).expect("el año no cabe en un i64") }
    pub(crate) fn months(ticks: i128) -> i32 { civil(ticks.div_euclid(DAY)).1 as i32 }
    pub(crate) fn days(ticks: i128) -> i32 { civil(ticks.div_euclid(DAY)).2 as i32 }
    pub(crate) fn year_days(ticks: i128) -> i32 {
        let days = ticks.div_euclid(DAY);
        (days - days_from(civil(days).0, 1, 1) + 1) as i32
    }
    pub(crate) fn total_months(ticks: i128) -> i128 {
        let (year, month, _) = civil(ticks.div_euclid(DAY));
        (year - 1970) * 12 + month - 1
    }
    pub(crate) fn total_years(ticks: i128) -> i128 { civil(ticks.div_euclid(DAY)).0 - 1970 }
    pub(crate) fn add_months(ticks: i128, count: i128, carry: bool) -> i128 {
        let (year, month, day) = civil(ticks.div_euclid(DAY));
        let index = year * 12 + month - 1 + count;
        let (year, month) = (index.div_euclid(12), index.rem_euclid(12) + 1);
        let day = if carry { day } else { day.min(month_len(year, month)) };
        days_from(year, month, 1).checked_add(day - 1).and_then(|days| days.checked_mul(DAY))
            .and_then(|date| date.checked_add(ticks.rem_euclid(DAY))).expect("la fecha queda fuera de rango")
    }
    pub(crate) fn from(parts: [i128; 9]) -> Result<i128, String> {
        let [year, month, day, rest @ ..] = parts;
        if !(1..=12).contains(&month) { return Err(format!("el mes {month} no existe; va de 1 a 12")); }
        let len = month_len(year, month);
        if !(1..=len).contains(&day) { return Err(format!("el día {day} no existe: el mes {month} de {year} tiene {len}")); }
        let mut time = 0;
        for (value, (name, top)) in rest.into_iter().zip([("hour", 24), ("minute", 60), ("second", 60), ("milli", 1000), ("micro", 1000), ("nano", 1000)]) {
            if !(0..top).contains(&value) { return Err(format!("{name} va de 0 a {}; llegó {value}", top - 1)); }
            time = time * top + value;
        }
        days_from(year, month, day).checked_mul(DAY).and_then(|date| date.checked_add(time)).ok_or_else(|| "la fecha queda fuera de rango".to_owned())
    }
    pub(crate) fn parse(text: &str) -> Result<i128, String> {
        parse_iso(text.as_bytes()).unwrap_or_else(|| Err(format!("\"{text}\" no es una fecha; se espera 2026-12-28T22:24:00Z")))
    }
    fn digits(input: &mut &[u8], min: usize, max: usize) -> Option<i128> {
        let count = input.iter().take(max).take_while(|b| b.is_ascii_digit()).count();
        if count < min { return None; }
        let (head, tail) = input.split_at(count);
        *input = tail;
        Some(head.iter().fold(0, |n, b| n * 10 + (b - b'0') as i128))
    }
    fn skip(input: &mut &[u8], byte: u8) -> Option<()> {
        *input = input.strip_prefix(&[byte])?;
        Some(())
    }
    // None significa que la forma no es la de una fecha. Una fecha bien escrita
    // que no existe da su propio error.
    fn parse_iso(mut input: &[u8]) -> Option<Result<i128, String>> {
        let input = &mut input;
        let sign = match input.first()? { b'-' => -1, b'+' => 1, _ => 0 };
        if sign != 0 { *input = &input[1..]; }
        let year = digits(input, 4, if sign == 0 { 4 } else { 12 })? * if sign < 0 { -1 } else { 1 };
        skip(input, b'-')?;
        let month = digits(input, 2, 2)?;
        skip(input, b'-')?;
        let mut parts = [year, month, digits(input, 2, 2)?, 0, 0, 0, 0, 0, 0];
        let mut offset = 0;
        if !input.is_empty() {
            if !matches!(input[0], b'T' | b't' | b' ') { return None; }
            *input = &input[1..];
            parts[3] = digits(input, 2, 2)?;
            skip(input, b':')?;
            parts[4] = digits(input, 2, 2)?;
            if skip(input, b':').is_some() {
                parts[5] = digits(input, 2, 2)?;
                if skip(input, b'.').is_some() {
                    let before = input.len();
                    let value = digits(input, 1, 9)? * 10i128.pow(9 - (before - input.len()) as u32);
                    (parts[6], parts[7], parts[8]) = (value / 1_000_000, value / 1000 % 1000, value % 1000);
                }
            }
            match input.first() {
                None => {}
                Some(b'Z' | b'z') => *input = &input[1..],
                Some(mark @ (b'+' | b'-')) => {
                    let mark = if *mark == b'-' { -1 } else { 1 };
                    *input = &input[1..];
                    let hours = digits(input, 2, 2)?;
                    skip(input, b':')?;
                    let minutes = digits(input, 2, 2)?;
                    if hours > 23 || minutes > 59 { return None; }
                    offset = mark * (hours * 60 + minutes) * 60_000_000_000;
                }
                Some(_) => return None,
            }
            if !input.is_empty() { return None; }
        }
        Some(from(parts).and_then(|date| date.checked_sub(offset).ok_or_else(|| "la fecha queda fuera de rango".to_owned())))
    }
    pub(crate) fn write(ticks: i128, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        let (year, month, day) = civil(ticks.div_euclid(DAY));
        let time = ticks.rem_euclid(DAY);
        let (seconds, nanos) = (time / 1_000_000_000, time % 1_000_000_000);
        if (0..=9999).contains(&year) { write!(f, "{year:04}")?; } else { write!(f, "{year:+05}")?; }
        write!(f, "-{month:02}-{day:02}T{:02}:{:02}:{:02}", seconds / 3600, seconds / 60 % 60, seconds % 60)?;
        if nanos == 0 { } else if nanos % 1_000_000 == 0 { write!(f, ".{:03}", nanos / 1_000_000)?; }
        else if nanos % 1000 == 0 { write!(f, ".{:06}", nanos / 1000)?; } else { write!(f, ".{nanos:09}")?; }
        f.write_str("Z")
    }
}
impl ::std::fmt::Display for DateTime {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { dates::write(self.ticks(), f) }
}
`
