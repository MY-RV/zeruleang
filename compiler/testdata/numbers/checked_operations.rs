#![forbid(unsafe_code)]
// Generado por zer desde checked_operations.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

pub(crate) trait ZrErrorTrait: 'static {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait>;
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait;
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait;
    fn __zr_report(&self) -> ::std::string::String { self.errmsg() }
    fn errmsg(&self) -> String;
}
impl ::std::clone::Clone for ::std::boxed::Box<dyn ZrErrorTrait> {
    fn clone(&self) -> Self { self.__zr_clone_error() }
}
impl ZrErrorTrait for ::std::boxed::Box<dyn ZrErrorTrait> {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait> { ZrErrorTrait::__zr_clone_error(&**self) }
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait { &**self }
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait { &mut **self }
    fn errmsg(&self) -> String { ZrErrorTrait::errmsg(&**self) }
}
pub(crate) type ZrError = ::std::boxed::Box<dyn ZrErrorTrait>;
#[derive(Clone)]
struct ZrBasicError(String);
impl ZrErrorTrait for ZrBasicError {
    fn __zr_clone_error(&self) -> ZrError { ::std::boxed::Box::new(self.clone()) }
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait { self }
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait { self }
    fn errmsg(&self) -> String { self.0.clone() }
}
impl ::std::convert::From<String> for ZrError {
    fn from(message: String) -> Self { ::std::boxed::Box::new(ZrBasicError(message)) }
}
impl ::std::fmt::Display for dyn ZrErrorTrait {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { f.write_str(&self.errmsg()) }
}
impl ::std::fmt::Debug for dyn ZrErrorTrait {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { ::std::fmt::Display::fmt(self, f) }
}

mod zr_rt {
    ::std::thread_local! {
        static CURRENT_ORIGIN: ::std::cell::Cell<Option<u64>> = const { ::std::cell::Cell::new(None) };
        static PANIC_ORIGIN: ::std::cell::Cell<Option<u64>> = const { ::std::cell::Cell::new(None) };
    }
    static NEXT_ORIGIN: ::std::sync::atomic::AtomicU64 = ::std::sync::atomic::AtomicU64::new(1);
    pub(super) fn origin() -> u64 { NEXT_ORIGIN.fetch_add(1, ::std::sync::atomic::Ordering::Relaxed) }
    ::std::thread_local! { static ARROW_ORIGIN: ::std::cell::Cell<Option<u64>> = const { ::std::cell::Cell::new(None) }; }
    pub(super) fn arrow_origin() -> Option<u64> { ARROW_ORIGIN.with(|c| c.take()) }
    pub(super) fn checked_arrow<T>(origin: u64, call: impl FnOnce() -> T) -> T {
        struct Restore(Option<u64>); impl Drop for Restore { fn drop(&mut self) { ARROW_ORIGIN.with(|c| c.set(self.0)); } }
        let _restore = Restore(ARROW_ORIGIN.with(|c| c.replace(Some(origin)))); call()
    }
    pub(super) struct Origin(Option<u64>);
    impl Origin {
        pub(super) fn enter(origin: Option<u64>) -> Self { Self(CURRENT_ORIGIN.with(|c| c.replace(origin))) }
    }
    impl Drop for Origin {
        fn drop(&mut self) { CURRENT_ORIGIN.with(|c| c.set(self.0)); }
    }
    pub(super) fn is_arithmetic_origin(payload: &(dyn ::std::any::Any + Send), origin: u64) -> bool {
        if let Some(chain) = payload.downcast_ref::<FailureChain>() { return is_arithmetic_origin(chain.latest.as_ref(), origin); }
        let native = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied());
        PANIC_ORIGIN.with(|p| p.get()) == Some(origin) && native.is_some_and(|message| {
            message.starts_with("attempt to ") && (message.ends_with("with overflow") || message.ends_with("by zero") || message.ends_with("divisor of zero"))
        })
    }
    #[derive(Clone)]
    struct ChainedError(super::ZrError, super::ZrError);
    impl super::ZrErrorTrait for ChainedError {
        fn __zr_clone_error(&self) -> super::ZrError { Box::new(self.clone()) }
        fn __zr_error_view(&self) -> &dyn super::ZrErrorTrait { self }
        fn __zr_error_view_mut(&mut self) -> &mut dyn super::ZrErrorTrait { self }
        fn errmsg(&self) -> String { self.0.errmsg() }
        fn __zr_report(&self) -> String { format!("{}\nfallo anterior: {}", self.0.as_ref().__zr_report(), self.1.as_ref().__zr_report()) }
    }
    pub(super) fn caught_error(payload: ::std::boxed::Box<dyn ::std::any::Any + Send>) -> super::ZrError {
        let payload = match payload.downcast::<FailureChain>() {
            Ok(chain) => return Box::new(ChainedError(caught_error(chain.latest), caught_error(chain.previous))),
            Err(payload) => payload,
        };
        super::ZrError::from(message(payload.as_ref()))
    }
    pub(super) fn run(main: fn()) {
        monotonic_nanos();
        ::std::panic::set_hook(::std::boxed::Box::new(|_| PANIC_ORIGIN.with(|p| p.set(CURRENT_ORIGIN.with(|c| c.get())))));
        if let Err(error) = ::std::panic::catch_unwind(main) {
            eprintln!("limitación: {}", message(error.as_ref()));
            ::std::process::exit(1);
        }
    }
    pub(super) fn message(payload: &(dyn ::std::any::Any + Send)) -> ::std::string::String {
        if let Some(chain) = payload.downcast_ref::<FailureChain>() { return format!("{}\nfallo anterior: {}", message(chain.latest.as_ref()), message(chain.previous.as_ref())); }
        let message = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap_or("fallo de la máquina");
        if message.contains("overflow") { "overflow entero".to_string() }
        else if message.contains("divide by zero") || message.contains("divisor of zero") { "división entera por cero".to_string() }
        else if message.contains("index out of bounds") { "índice fuera de rango".to_string() }
        else if message.contains("Option::unwrap()") { "valor vacío: revisa si es nil".to_string() }
        else { message.to_string() }
    }
    #[repr(packed(8))]
    pub(super) struct Time(i128);
    impl Time {
        pub(super) fn new(ticks: i128) -> Self { Self(ticks) }
        pub(super) fn ticks(&self) -> i128 { self.0 }
    }
    impl Clone for Time {
        fn clone(&self) -> Self { Self::new(self.ticks()) }
    }
    impl PartialEq for Time {
        fn eq(&self, other: &Self) -> bool { self.ticks() == other.ticks() }
    }
    impl Eq for Time {}
    impl PartialOrd for Time {
        fn partial_cmp(&self, other: &Self) -> Option<::std::cmp::Ordering> { Some(self.cmp(other)) }
    }
    impl Ord for Time {
        fn cmp(&self, other: &Self) -> ::std::cmp::Ordering { self.ticks().cmp(&other.ticks()) }
    }
    #[repr(packed(8))]
    pub(super) struct Instant(i128);
    impl Instant {
        pub(super) fn new(ticks: i128) -> Self { Self(ticks) }
        pub(super) fn ticks(&self) -> i128 { self.0 }
    }
    impl Clone for Instant {
        fn clone(&self) -> Self { Self::new(self.ticks()) }
    }
    impl PartialEq for Instant {
        fn eq(&self, other: &Self) -> bool { self.ticks() == other.ticks() }
    }
    impl Eq for Instant {}
    impl PartialOrd for Instant {
        fn partial_cmp(&self, other: &Self) -> Option<::std::cmp::Ordering> { Some(self.cmp(other)) }
    }
    impl Ord for Instant {
        fn cmp(&self, other: &Self) -> ::std::cmp::Ordering { self.ticks().cmp(&other.ticks()) }
    }
    #[repr(packed(8))]
    pub(super) struct DateTime(i128);
    impl DateTime {
        pub(super) fn new(ticks: i128) -> Self { Self(ticks) }
        pub(super) fn ticks(&self) -> i128 { self.0 }
    }
    impl Clone for DateTime {
        fn clone(&self) -> Self { Self::new(self.ticks()) }
    }
    impl PartialEq for DateTime {
        fn eq(&self, other: &Self) -> bool { self.ticks() == other.ticks() }
    }
    impl Eq for DateTime {}
    impl PartialOrd for DateTime {
        fn partial_cmp(&self, other: &Self) -> Option<::std::cmp::Ordering> { Some(self.cmp(other)) }
    }
    impl Ord for DateTime {
        fn cmp(&self, other: &Self) -> ::std::cmp::Ordering { self.ticks().cmp(&other.ticks()) }
    }
    pub(super) fn monotonic_nanos() -> u128 {
        static ORIGIN: ::std::sync::OnceLock<::std::time::Instant> = ::std::sync::OnceLock::new();
        ORIGIN.get_or_init(::std::time::Instant::now).elapsed().as_nanos()
    }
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
    pub(super) fn unix_nanos() -> i128 {
        use ::std::time::SystemTime;
        match SystemTime::now().duration_since(SystemTime::UNIX_EPOCH) {
            Ok(delta) => delta.as_nanos() as i128,
            Err(error) => -(error.duration().as_nanos() as i128),
        }
    }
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
    pub(super) fn checked_mul_time_u128(value: i128, factor: u128) -> i128 {
        if value == 0 { return 0; }
        if value == -1 && factor == i128::MIN.unsigned_abs() { return i128::MIN; }
        i128::try_from(factor).ok().and_then(|n| value.checked_mul(n))
            .expect("attempt to multiply with overflow")
    }
    struct FailureChain { latest: CleanupFailure, previous: CleanupFailure }
    pub(super) fn cleanup_failed<T>(result: &mut Result<T, CleanupFailure>, error: CleanupFailure) {
        match result {
            Ok(_) => *result = Err(error),
            Err(current) => {
                let previous = ::std::mem::replace(current, Box::new(()));
                *current = Box::new(FailureChain { latest: error, previous });
            }
        }
    }
    pub(super) struct Once;
    type CleanupFailure = Box<dyn ::std::any::Any + Send>;
    // The future borrows state through this owner. Dropping a suspended future runs
    // its registered actions before destroying the locals, without self references.
    pub(super) struct Scope<S, F: FnMut(&mut S, bool) -> Option<CleanupFailure>> {
        pub state: S,
        action: Option<F>,
    }
    impl<S, F: FnMut(&mut S, bool) -> Option<CleanupFailure>> Scope<S, F> {
        pub(super) fn new(state: S, action: F) -> Self { Self { state, action: Some(action) } }
        pub(super) fn finish(&mut self, original_failure: bool) -> Option<CleanupFailure> {
            self.action.take().and_then(|mut action| action(&mut self.state, original_failure))
        }
    }
    impl<S, F: FnMut(&mut S, bool) -> Option<CleanupFailure>> Drop for Scope<S, F> {
        fn drop(&mut self) {
            let unwinding = ::std::thread::panicking();
            if let Some(error) = self.finish(unwinding) { if !unwinding { ::std::panic::resume_unwind(error); } }
        }
    }
    // Locals outlive the protected body so cleanup observes their final values.
    pub(super) struct Live<T>(pub Option<T>);
    impl<T> ::std::ops::Deref for Live<T> {
        type Target = T;
        fn deref(&self) -> &T { self.0.as_ref().unwrap() }
    }
    impl<T> ::std::ops::DerefMut for Live<T> {
        fn deref_mut(&mut self) -> &mut T { self.0.as_mut().unwrap() }
    }
    pub(super) fn cleanup<T>(result: &mut Result<T, Box<dyn ::std::any::Any + Send>>, original_failure: bool, action: impl FnOnce()) {
        let origin = PANIC_ORIGIN.with(|p| p.get());
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(action)) {
            Err(error) => cleanup_failed(result, error),
            _ => { if original_failure || result.is_err() { PANIC_ORIGIN.with(|p| p.set(origin)); } }
        }
    }
}

pub(crate) trait ZrTypeListInteger: Sized {
    fn __zr_list_abs(&self) -> Self;
    fn __zr_list_checked_abs(&self) -> Self { self.__zr_list_abs() }
}
impl ZrTypeListInteger for i8 {
    fn __zr_list_abs(&self) -> Self { ::std::primitive::i8::abs(*self) }
    fn __zr_list_checked_abs(&self) -> Self { i8::checked_abs(*self).expect("attempt to calculate with overflow") }
}
impl ZrTypeListInteger for i16 {
    fn __zr_list_abs(&self) -> Self { ::std::primitive::i16::abs(*self) }
    fn __zr_list_checked_abs(&self) -> Self { i16::checked_abs(*self).expect("attempt to calculate with overflow") }
}
impl ZrTypeListInteger for i32 {
    fn __zr_list_abs(&self) -> Self { ::std::primitive::i32::abs(*self) }
    fn __zr_list_checked_abs(&self) -> Self { i32::checked_abs(*self).expect("attempt to calculate with overflow") }
}
impl ZrTypeListInteger for i64 {
    fn __zr_list_abs(&self) -> Self { ::std::primitive::i64::abs(*self) }
    fn __zr_list_checked_abs(&self) -> Self { i64::checked_abs(*self).expect("attempt to calculate with overflow") }
}
impl ZrTypeListInteger for isize {
    fn __zr_list_abs(&self) -> Self { ::std::primitive::isize::abs(*self) }
    fn __zr_list_checked_abs(&self) -> Self { isize::checked_abs(*self).expect("attempt to calculate with overflow") }
}
impl ZrTypeListInteger for u8 {
    fn __zr_list_abs(&self) -> Self { (*self) }
}
impl ZrTypeListInteger for u16 {
    fn __zr_list_abs(&self) -> Self { (*self) }
}
impl ZrTypeListInteger for u32 {
    fn __zr_list_abs(&self) -> Self { (*self) }
}
impl ZrTypeListInteger for u64 {
    fn __zr_list_abs(&self) -> Self { (*self) }
}
impl ZrTypeListInteger for usize {
    fn __zr_list_abs(&self) -> Self { (*self) }
}

#[derive(Clone, Copy)]
struct Counter {
    n: i8,
}

fn lower(b: &mut Counter) {
    let __zr_call_origin_6 = crate::zr_rt::arrow_origin();
    let __zr_origin_7 = crate::zr_rt::Origin::enter(__zr_call_origin_6);
    b.n -= 1i8;
}

fn __zr_checked_0(b: &mut Counter, __zr_origin_param_1: u64) {
    let __zr_call_origin_8 = Some(__zr_origin_param_1);
    let __zr_origin_9 = crate::zr_rt::Origin::enter(__zr_call_origin_8);
    let __zr_tmp_10 = 1i8;
    let __zr_tmp_11 = &mut b.n;
    *__zr_tmp_11 = i8::checked_sub(*__zr_tmp_11, __zr_tmp_10).expect("attempt to calculate with overflow");
}

fn sum(xs: &[i32]) -> i32 {
    let __zr_call_origin_12 = crate::zr_rt::arrow_origin();
    let __zr_origin_13 = crate::zr_rt::Origin::enter(__zr_call_origin_12);
    let mut total: i32 = 0;
    '__zr_blk_14: for x in (xs).iter() {
        total += (*x);
    }
    return total;
}

fn __zr_checked_2(xs: &[i32], __zr_origin_param_3: u64) -> i32 {
    let __zr_call_origin_15 = Some(__zr_origin_param_3);
    let __zr_origin_16 = crate::zr_rt::Origin::enter(__zr_call_origin_15);
    let mut total: i32 = 0;
    '__zr_blk_17: for x in (xs).iter() {
        total = i32::checked_add(total, (*x)).expect("attempt to calculate with overflow");
    }
    return total;
}

fn absolute<T: ::std::clone::Clone + 'static + crate::ZrTypeListInteger + ::std::cmp::Ord + ::std::cmp::PartialEq + ::std::fmt::Display>(n: &T) -> T {
    let __zr_call_origin_18 = crate::zr_rt::arrow_origin();
    let __zr_origin_19 = crate::zr_rt::Origin::enter(__zr_call_origin_18);
    return n.__zr_list_abs();
}

fn __zr_checked_4<T: ::std::clone::Clone + 'static + crate::ZrTypeListInteger + ::std::cmp::Ord + ::std::cmp::PartialEq + ::std::fmt::Display>(n: &T, __zr_origin_param_5: u64) -> T {
    let __zr_call_origin_20 = Some(__zr_origin_param_5);
    let __zr_origin_21 = crate::zr_rt::Origin::enter(__zr_call_origin_20);
    return n.__zr_list_checked_abs();
}

fn absoluteHere<T: ::std::clone::Clone + 'static + crate::ZrTypeListInteger + ::std::cmp::Ord + ::std::cmp::PartialEq + ::std::fmt::Display>(n: &T) -> ::std::result::Result<T, ZrError> {
    let __zr_call_origin_22 = crate::zr_rt::arrow_origin();
    let __zr_origin_23 = crate::zr_rt::Origin::enter(__zr_call_origin_22);
    return {
        let __zr_origin_24 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_26 = crate::zr_rt::Origin::enter(Some(__zr_origin_24));
            '__zr_blk_27: {
                break '__zr_blk_27 n.__zr_list_checked_abs();
            }
        })) {
            Ok(__zr_tmp_28) => {
                ::std::result::Result::Ok(__zr_tmp_28)
            },
            Err(__zr_tmp_29) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_29.as_ref(), __zr_origin_24) { ::std::panic::resume_unwind(__zr_tmp_29); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_29))
            },
        }
    };
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let __zr_call_origin_30 = crate::zr_rt::arrow_origin();
    let __zr_origin_31 = crate::zr_rt::Origin::enter(__zr_call_origin_30);
    let mut a: Counter = Counter { n: -128i8 };
    let (_, err) = (match {
        let __zr_origin_32 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_34 = crate::zr_rt::Origin::enter(Some(__zr_origin_32));
            '__zr_blk_35: {
                __zr_checked_0(&mut a, __zr_origin_32);
                break '__zr_blk_35;
            }
        })) {
            Ok(__zr_tmp_36) => {
                ::std::result::Result::Ok(__zr_tmp_36)
            },
            Err(__zr_tmp_37) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_37.as_ref(), __zr_origin_32) { ::std::panic::resume_unwind(__zr_tmp_37); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_37))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_38) => ((), None), ::std::result::Result::Err(__zr_error_39) => ((), Some(__zr_error_39)) });
    println!("{}", (err).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", a.n);
    let mut xs: Vec<i8> = vec![100i8];
    let (_, product) = (match {
        let __zr_origin_40 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_42 = crate::zr_rt::Origin::enter(Some(__zr_origin_40));
            '__zr_blk_43: {
                {
                    let __zr_tmp_45 = (0) as usize;
                    let _ = &((xs)[__zr_tmp_45]);
                    let __zr_tmp_44 = 2i8;
                    let __zr_tmp_46 = &mut (xs)[__zr_tmp_45];
                    *__zr_tmp_46 = i8::checked_mul(*__zr_tmp_46, __zr_tmp_44).expect("attempt to calculate with overflow");
                }
                break '__zr_blk_43 (xs)[(0) as usize];
            }
        })) {
            Ok(__zr_tmp_47) => {
                ::std::result::Result::Ok(__zr_tmp_47)
            },
            Err(__zr_tmp_48) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_48.as_ref(), __zr_origin_40) { ::std::panic::resume_unwind(__zr_tmp_48); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_48))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_49) => (Some(__zr_value_49), None), ::std::result::Result::Err(__zr_error_50) => (None, Some(__zr_error_50)) });
    println!("{}", (product).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (xs)[(0) as usize]);
    let (_, total) = (match {
        let __zr_origin_51 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_53 = crate::zr_rt::Origin::enter(Some(__zr_origin_51));
            '__zr_blk_54: {
                break '__zr_blk_54 __zr_checked_2(&(vec![2147483647, 1]), __zr_origin_51);
            }
        })) {
            Ok(__zr_tmp_55) => {
                ::std::result::Result::Ok(__zr_tmp_55)
            },
            Err(__zr_tmp_56) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_56.as_ref(), __zr_origin_51) { ::std::panic::resume_unwind(__zr_tmp_56); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_56))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_57) => (Some(__zr_value_57), None), ::std::result::Result::Err(__zr_error_58) => (None, Some(__zr_error_58)) });
    println!("{}", (total).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (_, generic) = (match {
        let __zr_origin_59 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_61 = crate::zr_rt::Origin::enter(Some(__zr_origin_59));
            '__zr_blk_62: {
                break '__zr_blk_62 __zr_checked_4::<i8>(&(-128i8), __zr_origin_59);
            }
        })) {
            Ok(__zr_tmp_63) => {
                ::std::result::Result::Ok(__zr_tmp_63)
            },
            Err(__zr_tmp_64) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_64.as_ref(), __zr_origin_59) { ::std::panic::resume_unwind(__zr_tmp_64); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_64))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_65) => (Some(__zr_value_65), None), ::std::result::Result::Err(__zr_error_66) => (None, Some(__zr_error_66)) });
    println!("{}", (generic).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (_, direct) = (match absoluteHere::<i8>(&(-128i8)) { ::std::result::Result::Ok(__zr_value_67) => (Some(__zr_value_67), None), ::std::result::Result::Err(__zr_error_68) => (None, Some(__zr_error_68)) });
    println!("{}", (direct).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (_, deferred) = (match {
        let __zr_origin_69 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_71 = crate::zr_rt::Origin::enter(Some(__zr_origin_69));
            '__zr_blk_72: {
                let mut __zr_live_75: crate::zr_rt::Live<i8> = crate::zr_rt::Live(::std::option::Option::None);
                let mut __zr_pending_78: ::std::option::Option<(Option<u64>,)> = ::std::option::Option::None;
                enum __zr_flow_79<Value, Exit0> {
                    Value(Value),
                    Exit0(Exit0),
                }
                let __zr_once_82 = crate::zr_rt::Once;
                let mut __zr_result_83 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_79<(), i8> {
                    ::std::mem::drop(__zr_once_82);
                    __zr_flow_79::Value({
                        __zr_live_75.0 = ::std::option::Option::Some(127i8);
                        let __zr_defer_origin_73 = Some(__zr_origin_69);
                        __zr_pending_78 = ::std::option::Option::Some((__zr_defer_origin_73,));
                        return __zr_flow_79::Exit0((*__zr_live_75));
                    })
                }));
                let __zr_failed_84 = __zr_result_83.is_err();
                let mut __zr_cleanup_result_85: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
                if let ::std::option::Option::Some((mut __zr_deferred_74,)) = __zr_pending_78.take() {
                    crate::zr_rt::cleanup(&mut __zr_cleanup_result_85, __zr_failed_84, || {
                        let mut __zr_deferred_74 = __zr_deferred_74;
                        let __zr_origin_86 = crate::zr_rt::Origin::enter(__zr_deferred_74);
                        let __zr_origin_87 = __zr_deferred_74.unwrap();
                        println!("{}", i8::checked_add((*__zr_live_75), 1i8).expect("attempt to calculate with overflow"));
                    });
                }
                if let ::std::result::Result::Err(__zr_cleanup_failure_88) = __zr_cleanup_result_85 { crate::zr_rt::cleanup_failed(&mut __zr_result_83, __zr_cleanup_failure_88); }
                match __zr_result_83 {
                    Ok(__zr_flow_79::Value(__zr_tmp_80)) => {
                        unreachable!()
                    },
                    Ok(__zr_flow_79::Exit0(__zr_tmp_80)) => {
                        break '__zr_blk_72 __zr_tmp_80;
                    },
                    Err(__zr_tmp_81) => {
                        ::std::panic::resume_unwind(__zr_tmp_81)
                    },
                }
            }
        })) {
            Ok(__zr_tmp_89) => {
                ::std::result::Result::Ok(__zr_tmp_89)
            },
            Err(__zr_tmp_90) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_90.as_ref(), __zr_origin_69) { ::std::panic::resume_unwind(__zr_tmp_90); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_90))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_91) => (Some(__zr_value_91), None), ::std::result::Result::Err(__zr_error_92) => (None, Some(__zr_error_92)) });
    println!("{}", (deferred).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let i: u8 = 255u8;
    let (_, index) = (match {
        let __zr_origin_93 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_95 = crate::zr_rt::Origin::enter(Some(__zr_origin_93));
            '__zr_blk_96: {
                break '__zr_blk_96 (xs)[(u8::checked_add(i, 1u8).expect("attempt to calculate with overflow")) as usize];
            }
        })) {
            Ok(__zr_tmp_97) => {
                ::std::result::Result::Ok(__zr_tmp_97)
            },
            Err(__zr_tmp_98) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_98.as_ref(), __zr_origin_93) { ::std::panic::resume_unwind(__zr_tmp_98); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_98))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_99) => (Some(__zr_value_99), None), ::std::result::Result::Err(__zr_error_100) => (None, Some(__zr_error_100)) });
    println!("{}", (index).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (_, end) = (match {
        let __zr_origin_101 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_103 = crate::zr_rt::Origin::enter(Some(__zr_origin_101));
            '__zr_blk_104: {
                break '__zr_blk_104 ((&(&(xs))[(0u8) as usize..(u8::checked_add(i, 1u8).expect("attempt to calculate with overflow")) as usize]).len());
            }
        })) {
            Ok(__zr_tmp_105) => {
                ::std::result::Result::Ok(__zr_tmp_105)
            },
            Err(__zr_tmp_106) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_106.as_ref(), __zr_origin_101) { ::std::panic::resume_unwind(__zr_tmp_106); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_106))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_107) => (Some(__zr_value_107), None), ::std::result::Result::Err(__zr_error_108) => (None, Some(__zr_error_108)) });
    println!("{}", (end).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let n: i128 = 170141183460469231731687303715884105727i128;
    let (_, scale) = (match {
        let __zr_origin_109 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_111 = crate::zr_rt::Origin::enter(Some(__zr_origin_109));
            '__zr_blk_112: {
                break '__zr_blk_112 crate::zr_rt::Time::new(i128::checked_mul((n), 1000000i128).expect("attempt to calculate with overflow"));
            }
        })) {
            Ok(__zr_tmp_113) => {
                ::std::result::Result::Ok(__zr_tmp_113)
            },
            Err(__zr_tmp_114) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_114.as_ref(), __zr_origin_109) { ::std::panic::resume_unwind(__zr_tmp_114); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_114))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_115) => (Some(__zr_value_115), None), ::std::result::Result::Err(__zr_error_116) => (None, Some(__zr_error_116)) });
    println!("{}", (scale).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (_, wide) = (match {
        let __zr_origin_117 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_119 = crate::zr_rt::Origin::enter(Some(__zr_origin_117));
            '__zr_blk_120: {
                break '__zr_blk_120 crate::zr_rt::Time::new(crate::zr_rt::checked_mul_time_u128(1i128, 170141183460469231731687303715884105728u128));
            }
        })) {
            Ok(__zr_tmp_121) => {
                ::std::result::Result::Ok(__zr_tmp_121)
            },
            Err(__zr_tmp_122) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_122.as_ref(), __zr_origin_117) { ::std::panic::resume_unwind(__zr_tmp_122); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_122))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_123) => (Some(__zr_value_123), None), ::std::result::Result::Err(__zr_error_124) => (None, Some(__zr_error_124)) });
    println!("{}", (wide).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (_, instant) = (match {
        let __zr_origin_125 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_127 = crate::zr_rt::Origin::enter(Some(__zr_origin_125));
            '__zr_blk_128: {
                break '__zr_blk_128 crate::zr_rt::Instant::new(i128::checked_add((crate::zr_rt::Instant::new(i128::checked_add((crate::zr_rt::Instant::new(crate::zr_rt::boot_nanos())).ticks(), (crate::zr_rt::Time::new((1i128))).ticks()).expect("attempt to calculate with overflow"))).ticks(), (crate::zr_rt::Time::new((n))).ticks()).expect("attempt to calculate with overflow"));
            }
        })) {
            Ok(__zr_tmp_129) => {
                ::std::result::Result::Ok(__zr_tmp_129)
            },
            Err(__zr_tmp_130) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_130.as_ref(), __zr_origin_125) { ::std::panic::resume_unwind(__zr_tmp_130); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_130))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_131) => (Some(__zr_value_131), None), ::std::result::Result::Err(__zr_error_132) => (None, Some(__zr_error_132)) });
    println!("{}", (instant).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (_, date) = (match {
        let __zr_origin_133 = crate::zr_rt::origin();
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            let __zr_origin_135 = crate::zr_rt::Origin::enter(Some(__zr_origin_133));
            '__zr_blk_136: {
                break '__zr_blk_136 crate::zr_rt::DateTime::new(i128::checked_add((crate::zr_rt::DateTime::new(crate::zr_rt::unix_nanos())).ticks(), (crate::zr_rt::Time::new((n))).ticks()).expect("attempt to calculate with overflow"));
            }
        })) {
            Ok(__zr_tmp_137) => {
                ::std::result::Result::Ok(__zr_tmp_137)
            },
            Err(__zr_tmp_138) => {
                if !crate::zr_rt::is_arithmetic_origin(__zr_tmp_138.as_ref(), __zr_origin_133) { ::std::panic::resume_unwind(__zr_tmp_138); }
                ::std::result::Result::Err(crate::zr_rt::caught_error(__zr_tmp_138))
            },
        }
    } { ::std::result::Result::Ok(__zr_value_139) => (Some(__zr_value_139), None), ::std::result::Result::Err(__zr_error_140) => (None, Some(__zr_error_140)) });
    println!("{}", (date).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}

mod zr_math {
}
