#![forbid(unsafe_code)]
// Generado por zer desde esenciales.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

pub(crate) trait ZrErrorTrait: 'static + Send + Sync {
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

mod __zr_text {

    #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub(crate) struct Utf16(pub(crate) Vec<[u8; 2]>);
    #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub(crate) struct Utf32(pub(crate) Vec<[u8; 4]>);
    impl std::ops::Deref for Utf16 { type Target = [[u8; 2]]; fn deref(&self) -> &[[u8; 2]] { &self.0 } }
    impl std::ops::Deref for Utf32 { type Target = [[u8; 4]]; fn deref(&self) -> &[[u8; 4]] { &self.0 } }
    // Wide units are stored as native byte arrays so byte views borrow the same buffer.
    fn decode16(unit: &[u8; 2]) -> u16 { u16::from_ne_bytes(*unit) }
    fn decode32(unit: &[u8; 4]) -> char { char::from_u32(u32::from_ne_bytes(*unit)).expect("invalid UTF-32") }
    fn encode32(rune: char) -> [u8; 4] { (rune as u32).to_ne_bytes() }
    pub(crate) fn units<S: Source + ?Sized>(source: &S) -> impl Iterator<Item=S::Unit> + '_ {
        (0..source.unit_len()).map(move |i| source.unit_at(i))
    }

    pub(crate) trait Source {
        type Unit: Copy + std::fmt::Display + PartialEq + Send + Sync + 'static;
        type View: Source<Unit=Self::Unit> + ?Sized;
        fn text(&self) -> String;
        fn unit_at(&self, index: usize) -> Self::Unit;
        fn unit_len(&self) -> usize;
        fn runes(&self)->Runes<'_>;
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View;
        fn text_trim(&self,start:bool,end:bool)->&Self::View;
    }
    impl Source for str {
        type Unit=u8;type View=str;
        fn text(&self)->String {self.to_string()}
        fn unit_at(&self, index: usize) -> u8 { self.as_bytes()[index] }
        fn unit_len(&self) -> usize { self.len() }
        fn runes(&self)->Runes<'_> {Runes::from8(self)}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice8(self,lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {match(start,end){(true,true)=>(self).trim(),(true,false)=>(self).trim_start(),_=>(self).trim_end()}}
    }
    impl Source for String {
        type Unit=u8;type View=str;
        fn text(&self)->String {self.clone()}
        fn unit_at(&self, index: usize) -> u8 { self.as_bytes()[index] }
        fn unit_len(&self) -> usize { self.len() }
        fn runes(&self)->Runes<'_> {Runes::from8(self.as_str())}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice8(self.as_str(),lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {match(start,end){(true,true)=>(self.as_str()).trim(),(true,false)=>(self.as_str()).trim_start(),_=>(self.as_str()).trim_end()}}
    }
    impl Source for [[u8; 2]] {
        type Unit=u16;type View=[[u8; 2]];
        fn text(&self)->String {self.runes().collect()}
        fn unit_at(&self, index: usize) -> u16 { decode16(&self[index]) }
        fn unit_len(&self) -> usize { self.len() }
        fn runes(&self)->Runes<'_> {Runes::from16(self)}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice16(self,lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {trim16(self,start,end)}
    }
    impl Source for [[u8; 4]] {
        type Unit=char;type View=[[u8; 4]];
        fn text(&self)->String {self.runes().collect()}
        fn unit_at(&self, index: usize) -> char { decode32(&self[index]) }
        fn unit_len(&self) -> usize { self.len() }
        fn runes(&self)->Runes<'_> {Runes::from32(self)}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice32(self,lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {trim32(self,start,end)}
    }
    impl Source for Utf16 {
        type Unit=u16;type View=[[u8; 2]];
        fn text(&self)->String {self.0.as_slice().text()}
        fn unit_at(&self, index: usize) -> u16 { decode16(&self.0[index]) }
        fn unit_len(&self) -> usize { self.0.len() }
        fn runes(&self)->Runes<'_> {Runes::from16(self.0.as_slice())}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice16(self.0.as_slice(),lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {trim16(self.0.as_slice(),start,end)}
    }
    impl Source for Utf32 {
        type Unit=char;type View=[[u8; 4]];
        fn text(&self)->String {self.0.as_slice().text()}
        fn unit_at(&self, index: usize) -> char { decode32(&self.0[index]) }
        fn unit_len(&self) -> usize { self.0.len() }
        fn runes(&self)->Runes<'_> {Runes::from32(self.0.as_slice())}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice32(self.0.as_slice(),lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {trim32(self.0.as_slice(),start,end)}
    }
    pub(crate) trait Utf: Source + Clone {
        fn from_text(s:&str)->Self;
        fn text_push(&mut self,s:&str);
        fn text_pop(&mut self)->Option<char>;
        fn text_cap(&self)->usize;
        fn text_clear(&mut self);
        fn text_reserve(&mut self,n:usize);
        fn text_set(&mut self,i:usize,v:Self::Unit);
    }
    impl Utf for String {
        fn from_text(s:&str)->Self {s.to_string()}
        fn text_push(&mut self,s:&str){push8(self,s)}
        fn text_pop(&mut self)->Option<char>{pop8(self)}
        fn text_cap(&self)->usize{self.capacity()}
        fn text_clear(&mut self){self.clear()}
        fn text_reserve(&mut self,n:usize){self.reserve(n)}
        fn text_set(&mut self,i:usize,v:Self::Unit){set8(self,i,v)}
    }
    impl Utf for Utf16 {
        fn from_text(s:&str)->Self {Self(s.encode_utf16().map(u16::to_ne_bytes).collect())}
        fn text_push(&mut self,s:&str){push16(self,s)}
        fn text_pop(&mut self)->Option<char>{pop16(self)}
        fn text_cap(&self)->usize{self.0.capacity()}
        fn text_clear(&mut self){self.0.clear()}
        fn text_reserve(&mut self,n:usize){self.0.reserve(n)}
        fn text_set(&mut self,i:usize,v:Self::Unit){set16(self,i,v)}
    }
    impl Utf for Utf32 {
        fn from_text(s:&str)->Self {Self(s.chars().map(encode32).collect())}
        fn text_push(&mut self,s:&str){push32(self,s)}
        fn text_pop(&mut self)->Option<char>{pop32(self)}
        fn text_cap(&self)->usize{self.0.capacity()}
        fn text_clear(&mut self){self.0.clear()}
        fn text_reserve(&mut self,n:usize){self.0.reserve(n)}
        fn text_set(&mut self,i:usize,v:Self::Unit){set32(self,i,v)}
    }
    impl std::fmt::Display for Utf16 { fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result { write!(f,"{}",self.text()) } }
    impl std::fmt::Display for Utf32 { fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result { write!(f,"{}",self.text()) } }
    fn boundary16(s:&[[u8; 2]],i:usize)->bool { i<=s.len() && (i==0 || i==s.len() || !(0xDC00..=0xDFFF).contains(&decode16(&s[i]))) }
    pub(crate) fn slice8(s:&str,lo:usize,hi:Option<usize>)->&str { &s[lo..hi.unwrap_or(s.len())] }
    pub(crate) fn slice16(s:&[[u8; 2]],lo:usize,hi:Option<usize>)->&[[u8; 2]] { let hi=hi.unwrap_or(s.len()); assert!(boundary16(s,lo)&&boundary16(s,hi),"character boundary"); &s[lo..hi] }
    pub(crate) fn slice32(s:&[[u8; 4]],lo:usize,hi:Option<usize>)->&[[u8; 4]] { &s[lo..hi.unwrap_or(s.len())] }
    pub(crate) fn trim16(s:&[[u8; 2]],start:bool,end:bool)->&[[u8; 2]] { let text=s.text(); let trimmed=match(start,end){(true,true)=>text.trim(),(true,false)=>text.trim_start(),_=>text.trim_end()}; let lo=text[..text.len()-text.trim_start().len()].encode_utf16().count(); let lo=if start{lo}else{0}; &s[lo..lo+trimmed.encode_utf16().count()] }
    pub(crate) fn trim32(s:&[[u8; 4]],start:bool,end:bool)->&[[u8; 4]] { let mut lo=0;let mut hi=s.len();if start{while lo<hi&&decode32(&s[lo]).is_whitespace(){lo+=1}}if end{while hi>lo&&decode32(&s[hi-1]).is_whitespace(){hi-=1}} &s[lo..hi] }
    pub(crate) fn push8(s:&mut String,t:&str){s.push_str(t)}
    pub(crate) fn push16(s:&mut Utf16,t:&str){s.0.extend(t.encode_utf16().map(u16::to_ne_bytes))}
    pub(crate) fn push32(s:&mut Utf32,t:&str){s.0.extend(t.chars().map(encode32))}
    pub(crate) fn pop8(s:&mut String)->Option<char>{s.pop()}
    pub(crate) fn pop16(s:&mut Utf16)->Option<char>{let c=s.runes().last()?;s.0.truncate(s.0.len()-c.len_utf16());Some(c)}
    pub(crate) fn pop32(s:&mut Utf32)->Option<char>{s.0.pop().as_ref().map(decode32)}
    pub(crate) fn set8(s:&mut String,i:usize,v:u8){assert!(s.is_char_boundary(i)&&s.is_char_boundary(i+1)&&v.is_ascii(),"character boundary");s.replace_range(i..i+1,std::str::from_utf8(&[v]).unwrap())}
    pub(crate) fn set16(s:&mut Utf16,i:usize,v:u16){assert!(i<s.len()&&boundary16(s,i)&&boundary16(s,i+1)&&!(0xD800..=0xDFFF).contains(&v),"character boundary");s.0[i]=v.to_ne_bytes()}
    pub(crate) fn set32(s:&mut Utf32,i:usize,v:char){s.0[i]=encode32(v)}
    type Unit16Iter<'a> = std::iter::Map<std::slice::Iter<'a, [u8; 2]>, fn(&[u8; 2]) -> u16>;
    type Rune32Iter<'a> = std::iter::Map<std::slice::Iter<'a, [u8; 4]>, fn(&[u8; 4]) -> char>;
    #[derive(Clone)]
    pub(crate) enum Runes<'a> {
        U8(std::str::Chars<'a>),
        U16(std::char::DecodeUtf16<Unit16Iter<'a>>),
        U32(Rune32Iter<'a>),
    }
    impl<'a> Runes<'a> {
        pub(crate) fn from8(s: &'a str) -> Self { Self::U8(s.chars()) }
        pub(crate) fn from16(s: &'a [[u8; 2]]) -> Self { Self::U16(std::char::decode_utf16(s.iter().map(decode16 as fn(&[u8; 2]) -> u16))) }
        pub(crate) fn from32(s: &'a [[u8; 4]]) -> Self { Self::U32(s.iter().map(decode32)) }
    }
    impl Iterator for Runes<'_> {
        type Item = char;
        fn next(&mut self) -> Option<char> {
            match self {
                Self::U8(iter) => iter.next(),
                Self::U16(iter) => iter.next().map(|c| c.expect("invalid UTF-16")),
                Self::U32(iter) => iter.next(),
            }
        }
    }

    // The width of an invalid span matches Rust's lossy decoders.
    pub(crate) trait TextUnit: Copy + Eq {
        const MAX_WIDTH: usize;
        fn next_part(data: &[Self]) -> (Option<char>, usize);
    }

    impl TextUnit for u8 {
        const MAX_WIDTH: usize = 4;
        fn next_part(data: &[Self]) -> (Option<char>, usize) {
            if data[0].is_ascii() {
                return (Some(data[0] as char), 1);
            }
            let prefix = &data[..data.len().min(Self::MAX_WIDTH)];
            let valid = match std::str::from_utf8(prefix) {
                Ok(s) => s,
                Err(err) if err.valid_up_to() == 0 => {
                    return (None, err.error_len().unwrap_or(prefix.len()));
                }
                Err(err) => std::str::from_utf8(&prefix[..err.valid_up_to()]).unwrap(),
            };
            let rune = valid.chars().next().unwrap();
            (Some(rune), rune.len_utf8())
        }
    }

    fn next16(first: u16, second: Option<u16>) -> (Option<char>, usize) {
        let rune = std::char::decode_utf16(std::iter::once(first).chain(second)).next().unwrap().ok();
        (rune, rune.map_or(1, char::len_utf16))
    }

    impl TextUnit for u16 {
        const MAX_WIDTH: usize = 2;
        fn next_part(data: &[Self]) -> (Option<char>, usize) {
            next16(data[0], data.get(1).copied())
        }
    }

    impl TextUnit for [u8; 2] {
        const MAX_WIDTH: usize = 2;
        fn next_part(data: &[Self]) -> (Option<char>, usize) {
            next16(decode16(&data[0]), data.get(1).map(decode16))
        }
    }

    impl TextUnit for [u8; 4] {
        const MAX_WIDTH: usize = 1;
        fn next_part(data: &[Self]) -> (Option<char>, usize) {
            (Some(decode32(&data[0])), 1)
        }
    }

    fn trim_bounds<U: TextUnit>(data: &[U], start: bool, end: bool) -> std::ops::Range<usize> {
        let mut lo = 0;
        let mut hi = data.len();
        if start {
            while lo < hi {
                let (rune, width) = U::next_part(&data[lo..hi]);
                if !rune.is_some_and(char::is_whitespace) {
                    break;
                }
                lo += width;
            }
        }
        if end {
            while lo < hi {
                // A valid scalar at the end starts within the last MAX_WIDTH units.
                let from = lo.max(hi.saturating_sub(U::MAX_WIDTH));
                let whitespace = (from..hi).rev().find(|&at| {
                    let (rune, width) = U::next_part(&data[at..hi]);
                    width == hi - at && rune.is_some_and(char::is_whitespace)
                });
                match whitespace {
                    Some(at) => hi = at,
                    None => break,
                }
            }
        }
        lo..hi
    }

    pub(crate) fn trim_units<U: TextUnit>(data: &[U], start: bool, end: bool) -> &[U] {
        &data[trim_bounds(data, start, end)]
    }

    pub(crate) fn trim_text8(data: &str, start: bool, end: bool) -> &str {
        &data[trim_bounds(data.as_bytes(), start, end)]
    }

    fn advance_match<U: Eq>(pattern: &[U], prefix: &[usize], mut matched: usize, unit: &U) -> usize {
        while matched > 0 && pattern[matched] != *unit {
            matched = prefix[matched - 1];
        }
        if pattern[matched] == *unit {
            matched += 1;
        }
        matched
    }

    fn each_part<U: TextUnit>(mut data: &[U], sep: &[U], mut part: impl FnMut(&[U])) {
        if sep.is_empty() {
            part(&data[..0]);
            while !data.is_empty() {
                let (_, width) = U::next_part(data);
                part(&data[..width]);
                data = &data[width..];
            }
            part(data);
            return;
        }
        if sep.len() == 1 {
            data.split(|unit| *unit == sep[0]).for_each(part);
            return;
        }
        if sep.len() > data.len() {
            part(data);
            return;
        }

        // Prefix lengths let both operations search for a literal in one pass.
        let mut prefix = vec![0; sep.len()];
        for i in 1..sep.len() {
            prefix[i] = advance_match(sep, &prefix, prefix[i - 1], &sep[i]);
        }
        let mut start = 0;
        let mut matched = 0;
        for (i, unit) in data.iter().enumerate() {
            matched = advance_match(sep, &prefix, matched, unit);
            if matched == sep.len() {
                let end = i + 1;
                part(&data[start..end - sep.len()]);
                start = end;
                matched = 0;
            }
        }
        part(&data[start..]);
    }

    pub(crate) fn split_units<U: TextUnit, T>(data: &[U], sep: &[U], mut build: impl FnMut(&[U]) -> T) -> Vec<T> {
        let mut parts = Vec::new();
        each_part(data, sep, |part| parts.push(build(part)));
        parts
    }

    pub(crate) fn replace_units<U: TextUnit>(data: &[U], from: &[U], to: &[U]) -> Vec<U> {
        let mut result = Vec::with_capacity(data.len());
        let mut first = true;
        each_part(data, from, |part| {
            if !first {
                result.extend_from_slice(to);
            }
            result.extend_from_slice(part);
            first = false;
        });
        result
    }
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
    use ::std::collections::VecDeque;
    use ::std::future::Future;
    use ::std::pin::Pin;
    use ::std::task::{Context, Poll, Waker};
    use ::std::sync::{Arc, Mutex, OnceLock};
    use ::std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    static FINISHED: AtomicU64 = AtomicU64::new(1);
    struct State<T> {
        value: Option<Result<Option<T>, super::ZrError>>,
        order: u64,
        observed: bool,
        handles: usize,
        wakers: Vec<Waker>,
    }
    pub(crate) struct Task<T> { state: Arc<Mutex<State<T>>> }
    impl<T> Clone for Task<T> {
        fn clone(&self) -> Self {
            self.state.lock().unwrap().handles += 1;
            Self { state: self.state.clone() }
        }
    }
    impl<T> Drop for Task<T> {
        fn drop(&mut self) {
            let mut s = self.state.lock().unwrap();
            s.handles -= 1;
            if s.handles == 0 && !s.observed {
                let error = s.value.as_ref().and_then(|value| value.as_ref().err()).cloned();
                drop(s);
                if let Some(error) = error { eprintln!("tarea huérfana: {}", error); }
            }
        }
    }
    fn receipt<T>() -> Task<T> { Task { state: Arc::new(Mutex::new(State { value: None, order: 0, observed: false, handles: 1, wakers: Vec::new() })) } }
    fn complete<T>(state: Arc<Mutex<State<T>>>, value: Result<T, Box<dyn ::std::any::Any + Send>>) {
        let value = value.map(Some).map_err(caught_error);
        let (orphan, wakers) = {
            let mut s = state.lock().unwrap();
            let orphan = if s.handles == 0 && !s.observed { value.as_ref().err().cloned() } else { None };
            s.order = FINISHED.fetch_add(1, Ordering::SeqCst);
            s.value = Some(value);
            (orphan, ::std::mem::take(&mut s.wakers))
        };
        for waker in wakers { waker.wake(); }
        if let Some(error) = orphan { eprintln!("tarea huérfana: {}", error); }
        if let Err(error) = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| drop(state))) {
            eprintln!("tarea huérfana: {}", message(error.as_ref()));
        }
    }
    fn listen<T>(s: &mut State<T>, cx: &Context<'_>) {
        if !s.wakers.iter().any(|w| w.will_wake(cx.waker())) { s.wakers.push(cx.waker().clone()); }
    }
    // A result can arrive on another worker between two receipt reads. Retry that
    // scan before choosing a winner from an inconsistent completion snapshot.
    fn scan_changed(epoch: u64, cx: &Context<'_>) -> bool {
        if FINISHED.load(Ordering::SeqCst) == epoch { return false; }
        cx.waker().wake_by_ref();
        true
    }
    impl<T> Task<T> {
        async fn poll_result(&self, extract: fn(&mut Option<T>) -> Option<T>) -> Result<T, super::ZrError> {
            ::std::future::poll_fn(|cx| {
                let mut s = self.state.lock().unwrap();
                s.observed = true;
                match &mut s.value {
                    Some(Ok(value)) => Poll::Ready(extract(value).ok_or_else(|| super::ZrError::from("el resultado de la tarea ya fue retirado".to_owned()))),
                    Some(Err(error)) => Poll::Ready(Err(error.clone())),
                    None => { listen(&mut s, cx); Poll::Pending }
                }
            }).await
        }
        pub(crate) async fn wait(self) -> Result<T, super::ZrError> {
            self.poll_result(Option::take).await
        }
        pub(crate) async fn wait_copy(&self) -> Result<T, super::ZrError> where T: Copy {
            self.poll_result(|value| *value).await
        }
    }
    // Own the pinned future: catching each poll also catches cleanup during unwinding.
    pub(super) struct Catch<F> { future: Option<Pin<Box<F>>>, origin: Option<u64> }
    pub(super) fn catch_future<F: Future>(future: F) -> Catch<F> { Catch { future: Some(Box::pin(future)), origin: None } }
    impl<F: Future> Future for Catch<F> {
        type Output = Result<F::Output, Box<dyn ::std::any::Any + Send>>;
        fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
            let this = self.get_mut();
            // SAVE_ORIGIN
            let value = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| this.future.as_mut().unwrap().as_mut().poll(cx)));
            let value = match value {
                Ok(Poll::Pending) => Poll::Pending,
                Ok(Poll::Ready(v)) => match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| drop(this.future.take()))) {
                    Ok(()) => Poll::Ready(Ok(v)), Err(e) => Poll::Ready(Err(e)),
                },
                Err(e) => {
                    // SAVE_PANIC
                    let _ = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| drop(this.future.take())));
                    // RESTORE_PANIC
                    Poll::Ready(Err(e))
                }
            };
            // RESTORE_ORIGIN
            value
        }
    }
    pub(super) fn all<T: Send + 'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<Vec<T>> {
        for t in &tasks { t.state.lock().unwrap().observed = true; }
        spawn(move || async move {
            let failure = ::std::future::poll_fn(|cx| {
                let epoch = FINISHED.load(Ordering::SeqCst);
                let mut pending = false;
                let mut failure = None;
                for task in &tasks {
                    let mut s = task.state.lock().unwrap();
                    match &s.value {
                        Some(Err(error)) => {
                            if failure.as_ref().map_or(true, |(order, _)| s.order < *order) { failure = Some((s.order, error.clone())); }
                        }
                        Some(Ok(_)) => {},
                        None => { pending = true; listen(&mut s, cx); }
                    }
                }
                if scan_changed(epoch, cx) { return Poll::Pending; }
                if failure.is_some() || !pending { Poll::Ready(failure) } else { Poll::Pending }
            }).await;
            if let Some((_, error)) = failure { raise(error); }
            let mut values = Vec::with_capacity(tasks.len());
            for task in tasks { values.push(task.poll_result(extract).await.unwrap_or_else(|error| raise(error))); }
            values
        })
    }
    pub(super) fn allSettled<T: Send + 'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<Vec<Result<T, super::ZrError>>> {
        for task in &tasks { task.state.lock().unwrap().observed = true; }
        spawn(move || async move {
            let mut values = Vec::with_capacity(tasks.len());
            for task in tasks { values.push(task.poll_result(extract).await); }
            values
        })
    }
    pub(super) fn race<T: Send + 'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<T> {
        for t in &tasks { t.state.lock().unwrap().observed = true; }
        spawn(move || async move {
            let winner = ::std::future::poll_fn(|cx| {
                let epoch = FINISHED.load(Ordering::SeqCst);
                let mut winner = None;
                for (index, task) in tasks.iter().enumerate() {
                    let mut s = task.state.lock().unwrap();
                    if s.value.is_some() {
                        if winner.map_or(true, |(_, order)| s.order < order) { winner = Some((index, s.order)); }
                    } else { listen(&mut s, cx); }
                }
                if scan_changed(epoch, cx) { return Poll::Pending; }
                match winner { Some((index, _)) => Poll::Ready(index), None => Poll::Pending }
            }).await;
            tasks.into_iter().nth(winner).unwrap().poll_result(extract).await.unwrap_or_else(|error| raise(error))
        })
    }
    pub(super) fn any<T: Send + 'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<T> {
        for task in &tasks { task.state.lock().unwrap().observed = true; }
        spawn(move || async move {
            let winner = ::std::future::poll_fn(|cx| {
                let epoch = FINISHED.load(Ordering::SeqCst);
                let mut winner = None;
                let mut last_error = None;
                let mut pending = false;
                for (index, task) in tasks.iter().enumerate() {
                    let mut state = task.state.lock().unwrap();
                    match &state.value {
                        Some(Ok(_)) => if winner.map_or(true, |(_, order)| state.order < order) { winner = Some((index, state.order)); },
                        Some(Err(error)) => if last_error.as_ref().map_or(true, |(order, _)| state.order > *order) { last_error = Some((state.order, error.clone())); },
                        None => { pending = true; listen(&mut state, cx); }
                    }
                }
                if scan_changed(epoch, cx) { return Poll::Pending; }
                if let Some((index, _)) = winner { Poll::Ready(Ok(index)) }
                else if pending { Poll::Pending }
                else { Poll::Ready(Err(last_error.map_or_else(|| super::ZrError::from("Async:any necesita al menos una tarea".to_owned()), |(_, error)| error))) }
            }).await;
            match winner {
                Ok(index) => tasks.into_iter().nth(index).unwrap().poll_result(extract).await.unwrap_or_else(|error| raise(error)),
                Err(error) => raise(error),
            }
        })
    }
    pub(super) fn thread<T, F, Fut>(body: F) -> Task<T>
    where T: Send + 'static, F: FnOnce() -> Fut + Send + 'static, Fut: Future<Output = T> {
        let task = receipt();
        let state = task.state.clone();
        ::std::thread::spawn(move || { complete(state, execute(catch_future(body()))); });
        task
    }
    pub(super) fn run_tasks<F: Future<Output = ()>>(main: F) {
        run(|| {});
        let result = execute(catch_future(main));
        if let Err(error) = result {
            eprintln!("limitación: {}", message(error.as_ref()));
            ::std::process::exit(1);
        }
    }

    // Pool jobs finish one poll or run one thread-confined future. Only Send
    // futures can be woken onto a different worker after their first poll.
    type Job = Box<dyn FnOnce() + Send>;
    type SendFuture = Pin<Box<dyn Future<Output = ()> + Send>>;
    struct Runnable {
        state: Mutex<RunState>,
    }
    struct RunState {
        future: Option<SendFuture>,
        notified: bool,
    }
    impl Runnable {
        fn poll(self: Arc<Self>) {
            let mut future = {
                let mut state = self.state.lock().unwrap();
                state.notified = false;
                state.future.take().unwrap()
            };
            let waker = Waker::from(self.clone());
            if future.as_mut().poll(&mut Context::from_waker(&waker)).is_pending() {
                let mut state = self.state.lock().unwrap();
                state.future = Some(future);
                if state.notified {
                    let task = self.clone();
                    enqueue(Box::new(move || task.poll()));
                }
            }
        }
    }
    impl ::std::task::Wake for Runnable {
        fn wake(self: Arc<Self>) { self.wake_by_ref(); }
        fn wake_by_ref(self: &Arc<Self>) {
            let mut state = self.state.lock().unwrap();
            if !state.notified {
                state.notified = true;
                if state.future.is_some() {
                    let task = self.clone();
                    enqueue(Box::new(move || task.poll()));
                }
            }
        }
    }

    struct Work {
        jobs: VecDeque<Job>,
        idle: Vec<::std::thread::Thread>,
        blocked: usize,
        replacements: usize,
    }
    static WORK: Mutex<Work> = Mutex::new(Work { jobs: VecDeque::new(), idle: Vec::new(), blocked: 0, replacements: 0 });
    static WORKERS: OnceLock<WorkerPool> = OnceLock::new();
    static STOP_WORKERS: AtomicBool = AtomicBool::new(false);
    pub(super) struct WorkerPool {
        join: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    }
    impl WorkerPool {
        fn stop(&self) {
            {
                let mut work = WORK.lock().unwrap();
                STOP_WORKERS.store(true, Ordering::Release);
                work.wake_all();
            }
            let join = self.join.lock().unwrap().take().unwrap();
            join();
        }
    }

    impl Work {
        fn wake_all(&mut self) {
            for thread in self.idle.drain(..) { thread.unpark(); }
        }
        fn compensate(&mut self) {
            if self.jobs.len() > self.idle.len() && self.replacements < self.blocked {
                self.replacements += 1;
                ::std::thread::spawn(|| service_queue(true));
            }
        }
    }
    fn enqueue(job: Job) {
        let mut work = WORK.lock().unwrap();
        work.jobs.push_back(job);
        work.compensate();
        if let Some(thread) = work.idle.pop() { thread.unpark(); }
    }

    ::std::thread_local! {
        static ON_POOL: ::std::cell::Cell<bool> = const { ::std::cell::Cell::new(false) };
    }
    struct BlockedWorker;
    impl BlockedWorker {
        fn enter() -> Option<Self> {
            if !ON_POOL.with(|pool| pool.replace(false)) { return None; }
            let mut work = WORK.lock().unwrap();
            work.blocked += 1;
            work.compensate();
            Some(Self)
        }
    }
    impl Drop for BlockedWorker {
        fn drop(&mut self) {
            let mut work = WORK.lock().unwrap();
            work.blocked -= 1;
            ON_POOL.with(|pool| pool.set(true));
            if work.replacements > work.blocked { work.wake_all(); }
        }
    }
    fn service_queue(replacement: bool) {
        ON_POOL.with(|pool| pool.set(true));
        let thread = ::std::thread::current();
        let mut work = WORK.lock().unwrap();
        loop {
            if STOP_WORKERS.load(Ordering::Acquire) || replacement && work.replacements > work.blocked {
                if replacement { work.replacements -= 1; }
                if !work.jobs.is_empty() {
                    if let Some(thread) = work.idle.pop() { thread.unpark(); }
                }
                return;
            }
            let local = if WorkerPool::SYNC_CALLBACKS { None } else { take_local() };
            let job = work.jobs.pop_front();
            if local.is_some() || job.is_some() {
                drop(work);
                if let Some((future, signal)) = local { poll_local(future, signal); }
                if let Some(job) = job { job(); }
                work = WORK.lock().unwrap();
            } else {
                work.idle.push(thread.clone());
                drop(work);
                ::std::thread::park();
                work = WORK.lock().unwrap();
                if let Some(i) = work.idle.iter().position(|t| t.id() == thread.id()) {
                    work.idle.swap_remove(i);
                }
            }
        }
    }
    fn run_worker(started: ::std::sync::mpsc::Sender<()>) {
        started.send(()).unwrap();
        service_queue(false);
    }
    fn worker_count() -> usize {
        ::std::thread::available_parallelism().map_or(2, |n| n.get().max(2))
    }

    fn queue_task<T: Send + 'static>(make_job: impl FnOnce(Arc<Mutex<State<T>>>) -> Job) -> Task<T> {
        WORKERS.get_or_init(start_workers);
        let task = receipt();
        enqueue(make_job(task.state.clone()));
        task
    }
    fn spawn<T, F, Fut>(body: F) -> Task<T>
    where T: Send + 'static, F: FnOnce() -> Fut + Send + 'static, Fut: Future<Output = T> + Send + 'static {
        queue_task(|state| Box::new(move || {
            let future = Box::pin(async move { complete(state, catch_future(body()).await); });
            Arc::new(Runnable { state: Mutex::new(RunState { future: Some(future), notified: false }) }).poll();
        }))
    }

    type LocalFuture = Pin<Box<dyn Future<Output = ()>>>;
    struct LocalWake {
        id: u64,
        thread: ::std::thread::Thread,
        ready: Arc<Mutex<VecDeque<u64>>>,
        queued: AtomicBool,
    }
    impl ::std::task::Wake for LocalWake {
        fn wake(self: Arc<Self>) { self.wake_by_ref(); }
        fn wake_by_ref(self: &Arc<Self>) {
            if !self.queued.swap(true, Ordering::AcqRel) {
                self.ready.lock().unwrap().push_back(self.id);
                self.thread.unpark();
            }
        }
    }
    #[derive(Default)]
    struct LocalJobs {
        next_id: u64,
        ready: Arc<Mutex<VecDeque<u64>>>,
        jobs: ::std::collections::HashMap<u64, (LocalFuture, Arc<LocalWake>)>,
    }
    ::std::thread_local! { static LOCAL: ::std::cell::RefCell<LocalJobs> = Default::default(); }
    fn start_local(future: LocalFuture) {
        let signal = LOCAL.with(|slot| {
            let mut local = slot.borrow_mut();
            let id = local.next_id;
            local.next_id += 1;
            Arc::new(LocalWake { id, thread: ::std::thread::current(), ready: local.ready.clone(), queued: AtomicBool::new(false) })
        });
        poll_local(future, signal);
    }
    fn poll_local(mut future: LocalFuture, signal: Arc<LocalWake>) {
        signal.queued.store(false, Ordering::Release);
        let waker = Waker::from(signal.clone());
        if future.as_mut().poll(&mut Context::from_waker(&waker)).is_pending() {
            LOCAL.with(|slot| slot.borrow_mut().jobs.insert(signal.id, (future, signal)));
        }
    }
    fn take_local() -> Option<(LocalFuture, Arc<LocalWake>)> {
        LOCAL.with(|slot| {
            let mut local = slot.borrow_mut();
            loop {
                let id = local.ready.lock().unwrap().pop_front()?;
                if let Some(job) = local.jobs.remove(&id) { return Some(job); }
            }
        })
    }

    // Select at the concrete launch site, where Rust knows whether the future is
    // Send. By-value method lookup wins over the borrowed fallback for local views.
    pub(super) struct Launch<Fut>(::std::marker::PhantomData<fn() -> Fut>);
    pub(super) fn launch_type<F, Fut>(_: &F) -> Launch<Fut> where F: FnOnce() -> Fut {
        Launch(::std::marker::PhantomData)
    }
    pub(super) trait LaunchTask<Fut: Future> {
        fn launch(self, body: impl FnOnce() -> Fut + Send + 'static) -> Task<Fut::Output>;
    }
    impl<Fut: Future + Send + 'static> LaunchTask<Fut> for Launch<Fut> where Fut::Output: Send + 'static {
        fn launch(self, body: impl FnOnce() -> Fut + Send + 'static) -> Task<Fut::Output> { spawn(body) }
    }
    impl<Fut: Future + 'static> LaunchTask<Fut> for &Launch<Fut> where Fut::Output: Send + 'static {
        fn launch(self, body: impl FnOnce() -> Fut + Send + 'static) -> Task<Fut::Output> {
            queue_task(|state| Box::new(move || {
                let future = async move { complete(state, catch_future(body()).await); };
                if WorkerPool::SYNC_CALLBACKS {
                    // A synchronous wait must never strand a sibling on this thread.
                    execute(future);
                } else {
                    start_local(Box::pin(future));
                }
            }))
        }
    }
    macro_rules! launch_task {
        ($body:expr) => {{
            use $crate::zr_rt::LaunchTask as _;
            let body = $body;
            $crate::zr_rt::launch_type(&body).launch(body)
        }};
    }
    pub(super) use launch_task;

    struct ThreadWake { thread: ::std::thread::Thread, ready: AtomicBool }
    impl ::std::task::Wake for ThreadWake {
        fn wake(self: Arc<Self>) { self.wake_by_ref(); }
        fn wake_by_ref(self: &Arc<Self>) {
            self.ready.store(true, Ordering::Release);
            self.thread.unpark();
        }
    }
    pub(super) fn execute<F: Future>(future: F) -> F::Output {
        let mut future = Box::pin(future);
        let signal = Arc::new(ThreadWake { thread: ::std::thread::current(), ready: AtomicBool::new(false) });
        let waker = Waker::from(signal.clone());
        let mut cx = Context::from_waker(&waker);
        let mut blocked = None;
        loop {
            if let Poll::Ready(value) = future.as_mut().poll(&mut cx) { return value; }
            if blocked.is_none() { blocked = BlockedWorker::enter(); }
            while !signal.ready.swap(false, Ordering::AcqRel) { ::std::thread::park(); }
        }
    }
    fn start_workers() -> WorkerPool {
        let count = worker_count();
        // Tokio owns the OS workers. Each blocking worker services many lightweight
        // futures until the process ends.
        let runtime = ::tokio::runtime::Builder::new_multi_thread().worker_threads(2).max_blocking_threads(count).build().unwrap();
        let (started, workers) = ::std::sync::mpsc::channel();
        let handles: Vec<_> = (0..count).map(|_| {
            let started = started.clone();
            runtime.spawn_blocking(move || run_worker(started))
        }).collect();
        for _ in 0..count { workers.recv().unwrap(); }
        let join = move || {
            for handle in handles { runtime.block_on(handle).unwrap(); }
        };
        WorkerPool { join: Mutex::new(Some(Box::new(join))) }
    }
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
impl crate::ZrPrint for char {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        if nested { crate::__zr_quote(out, ::std::iter::once(*self), '\''); } else { out.push(*self); }
    }
}
impl crate::ZrPrint for f64 {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        ::std::fmt::Write::write_fmt(out, format_args!("{}", self)).unwrap();
    }
}
impl crate::ZrPrint for i32 {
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
impl<T0, T1> crate::ZrPrint for (T0, T1) where T0: crate::ZrPrint, T1: crate::ZrPrint {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push('(');
        crate::ZrPrint::render(&(self).0, out, true);
        out.push_str(", ");
        crate::ZrPrint::render(&(self).1, out, true);
        out.push(')');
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
impl<T: crate::ZrPrint, const N: usize> crate::ZrPrint for [T; N] {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push('[');
        for (i, item) in (self).iter().enumerate() {
            if i != 0 { out.push_str(", "); }
            crate::ZrPrint::render(item, out, true);
        }
        out.push(']');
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

#[derive(PartialEq)]
#[derive(Clone)]
struct P {
    nombre: String,
    edad: i32,
}

fn ordenar(xs: &mut Vec<P>) {
    { let __zr_tmp_0 = &(::std::boxed::Box::new(|a: &P, b: &P| a.edad < b.edad)); let __zr_tmp_1 = &mut (*(xs)); __zr_tmp_1.sort_by(|__zr_tmp_2, __zr_tmp_3| if (__zr_tmp_0)(__zr_tmp_2, __zr_tmp_3) { ::std::cmp::Ordering::Less } else if (__zr_tmp_0)(__zr_tmp_3, __zr_tmp_2) { ::std::cmp::Ordering::Greater } else { ::std::cmp::Ordering::Equal });  };
}

fn mayor<T: ::std::clone::Clone + 'static + Send + Sync>(xs: &[T], antes: &(impl Fn(&T, &T) -> bool + Send + Sync)) -> Vec<T> {
    return { let __zr_tmp_6 = xs; let mut __zr_tmp_4 = __zr_tmp_6.iter(); let __zr_tmp_7 = antes; let mut __zr_tmp_8 = ::std::vec::Vec::new(); while let Some(__zr_tmp_5) = ::std::iter::Iterator::next(&mut __zr_tmp_4) { __zr_tmp_8.push(::std::clone::Clone::clone(__zr_tmp_5)); } __zr_tmp_8.sort_by(|__zr_tmp_10, __zr_tmp_11| if (__zr_tmp_7)(__zr_tmp_10, __zr_tmp_11) { ::std::cmp::Ordering::Less } else if (__zr_tmp_7)(__zr_tmp_11, __zr_tmp_10) { ::std::cmp::Ordering::Greater } else { ::std::cmp::Ordering::Equal }); __zr_tmp_8 };
}

fn lugar(xs: &[String], x: &str) -> Option<usize> {
    return { let __zr_tmp_14 = xs; let mut __zr_tmp_12 = __zr_tmp_14.iter(); let __zr_tmp_15 = x; let mut __zr_tmp_16 = None; let mut __zr_tmp_17: usize = 0; while let Some(__zr_tmp_13) = ::std::iter::Iterator::next(&mut __zr_tmp_12) { if (&(__zr_tmp_13.as_str())[..] == &(__zr_tmp_15)[..]) { __zr_tmp_16 = Some(__zr_tmp_17); break; } __zr_tmp_17 += 1; } __zr_tmp_16 };
}

fn numeros() -> crate::zr_rt::Yield<'static, i32> {
    return {
        crate::zr_rt::Yield::new(move |__zr_yield_18| async move {
            '__zr_blk_19: {
                __zr_yield_18.emit(3).await;
                __zr_yield_18.emit(1).await;
                __zr_yield_18.emit(2).await;
            }
        })
    };
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let mut xs: Vec<i32> = vec![1];
    { let __zr_tmp_20 = [2, 3]; let __zr_tmp_21 = &mut (xs); __zr_tmp_21.extend(__zr_tmp_20);  };
    { let __zr_tmp_22 = 4; let __zr_tmp_23 = [5]; let __zr_tmp_24 = 6; let __zr_tmp_25 = &mut (xs); __zr_tmp_25.push(__zr_tmp_22); __zr_tmp_25.extend(__zr_tmp_23); __zr_tmp_25.push(__zr_tmp_24);  };
    { let __zr_tmp_26 = [-1, 0]; let __zr_tmp_27 = &mut (xs); if 0usize > __zr_tmp_27.len() { panic!("index out of bounds"); } let mut __zr_tmp_28 = 0usize; let __zr_tmp_29 = __zr_tmp_26.len(); __zr_tmp_27.splice(__zr_tmp_28..__zr_tmp_28, __zr_tmp_26); __zr_tmp_28 += __zr_tmp_29;  };
    { let __zr_tmp_30 = 2usize; let __zr_tmp_31 = [9, 9]; let __zr_tmp_32 = &mut (xs); if __zr_tmp_30 > __zr_tmp_32.len() { panic!("index out of bounds"); } let mut __zr_tmp_33 = __zr_tmp_30; let __zr_tmp_34 = __zr_tmp_31.len(); __zr_tmp_32.splice(__zr_tmp_33..__zr_tmp_33, __zr_tmp_31); __zr_tmp_33 += __zr_tmp_34;  };
    println!("{}", { let mut __zr_out_35 = String::new(); crate::ZrPrint::render(&(xs), &mut __zr_out_35, false); __zr_out_35 });
    let mut ts: Vec<String> = vec![String::from("x")];
    { let __zr_tmp_36 = vec![String::from("y"), String::from("z")]; let __zr_tmp_37 = &mut (ts); __zr_tmp_37.extend(__zr_tmp_36);  };
    { let __zr_tmp_38 = 0usize; let __zr_tmp_39 = 2usize; let __zr_tmp_40 = &mut (ts); __zr_tmp_40.swap(__zr_tmp_38, __zr_tmp_39);  };
    println!("{} {} {} {}", { let mut __zr_out_41 = String::new(); crate::ZrPrint::render(&(ts), &mut __zr_out_41, false); __zr_out_41 }, ({ let __zr_tmp_44 = &(ts); let mut __zr_tmp_42 = __zr_tmp_44.iter(); let __zr_tmp_45 = "y"; let mut __zr_tmp_46 = None; let mut __zr_tmp_47: usize = 0; while let Some(__zr_tmp_43) = ::std::iter::Iterator::next(&mut __zr_tmp_42) { if (&(__zr_tmp_43.as_str())[..] == &(__zr_tmp_45)[..]) { __zr_tmp_46 = Some(__zr_tmp_47); break; } __zr_tmp_47 += 1; } __zr_tmp_46 }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), ({ let __zr_tmp_50 = &(ts); let mut __zr_tmp_48 = __zr_tmp_50.iter(); let __zr_tmp_51 = "q"; let mut __zr_tmp_52 = None; let mut __zr_tmp_53: usize = 0; while let Some(__zr_tmp_49) = ::std::iter::Iterator::next(&mut __zr_tmp_48) { if (&(__zr_tmp_49.as_str())[..] == &(__zr_tmp_51)[..]) { __zr_tmp_52 = Some(__zr_tmp_53); break; } __zr_tmp_53 += 1; } __zr_tmp_52 }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (lugar(&(ts), "x")).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let mut ps: Vec<P> = vec![P { nombre: String::from("Ana"), edad: 31 }, P { nombre: String::from("Luis"), edad: 28 }, P { nombre: String::from("Eva"), edad: 28 }];
    let por: Vec<P> = { let __zr_tmp_56 = &(ps); let mut __zr_tmp_54 = __zr_tmp_56.iter(); let __zr_tmp_57 = &(::std::boxed::Box::new(|a: &P, b: &P| a.nombre.as_str() > b.nombre.as_str())); let mut __zr_tmp_58 = ::std::vec::Vec::new(); while let Some(__zr_tmp_55) = ::std::iter::Iterator::next(&mut __zr_tmp_54) { __zr_tmp_58.push(::std::clone::Clone::clone(__zr_tmp_55)); } __zr_tmp_58.sort_by(|__zr_tmp_60, __zr_tmp_61| if (__zr_tmp_57)(__zr_tmp_60, __zr_tmp_61) { ::std::cmp::Ordering::Less } else if (__zr_tmp_57)(__zr_tmp_61, __zr_tmp_60) { ::std::cmp::Ordering::Greater } else { ::std::cmp::Ordering::Equal }); __zr_tmp_58 };
    println!("{}", { let mut __zr_out_62 = String::new(); crate::ZrPrint::render(&({ let __zr_tmp_65 = &(por); let mut __zr_tmp_63 = __zr_tmp_65.iter(); let __zr_tmp_66 = &(::std::boxed::Box::new(|p: &P| p.nombre.clone())); let mut __zr_tmp_67 = ::std::vec::Vec::new(); while let Some(__zr_tmp_64) = ::std::iter::Iterator::next(&mut __zr_tmp_63) { __zr_tmp_67.push((__zr_tmp_66)(__zr_tmp_64)); } __zr_tmp_67 }), &mut __zr_out_62, false); __zr_out_62 });
    ordenar(&mut ps);
    println!("{}", { let mut __zr_out_69 = String::new(); crate::ZrPrint::render(&({ let __zr_tmp_72 = &(ps); let mut __zr_tmp_70 = __zr_tmp_72.iter(); let __zr_tmp_73 = &(::std::boxed::Box::new(|p: &P| p.nombre.clone())); let mut __zr_tmp_74 = ::std::vec::Vec::new(); while let Some(__zr_tmp_71) = ::std::iter::Iterator::next(&mut __zr_tmp_70) { __zr_tmp_74.push((__zr_tmp_73)(__zr_tmp_71)); } __zr_tmp_74 }), &mut __zr_out_69, false); __zr_out_69 });
    println!("{}", ({ let __zr_tmp_78 = &(ps); let mut __zr_tmp_76 = __zr_tmp_78.iter(); let __zr_tmp_79 = &(P { nombre: String::from("Ana"), edad: 31 }); let mut __zr_tmp_80 = None; let mut __zr_tmp_81: usize = 0; while let Some(__zr_tmp_77) = ::std::iter::Iterator::next(&mut __zr_tmp_76) { if (__zr_tmp_77 == __zr_tmp_79) { __zr_tmp_80 = Some(__zr_tmp_81); break; } __zr_tmp_81 += 1; } __zr_tmp_80 }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let mut f: Vec<f64> = vec![2.5, -1.0, 0.5];
    { let __zr_tmp_82 = &(::std::boxed::Box::new(|a: f64, b: f64| a < b)); let __zr_tmp_83 = &mut (f); __zr_tmp_83.sort_by(|__zr_tmp_84, __zr_tmp_85| if (__zr_tmp_82)((*__zr_tmp_84), (*__zr_tmp_85)) { ::std::cmp::Ordering::Less } else if (__zr_tmp_82)((*__zr_tmp_85), (*__zr_tmp_84)) { ::std::cmp::Ordering::Greater } else { ::std::cmp::Ordering::Equal });  };
    println!("{} {}", { let mut __zr_out_86 = String::new(); crate::ZrPrint::render(&(f), &mut __zr_out_86, false); __zr_out_86 }, { let mut __zr_out_87 = String::new(); crate::ZrPrint::render(&({ let __zr_tmp_90 = &(f); let mut __zr_tmp_88 = __zr_tmp_90.iter().copied(); let __zr_tmp_91 = &(::std::boxed::Box::new(|a: f64, b: f64| a > b)); let mut __zr_tmp_92 = ::std::vec::Vec::new(); while let Some(__zr_tmp_89) = ::std::iter::Iterator::next(&mut __zr_tmp_88) { __zr_tmp_92.push(__zr_tmp_89); } __zr_tmp_92.sort_by(|__zr_tmp_94, __zr_tmp_95| if (__zr_tmp_91)((*__zr_tmp_94), (*__zr_tmp_95)) { ::std::cmp::Ordering::Less } else if (__zr_tmp_91)((*__zr_tmp_95), (*__zr_tmp_94)) { ::std::cmp::Ordering::Greater } else { ::std::cmp::Ordering::Equal }); __zr_tmp_92 }), &mut __zr_out_87, false); __zr_out_87 });
    println!("{} {} {} {}", { let mut __zr_out_96 = String::new(); crate::ZrPrint::render(&({ let mut __zr_tmp_97 = numeros(); let mut __zr_tmp_100 = ::std::vec::Vec::new(); while let Some(__zr_tmp_98) = __zr_tmp_97.next().await { __zr_tmp_100.push(__zr_tmp_98); } __zr_tmp_100.sort(); __zr_tmp_100 }), &mut __zr_out_96, false); __zr_out_96 }, ({ let mut __zr_tmp_102 = numeros(); let __zr_tmp_104 = 2; let mut __zr_tmp_105 = None; let mut __zr_tmp_106: usize = 0; while let Some(__zr_tmp_103) = __zr_tmp_102.next().await { if __zr_tmp_103 == __zr_tmp_104 { __zr_tmp_105 = Some(__zr_tmp_106); break; } __zr_tmp_106 += 1; } __zr_tmp_105 }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), { let mut __zr_out_107 = String::new(); crate::ZrPrint::render(&({ let mut __zr_tmp_108 = crate::__zr_text::Runes::from8("cab"); let mut __zr_tmp_111 = ::std::vec::Vec::new(); while let Some(__zr_tmp_109) = ::std::iter::Iterator::next(&mut __zr_tmp_108) { __zr_tmp_111.push(__zr_tmp_109); } __zr_tmp_111.sort(); __zr_tmp_111 }), &mut __zr_out_107, false); __zr_out_107 }, { let mut __zr_out_113 = String::new(); crate::ZrPrint::render(&(__zr_concrete_7(&(vec![String::from("b"), String::from("a")]), &(::std::boxed::Box::new(|x: &str, y: &str| x < y)))), &mut __zr_out_113, false); __zr_out_113 });
    let mut fijo: [i32; 3] = [3, 1, 2];
    { let __zr_tmp_114 = &(::std::boxed::Box::new(|a: i32, b: i32| a > b)); let __zr_tmp_115 = &mut (fijo); __zr_tmp_115.sort_by(|__zr_tmp_116, __zr_tmp_117| if (__zr_tmp_114)((*__zr_tmp_116), (*__zr_tmp_117)) { ::std::cmp::Ordering::Less } else if (__zr_tmp_114)((*__zr_tmp_117), (*__zr_tmp_116)) { ::std::cmp::Ordering::Greater } else { ::std::cmp::Ordering::Equal });  };
    println!("{} {} {}", { let mut __zr_out_118 = String::new(); crate::ZrPrint::render(&(fijo), &mut __zr_out_118, false); __zr_out_118 }, { let mut __zr_out_119 = String::new(); crate::ZrPrint::render(&({ let __zr_tmp_122 = &(fijo); let mut __zr_tmp_120 = __zr_tmp_122.iter().copied(); let mut __zr_tmp_124 = ::std::vec::Vec::new(); while let Some(__zr_tmp_121) = ::std::iter::Iterator::next(&mut __zr_tmp_120) { __zr_tmp_124.push(__zr_tmp_121); } __zr_tmp_124.sort(); __zr_tmp_124 }), &mut __zr_out_119, false); __zr_out_119 }, ({ let __zr_tmp_128 = &(fijo); let mut __zr_tmp_126 = __zr_tmp_128.iter().copied(); let __zr_tmp_129 = 1; let mut __zr_tmp_130 = None; let mut __zr_tmp_131: usize = 0; while let Some(__zr_tmp_127) = ::std::iter::Iterator::next(&mut __zr_tmp_126) { if __zr_tmp_127 == __zr_tmp_129 { __zr_tmp_130 = Some(__zr_tmp_131); break; } __zr_tmp_131 += 1; } __zr_tmp_130 }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    { let __zr_tmp_132 = 7; let __zr_tmp_133 = &mut (fijo); __zr_tmp_133.fill(__zr_tmp_132);  };
    { let __zr_tmp_134 = String::from("n"); let __zr_tmp_135 = &mut (ts); __zr_tmp_135.fill(__zr_tmp_134);  };
    println!("{} {}", { let mut __zr_out_136 = String::new(); crate::ZrPrint::render(&(fijo), &mut __zr_out_136, false); __zr_out_136 }, { let mut __zr_out_137 = String::new(); crate::ZrPrint::render(&(ts), &mut __zr_out_137, false); __zr_out_137 });
    println!("{}", { let __zr_tmp_138: &[String] = &(&(vec![String::from("a"), String::from("b"), String::from("c")]))[..]; let __zr_tmp_139 = &(", ")[..]; __zr_tmp_138.join(__zr_tmp_139) });
    println!("[{}]", { let __zr_tmp_140: &[String] = &(&(vec![]))[..]; let __zr_tmp_141 = &("-")[..]; __zr_tmp_140.join(__zr_tmp_141) });
    println!("{}", { let __zr_tmp_142: &[String] = &(&(crate::__zr_text::split_units(("1,2,3").as_bytes(), (",").as_bytes(), |__zr_tmp_144| ::std::string::String::from_utf8(__zr_tmp_144.to_vec()).expect("valid UTF-8"))))[..]; let __zr_tmp_143 = &(&(ps)[(0) as usize].nombre)[..]; __zr_tmp_142.join(__zr_tmp_143) });
    println!("{}", { let mut __zr_out_145 = String::new(); crate::ZrPrint::render(&({ let __zr_tmp_146: &[Vec<i32>] = &(&(vec![vec![1, 2], vec![3], vec![]]))[..]; let __zr_tmp_147 = &(&(vec![0]))[..]; __zr_tmp_146.join(__zr_tmp_147) }), &mut __zr_out_145, false); __zr_out_145 });
    println!("{}", { let mut __zr_out_148 = String::new(); crate::ZrPrint::render(&({ let __zr_tmp_149: &[Vec<String>] = &(&(vec![vec![String::from("a")], vec![String::from("b")]]))[..]; let __zr_tmp_150 = &(&(vec![]))[..]; __zr_tmp_149.join(__zr_tmp_150) }), &mut __zr_out_148, false); __zr_out_148 });
    let mut m: ::zrrt::collections::HashMap<String, i32> = ::zrrt::collections::HashMap::<String, i32>::new();
    (m).set(String::from("b"), 2);
    (m).set(String::from("a"), 1);
    let claves: Vec<String> = { let __zr_tmp_153 = &m; let mut __zr_tmp_151 = __zr_tmp_153.keys(); let mut __zr_tmp_155 = ::std::vec::Vec::new(); while let Some(__zr_tmp_152) = ::std::iter::Iterator::next(&mut __zr_tmp_151) { __zr_tmp_155.push(::std::clone::Clone::clone(__zr_tmp_152)); } __zr_tmp_155.sort(); __zr_tmp_155 };
    println!("{} {} {}", { let mut __zr_out_157 = String::new(); crate::ZrPrint::render(&(claves), &mut __zr_out_157, false); __zr_out_157 }, ({ let __zr_tmp_160 = &m; let mut __zr_tmp_158 = __zr_tmp_160.keys(); let __zr_tmp_161 = "a"; let mut __zr_tmp_162 = None; let mut __zr_tmp_163: usize = 0; while let Some(__zr_tmp_159) = ::std::iter::Iterator::next(&mut __zr_tmp_158) { if (&(__zr_tmp_159.as_str())[..] == &(__zr_tmp_161)[..]) { __zr_tmp_162 = Some(__zr_tmp_163); break; } __zr_tmp_163 += 1; } __zr_tmp_162 }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), { let mut __zr_out_164 = String::new(); crate::ZrPrint::render(&({ let __zr_tmp_167 = &m; let mut __zr_tmp_165 = __zr_tmp_167.values().copied(); let __zr_tmp_168 = &(::std::boxed::Box::new(|x: i32, y: i32| x < y)); let mut __zr_tmp_169 = ::std::vec::Vec::new(); while let Some(__zr_tmp_166) = ::std::iter::Iterator::next(&mut __zr_tmp_165) { __zr_tmp_169.push(__zr_tmp_166); } __zr_tmp_169.sort_by(|__zr_tmp_171, __zr_tmp_172| if (__zr_tmp_168)((*__zr_tmp_171), (*__zr_tmp_172)) { ::std::cmp::Ordering::Less } else if (__zr_tmp_168)((*__zr_tmp_172), (*__zr_tmp_171)) { ::std::cmp::Ordering::Greater } else { ::std::cmp::Ordering::Equal }); __zr_tmp_169 }), &mut __zr_out_164, false); __zr_out_164 });
    (m).set(String::from("c"), 3);
    println!("{} {}", { let mut __zr_out_173 = String::new(); crate::ZrPrint::render(&(claves), &mut __zr_out_173, false); __zr_out_173 }, { let mut __zr_out_174 = String::new(); crate::ZrPrint::render(&({ let __zr_tmp_177 = &m; let mut __zr_tmp_175 = __zr_tmp_177.iter(); let __zr_tmp_178 = &(::std::boxed::Box::new(|x: &(String, i32), y: &(String, i32)| x.1 < y.1)); let mut __zr_tmp_179 = ::std::vec::Vec::new(); while let Some(__zr_tmp_176) = ::std::iter::Iterator::next(&mut __zr_tmp_175) { __zr_tmp_179.push(::std::clone::Clone::clone(__zr_tmp_176)); } __zr_tmp_179.sort_by(|__zr_tmp_181, __zr_tmp_182| if (__zr_tmp_178)(__zr_tmp_181, __zr_tmp_182) { ::std::cmp::Ordering::Less } else if (__zr_tmp_178)(__zr_tmp_182, __zr_tmp_181) { ::std::cmp::Ordering::Greater } else { ::std::cmp::Ordering::Equal }); __zr_tmp_179 }), &mut __zr_out_174, false); __zr_out_174 });
    let mut veces: i32 = 0;
    let mut c: Vec<i32> = vec![3, 2, 1];
    { let __zr_tmp_183 = &mut (|a: i32, b: i32| {
        veces += 1;
        return a < b;
    }); let __zr_tmp_184 = &mut (c); __zr_tmp_184.sort_by(|__zr_tmp_185, __zr_tmp_186| if (__zr_tmp_183)((*__zr_tmp_185), (*__zr_tmp_186)) { ::std::cmp::Ordering::Less } else if (__zr_tmp_183)((*__zr_tmp_186), (*__zr_tmp_185)) { ::std::cmp::Ordering::Greater } else { ::std::cmp::Ordering::Equal });  };
    println!("{} {}", { let mut __zr_out_187 = String::new(); crate::ZrPrint::render(&(c), &mut __zr_out_187, false); __zr_out_187 }, veces > 0);
}

pub(crate) fn __zr_concrete_7(xs: &[String], antes: &(impl Fn(&str, &str) -> bool + Send + Sync)) -> Vec<String> {
    return { let __zr_tmp_190 = xs; let mut __zr_tmp_188 = __zr_tmp_190.iter(); let __zr_tmp_191 = antes; let mut __zr_tmp_192 = ::std::vec::Vec::new(); while let Some(__zr_tmp_189) = ::std::iter::Iterator::next(&mut __zr_tmp_188) { __zr_tmp_192.push(::std::clone::Clone::clone(__zr_tmp_189)); } __zr_tmp_192.sort_by(|__zr_tmp_194, __zr_tmp_195| if (__zr_tmp_191)(__zr_tmp_194.as_str(), __zr_tmp_195.as_str()) { ::std::cmp::Ordering::Less } else if (__zr_tmp_191)(__zr_tmp_195.as_str(), __zr_tmp_194.as_str()) { ::std::cmp::Ordering::Greater } else { ::std::cmp::Ordering::Equal }); __zr_tmp_192 };
}

impl crate::zr_rt::WorkerPool { const SYNC_CALLBACKS: bool = false; }
