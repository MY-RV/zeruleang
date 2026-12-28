#![forbid(unsafe_code)]
// Generado por zer desde caminar_y_aproximar.zr. No editar.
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

fn __zr_quote(out: &mut ::std::string::String, chars: impl ::std::iter::Iterator<Item = char>, quote: char) {
    out.push(quote);
    for c in chars {
        match c {
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '\0' => out.push_str("\\0"),
            '\\' => out.push_str("\\\\"),
            c if c == quote || quote == '"' && matches!(c, '{' | '}') => { out.push('\\'); out.push(c); }
            c if c.is_ascii_control() => ::std::fmt::Write::write_fmt(out, format_args!("\\x{:02x}", c as u32)).unwrap(),
            c => out.push(c),
        }
    }
    out.push(quote);
}

pub(crate) trait ZrPrint { fn render(&self, out: &mut ::std::string::String, nested: bool); }
impl crate::ZrPrint for String {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        let s: &str = self;
        if nested { crate::__zr_quote(out, s.chars(), '"'); } else { out.push_str(s); }
    }
}
impl crate::ZrPrint for crate::zr_rt::DateTime {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        ::std::fmt::Write::write_fmt(out, format_args!("{}", self)).unwrap();
    }
}
impl crate::ZrPrint for str {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        let s: &str = self;
        if nested { crate::__zr_quote(out, s.chars(), '"'); } else { out.push_str(s); }
    }
}
impl<T: crate::ZrPrint + ?Sized> crate::ZrPrint for &T {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        crate::ZrPrint::render(&**self, out, nested);
    }
}
impl<T: crate::ZrPrint + ?Sized> crate::ZrPrint for &mut T {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        crate::ZrPrint::render(&**self, out, nested);
    }
}
impl<T: crate::ZrPrint> crate::ZrPrint for ::std::vec::Vec<T> {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push('[');
        for (i, item) in (self).iter().enumerate() {
            if i != 0 { out.push_str(", "); }
            crate::ZrPrint::render(item, out, true);
        }
        out.push(']');
    }
}
impl<T: crate::ZrPrint> crate::ZrPrint for [T] {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push('[');
        for (i, item) in (self).iter().enumerate() {
            if i != 0 { out.push_str(", "); }
            crate::ZrPrint::render(item, out, true);
        }
        out.push(']');
    }
}
use crate::zr_time::DateWalker;
use crate::zr_time::Weekday;

#[derive(Clone)]
struct Cita {
    cuando: crate::zr_rt::DateTime,
    nota: String,
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let (enero, e) = (match crate::zr_rt::dates::parse(&("2028-01-31T10:00:00Z")[..]).map(crate::zr_rt::DateTime::new).map_err(ZrError::from) { ::std::result::Result::Ok(__zr_value_0) => (Some(__zr_value_0), None), ::std::result::Result::Err(__zr_error_1) => (None, Some(__zr_error_1)) });
    if (e).is_some() {
        crate::zr_rt::raise((e).unwrap());
    }
    let mut w: DateWalker = DateWalker::new((*((enero).as_ref().unwrap())).clone());
    for _i in 0..4 {
        w.addMonths(1i64);
        println!("{} {}", w.date(), crate::zr_time::ZrExtensionWeekday::weekday(&(w.date())));
    }
    w.addMonths(-4i64);
    println!("{} {}", ((w.date()).ticks() == ((enero).as_ref().unwrap()).ticks()), crate::zr_time::ZrExtensionWeekday::weekday((enero).as_ref().unwrap()) == Weekday::Monday);
    w.addYears(1i64);
    println!("{}", w.date());
    let t: crate::zr_rt::Time = crate::zr_rt::Time::new((45i128) * 86400000000000i128);
    println!("{} {} {} {} {} {} {}", crate::zr_time_inaccurate::ZrExtensionMonths::months(&(t)), crate::zr_time_inaccurate::ZrExtensionDays::days(&(t)), crate::zr_time_inaccurate::ZrExtensionYearDays::yearDays(&(t)), crate::zr_time_inaccurate::ZrExtensionYears::years(&(t)), (t).ticks().div_euclid(86400000000000i128), (t).ticks().div_euclid(2629746000000000i128), ((t).ticks().div_euclid(3600000000000i128).rem_euclid(24i128) as i32));
    let m: crate::zr_rt::Time = crate::zr_time_inaccurate::__zr_ext_0_asMonths(1i64);
    println!("{} {} {} {}:{}:{}", (m).ticks().div_euclid(1000000000i128), crate::zr_time_inaccurate::ZrExtensionMonths::months(&(m)), crate::zr_time_inaccurate::ZrExtensionDays::days(&(m)), ((m).ticks().div_euclid(3600000000000i128).rem_euclid(24i128) as i32), ((m).ticks().div_euclid(60000000000i128).rem_euclid(60i128) as i32), ((m).ticks().div_euclid(1000000000i128).rem_euclid(60i128) as i32));
    println!("{} {} {} {}", ((crate::zr_time_inaccurate::__zr_ext_0_asMonths(12i64)).ticks() == (crate::zr_time_inaccurate::__zr_ext_1_asYears(1i64)).ticks()), crate::zr_rt::DateTime::new(((enero).as_ref().unwrap()).ticks() + (m).ticks()), crate::zr_time_inaccurate::ZrExtensionYears::years(&(crate::zr_rt::Time::new((400i128) * 86400000000000i128))), crate::zr_time_inaccurate::ZrExtensionYearDays::yearDays(&(crate::zr_rt::Time::new((400i128) * 86400000000000i128))));
    println!("{}", { let mut __zr_out_2 = String::new(); crate::ZrPrint::render(&(Cita { cuando: (*((enero).as_ref().unwrap())).clone(), nota: String::from("x") }), &mut __zr_out_2, false); __zr_out_2 });
    println!("{}", { let mut __zr_out_3 = String::new(); crate::ZrPrint::render(&(vec![(*((enero).as_ref().unwrap())).clone()]), &mut __zr_out_3, false); __zr_out_3 });
}
impl crate::ZrPrint for Cita {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push_str("Cita { ");
        out.push_str("cuando: ");
        crate::ZrPrint::render(&self.cuando, out, true);
        out.push_str(", nota: ");
        crate::ZrPrint::render(&self.nota, out, true);
        out.push_str(" }");
    }
}

mod zr_time {

    #[derive(Clone)]
    pub struct DateWalker {
        inicio: crate::zr_rt::DateTime,
        meses: i64,
    }

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    #[repr(u8)]
    pub enum Weekday {
        Monday,
        Tuesday,
        Wednesday,
        Thursday,
        Friday,
        Saturday,
        Sunday,
    }
    impl Weekday {
        pub fn __zr_values_5() -> &'static [Self; 7] {
            &[Self::Monday, Self::Tuesday, Self::Wednesday, Self::Thursday, Self::Friday, Self::Saturday, Self::Sunday]
        }
        pub fn __zr_from_key_6(value: &str) -> (Option<Self>, Option<crate::ZrError>) {
            match value {
                "Monday" => (Some(Self::Monday), None),
                "Tuesday" => (Some(Self::Tuesday), None),
                "Wednesday" => (Some(Self::Wednesday), None),
                "Thursday" => (Some(Self::Thursday), None),
                "Friday" => (Some(Self::Friday), None),
                "Saturday" => (Some(Self::Saturday), None),
                "Sunday" => (Some(Self::Sunday), None),
                _ => (None, Some(crate::ZrError::from(String::from("key inválida para Weekday")))),
            }
        }
    }
    impl ::std::fmt::Display for Weekday {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            f.write_str(match self {
                Self::Monday => "Monday",
                Self::Tuesday => "Tuesday",
                Self::Wednesday => "Wednesday",
                Self::Thursday => "Thursday",
                Self::Friday => "Friday",
                Self::Saturday => "Saturday",
                Self::Sunday => "Sunday",
            })
        }
    }

    impl DateWalker {
        pub fn new(fecha: crate::zr_rt::DateTime) -> DateWalker {
            return DateWalker { inicio: (*(&fecha)).clone(), meses: 0i64 };
        }

        pub fn addMonths(&mut self, n: i64) {
            self.meses += n;
        }

        pub fn addYears(&mut self, n: i64) {
            self.meses += n * 12i64;
        }

        pub fn date(&self) -> crate::zr_rt::DateTime {
            return crate::zr_rt::DateTime::new(crate::zr_rt::dates::add_months((self.inicio).ticks(), ((self.meses) as i128), false));
        }
    }

    pub(crate) trait ZrExtensionWeekday {
        fn weekday(&self) -> Weekday;
    }
    impl ZrExtensionWeekday for crate::zr_rt::DateTime {
        fn weekday(&self) -> Weekday {
            let dia: i128 = ((self).ticks().div_euclid(86400000000000i128) % 7i128 + 10i128) % 7i128;
            if dia == 0i128 {
                return Weekday::Monday;
            }
            if dia == 1i128 {
                return Weekday::Tuesday;
            }
            if dia == 2i128 {
                return Weekday::Wednesday;
            }
            if dia == 3i128 {
                return Weekday::Thursday;
            }
            if dia == 4i128 {
                return Weekday::Friday;
            }
            if dia == 5i128 {
                return Weekday::Saturday;
            }
            return Weekday::Sunday;
        }
    }
}

mod zr_time_inaccurate {

    pub(crate) trait ZrExtensionYears {
        fn years(&self) -> i128;
    }
    impl ZrExtensionYears for crate::zr_rt::Time {
        fn years(&self) -> i128 {
            return (self).ticks().div_euclid(31556952000000000i128);
        }
    }

    pub(crate) trait ZrExtensionMonths {
        fn months(&self) -> i32;
    }
    impl ZrExtensionMonths for crate::zr_rt::Time {
        fn months(&self) -> i32 {
            return checkedPart((self).ticks().div_euclid(2629746000000000i128), 12i128);
        }
    }

    pub(crate) trait ZrExtensionDays {
        fn days(&self) -> i32;
    }
    impl ZrExtensionDays for crate::zr_rt::Time {
        fn days(&self) -> i32 {
            let sobra: i128 = (self).ticks().div_euclid(1000000000i128) - (self).ticks().div_euclid(2629746000000000i128) * (2_629_746i128);
            return checkedPart(sobra / (86_400i128), 31i128);
        }
    }

    pub(crate) trait ZrExtensionYearDays {
        fn yearDays(&self) -> i32;
    }
    impl ZrExtensionYearDays for crate::zr_rt::Time {
        fn yearDays(&self) -> i32 {
            let sobra: i128 = (self).ticks().div_euclid(1000000000i128) - (self).ticks().div_euclid(31556952000000000i128) * (31_556_952i128);
            return checkedPart(sobra / (86_400i128), 366i128);
        }
    }

    pub fn __zr_ext_0_asMonths(n: i64) -> crate::zr_rt::Time {
        return crate::zr_rt::Time::new(((2_629_746i128) * i128::from(n)) * 1000000000i128);
    }

    pub fn __zr_ext_1_asYears(n: i64) -> crate::zr_rt::Time {
        return crate::zr_rt::Time::new(((31_556_952i128) * i128::from(n)) * 1000000000i128);
    }

    fn checkedPart(n: i128, tope: i128) -> i32 {
        let (parte, e) = (match (match <i32 as ::std::convert::TryFrom<i128>>::try_from((n % tope + tope) % tope) { ::std::result::Result::Ok(__zr_tmp_8) => ::std::result::Result::Ok(__zr_tmp_8), ::std::result::Result::Err(__zr_tmp_9) => ::std::result::Result::Err(crate::ZrError::from(__zr_tmp_9.to_string())) }) { ::std::result::Result::Ok(__zr_value_10) => (Some(__zr_value_10), None), ::std::result::Result::Err(__zr_error_11) => (None, Some(__zr_error_11)) });
        if (e).is_some() {
            crate::zr_rt::raise((e).unwrap());
        }
        return (parte).unwrap();
    }
}
