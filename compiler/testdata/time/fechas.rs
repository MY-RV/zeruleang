#![forbid(unsafe_code)]
// Generado por zer desde fechas.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

pub(crate) trait ZrErrorTrait: 'static + Send {
    fn __zr_clone_error(&self) -> ::std::boxed::Box<dyn ZrErrorTrait>;
    fn __zr_error_view(&self) -> &dyn ZrErrorTrait;
    fn __zr_error_view_mut(&mut self) -> &mut dyn ZrErrorTrait;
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
    pub(super) struct Failure { pub message: ::std::string::String }
    pub(super) fn fail(message: &str) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string() })
    }
    pub(super) fn raise(error: super::ZrError) -> ! { ::std::panic::panic_any(error) }
    pub(super) fn caught_error(payload: ::std::boxed::Box<dyn ::std::any::Any + Send>) -> super::ZrError {
        let payload = match payload.downcast::<super::ZrError>() { Ok(error) => return *error, Err(payload) => payload };
        super::ZrError::from(message(payload.as_ref()))
    }
    pub(super) fn run(main: fn()) {
        monotonic_nanos();
        ::std::panic::set_hook(::std::boxed::Box::new(|_| {}));
        if let Err(error) = ::std::panic::catch_unwind(main) {
            eprintln!("limitación: {}", message(error.as_ref()));
            ::std::process::exit(1);
        }
    }
    pub(super) fn message(payload: &(dyn ::std::any::Any + Send)) -> ::std::string::String {
        if let Some(e) = payload.downcast_ref::<Failure>() { return e.message.clone(); }
        if let Some(e) = payload.downcast_ref::<super::ZrError>() { return e.to_string(); }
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
}

fn leer(t: &str) {
    let (f, e) = (match crate::zr_rt::dates::parse(&(t)[..]).map(crate::zr_rt::DateTime::new).map_err(ZrError::from) { ::std::result::Result::Ok(__zr_value_0) => (Some(__zr_value_0), None), ::std::result::Result::Err(__zr_error_1) => (None, Some(__zr_error_1)) });
    if (e).is_some() {
        println!("{}", crate::ZrErrorTrait::errmsg(::std::convert::AsRef::<dyn crate::ZrErrorTrait>::as_ref((e).as_ref().unwrap())));
    } else {
        println!("{}", (f).as_ref().unwrap());
    }
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let t: crate::zr_rt::Time = crate::zr_rt::Time::new((90500i128) * 1000000i128);
    println!("{} {} {} {} {} {}", ((t).ticks().div_euclid(60000000000i128).rem_euclid(60i128) as i32), ((t).ticks().div_euclid(1000000000i128).rem_euclid(60i128) as i32), ((t).ticks().div_euclid(1000000i128).rem_euclid(1000i128) as i32), (t).ticks().div_euclid(1000000000i128), (t).ticks().div_euclid(1000000i128), ((crate::zr_rt::Time::new((t).ticks() + (crate::zr_rt::Time::new((25i128) * 3600000000000i128)).ticks())).ticks().div_euclid(3600000000000i128).rem_euclid(24i128) as i32));
    let (f, e) = (match crate::zr_rt::dates::from([((2026i64) as i128), ((12i64) as i128), ((28i64) as i128), ((22i64) as i128), ((24i64) as i128), ((0i64) as i128), ((0i64) as i128), ((0i64) as i128), ((0i64) as i128)]).map(crate::zr_rt::DateTime::new).map_err(ZrError::from) { ::std::result::Result::Ok(__zr_value_2) => (Some(__zr_value_2), None), ::std::result::Result::Err(__zr_error_3) => (None, Some(__zr_error_3)) });
    if (e).is_some() {
        crate::zr_rt::raise((e).unwrap());
    }
    println!("{} {} {} {} {} {} {}", (f).as_ref().unwrap(), crate::zr_rt::dates::years(((f).as_ref().unwrap()).ticks()), crate::zr_rt::dates::months(((f).as_ref().unwrap()).ticks()), crate::zr_rt::dates::days(((f).as_ref().unwrap()).ticks()), crate::zr_rt::dates::year_days(((f).as_ref().unwrap()).ticks()), (((f).as_ref().unwrap()).ticks().div_euclid(3600000000000i128).rem_euclid(24i128) as i32), (((f).as_ref().unwrap()).ticks().div_euclid(60000000000i128).rem_euclid(60i128) as i32));
    println!("{} {} {} {}", ((f).as_ref().unwrap()).ticks().div_euclid(86400000000000i128), crate::zr_rt::dates::total_months(((f).as_ref().unwrap()).ticks()), crate::zr_rt::dates::total_years(((f).as_ref().unwrap()).ticks()), ((f).as_ref().unwrap()).ticks().div_euclid(1000000i128));
    println!("{} {}", crate::zr_rt::DateTime::new(((f).as_ref().unwrap()).ticks() + (crate::zr_rt::Time::new((45i128) * 86400000000000i128)).ticks()), crate::zr_rt::DateTime::new(((f).as_ref().unwrap()).ticks() + (crate::zr_rt::Time::new((-1i128) * 86400000000000i128)).ticks()));
    let (nacio, _) = (match crate::zr_rt::dates::from([((2000i64) as i128), ((2i64) as i128), ((29i64) as i128), ((0i64) as i128), ((0i64) as i128), ((0i64) as i128), ((0i64) as i128), ((0i64) as i128), ((0i64) as i128)]).map(crate::zr_rt::DateTime::new).map_err(ZrError::from) { ::std::result::Result::Ok(__zr_value_4) => (Some(__zr_value_4), None), ::std::result::Result::Err(__zr_error_5) => (None, Some(__zr_error_5)) });
    if (nacio).is_some() {
        let vida: crate::zr_rt::Time = crate::zr_rt::Time::new(((f).as_ref().unwrap()).ticks() - ((nacio).as_ref().unwrap()).ticks());
        println!("{} {} {} {} {}", (vida).ticks().div_euclid(86400000000000i128), (vida).ticks().div_euclid(31556952000000000i128), ((crate::zr_rt::DateTime::new(((nacio).as_ref().unwrap()).ticks() + (vida).ticks())).ticks() == ((f).as_ref().unwrap()).ticks()), crate::zr_rt::DateTime::new(crate::zr_rt::dates::add_months(((nacio).as_ref().unwrap()).ticks(), 12 * ((1i64) as i128), false)), crate::zr_rt::DateTime::new(crate::zr_rt::dates::add_months(((nacio).as_ref().unwrap()).ticks(), 12 * ((4i64) as i128), false)));
    }
    let (_, mala) = (match crate::zr_rt::dates::from([((2026i64) as i128), ((2i64) as i128), ((29i64) as i128), ((0i64) as i128), ((0i64) as i128), ((0i64) as i128), ((0i64) as i128), ((0i64) as i128), ((0i64) as i128)]).map(crate::zr_rt::DateTime::new).map_err(ZrError::from) { ::std::result::Result::Ok(__zr_value_6) => (Some(__zr_value_6), None), ::std::result::Result::Err(__zr_error_7) => (None, Some(__zr_error_7)) });
    let (_, mes) = (match crate::zr_rt::dates::from([((2026i64) as i128), ((13i64) as i128), ((1i64) as i128), ((0i64) as i128), ((0i64) as i128), ((0i64) as i128), ((0i64) as i128), ((0i64) as i128), ((0i64) as i128)]).map(crate::zr_rt::DateTime::new).map_err(ZrError::from) { ::std::result::Result::Ok(__zr_value_8) => (Some(__zr_value_8), None), ::std::result::Result::Err(__zr_error_9) => (None, Some(__zr_error_9)) });
    let (_, hora) = (match crate::zr_rt::dates::from([((2026i64) as i128), ((1i64) as i128), ((1i64) as i128), ((24i64) as i128), ((0i64) as i128), ((0i64) as i128), ((0i64) as i128), ((0i64) as i128), ((0i64) as i128)]).map(crate::zr_rt::DateTime::new).map_err(ZrError::from) { ::std::result::Result::Ok(__zr_value_10) => (Some(__zr_value_10), None), ::std::result::Result::Err(__zr_error_11) => (None, Some(__zr_error_11)) });
    println!("{} · {} · {}", (mala).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (mes).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (hora).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (enero, _) = (match crate::zr_rt::dates::parse(&("2028-01-31")[..]).map(crate::zr_rt::DateTime::new).map_err(ZrError::from) { ::std::result::Result::Ok(__zr_value_12) => (Some(__zr_value_12), None), ::std::result::Result::Err(__zr_error_13) => (None, Some(__zr_error_13)) });
    if (enero).is_some() {
        println!("{} {} {} {}", crate::zr_rt::DateTime::new(crate::zr_rt::dates::add_months(((enero).as_ref().unwrap()).ticks(), ((1i64) as i128), false)), crate::zr_rt::DateTime::new(crate::zr_rt::dates::add_months(((enero).as_ref().unwrap()).ticks(), ((1i64) as i128), true)), crate::zr_rt::DateTime::new(crate::zr_rt::dates::add_months(((enero).as_ref().unwrap()).ticks(), ((1i64) as i128), false)), crate::zr_rt::DateTime::new(crate::zr_rt::dates::add_months(((enero).as_ref().unwrap()).ticks(), ((-2i64) as i128), false)));
    }
    for x in (&(vec![String::from("2026-12-28T16:24:00-06:00"), String::from("2026-12-28 22:24"), String::from("2026-12-28T22:24:00.5Z"), String::from("1969-12-31T23:59:59.999999999Z"), String::from("-0044-03-15"), String::from("+12026-01-01T00:00Z"), String::from("2026-02-30"), String::from("hola"), String::from("2026-12-28T"), String::from("2026-1-2"), String::from("2026-12-28T22:24:00Zx"), String::from("")])).iter() {
        leer(x.as_str());
    }
    let antes: crate::zr_rt::DateTime = crate::zr_rt::DateTime::new((-1i128) * 1000000i128);
    println!("{} {} {} {} {}", antes, ((antes).ticks().div_euclid(1000000i128).rem_euclid(1000i128) as i32), ((antes).ticks().div_euclid(3600000000000i128).rem_euclid(24i128) as i32), crate::zr_rt::dates::days((antes).ticks()), crate::zr_rt::dates::years((antes).ticks()));
    let i: crate::zr_rt::Instant = crate::zr_rt::Instant::new(crate::zr_rt::boot_nanos());
    println!("{} {}", ((crate::zr_rt::Time::new((crate::zr_rt::Instant::new((i).ticks() + (crate::zr_rt::Time::new((2i128) * 1000000000i128)).ticks())).ticks() - (i).ticks())).ticks() == (crate::zr_rt::Time::new((2i128) * 1000000000i128)).ticks()), (i).ticks().div_euclid(1000000i128) >= 0i128);
}
