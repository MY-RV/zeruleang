#![forbid(unsafe_code)]
// Generado por zer desde v0_s02_arrays_iterable.zr. No editar.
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

pub(crate) trait __ZrNext: ::std::iter::Iterator {
    fn zr_step(&mut self) -> (Self::Item, bool);
}
trait __ZrCursor<T>: 'static + Send + Sync {
    fn step_cursor(&mut self) -> (T, bool);
    fn copy_cursor(&self) -> ::std::boxed::Box<dyn __ZrCursor<T>>;
}
impl<T: 'static, I: __ZrNext<Item = T> + ::std::clone::Clone + 'static + Send + Sync> __ZrCursor<T> for I {
    fn step_cursor(&mut self) -> (T, bool) { self.zr_step() }
    fn copy_cursor(&self) -> ::std::boxed::Box<dyn __ZrCursor<T>> { ::std::boxed::Box::new(self.clone()) }
}
pub(crate) struct __ZrIterator<T: 'static>(::std::boxed::Box<dyn __ZrCursor<T>>);
impl<T: 'static> ::std::clone::Clone for __ZrIterator<T> { fn clone(&self) -> Self { Self(self.0.copy_cursor()) } }
impl<T: 'static> ::std::iter::Iterator for __ZrIterator<T> {
    type Item = T;
    fn next(&mut self) -> ::std::option::Option<T> {
        let (value, done) = self.zr_step();
        if done { ::std::option::Option::None } else { ::std::option::Option::Some(value) }
    }
}
impl<T: 'static> __ZrNext for __ZrIterator<T> {
    fn zr_step(&mut self) -> (T, bool) { self.0.step_cursor() }
}
trait __ZrNativeCursor<T>: 'static + Send + Sync {
    fn step_native(&mut self) -> ::std::option::Option<T>;
    fn copy_native(&self) -> ::std::boxed::Box<dyn __ZrNativeCursor<T>>;
}
impl<T: 'static, I: ::std::iter::Iterator<Item = T> + ::std::clone::Clone + 'static + Send + Sync> __ZrNativeCursor<T> for I {
    fn step_native(&mut self) -> ::std::option::Option<T> { ::std::iter::Iterator::next(self) }
    fn copy_native(&self) -> ::std::boxed::Box<dyn __ZrNativeCursor<T>> { ::std::boxed::Box::new(self.clone()) }
}
pub(crate) struct __ZrTraversal<T: 'static>(::std::boxed::Box<dyn __ZrNativeCursor<T>>);
impl<T: 'static> ::std::clone::Clone for __ZrTraversal<T> { fn clone(&self) -> Self { Self(self.0.copy_native()) } }
impl<T: 'static> ::std::iter::Iterator for __ZrTraversal<T> {
    type Item = T;
    fn next(&mut self) -> ::std::option::Option<T> { self.0.step_native() }
}
pub(crate) trait __ZrIterableTrait<T: 'static> { fn zr_iterator(&self) -> __ZrTraversal<T>; }
pub(crate) struct __ZrIterable<T: 'static>(::std::sync::Arc<dyn ::std::ops::Fn() -> __ZrTraversal<T> + Send + Sync>);
impl<T: 'static> ::std::clone::Clone for __ZrIterable<T> { fn clone(&self) -> Self { Self(self.0.clone()) } }
impl<T: 'static> __ZrIterableTrait<T> for __ZrIterable<T> { fn zr_iterator(&self) -> __ZrTraversal<T> { (self.0)() } }
impl<T: ::std::marker::Copy + 'static + Send + Sync> __ZrIterableTrait<T> for ::std::vec::Vec<T> { fn zr_iterator(&self) -> __ZrTraversal<T> { __ZrTraversal(::std::boxed::Box::new(self.iter().copied().collect::<::std::vec::Vec<_>>().into_iter())) } }

#[derive(Clone, Copy)]
struct Cursor {
    left: i32,
}

#[derive(Clone, Copy)]
struct Count {
    n: i32,
}

impl Cursor {
    fn next(&mut self) -> (i32, bool) {
        if self.left == 0 {
            return (0, true);
        }
        self.left -= 1;
        return (self.left + 1, false);
    }
}

impl Count {
    fn __zr_iterator(&self) -> crate::__ZrIterator<i32> {
        return crate::__ZrIterator(::std::boxed::Box::new(Cursor { left: self.n }));
    }
}

impl ::std::iter::Iterator for Cursor {
    type Item = i32;
    fn next(&mut self) -> ::std::option::Option<Self::Item> {
        let (value, done) = crate::__ZrNext::zr_step(self);
        if done { None } else { Some(value) }
    }
}

impl crate::__ZrNext for Cursor {
    fn zr_step(&mut self) -> (Self::Item, bool) { <Cursor>::next(self) }
}

impl crate::__ZrIterableTrait<i32> for Count {
    fn zr_iterator(&self) -> crate::__ZrTraversal<i32> { crate::__ZrTraversal(::std::boxed::Box::new(self.__zr_iterator())) }
}
impl<'a> ::std::iter::IntoIterator for &'a Count {
    type Item = i32;
    type IntoIter = crate::__ZrTraversal<Self::Item>;
    fn into_iter(self) -> Self::IntoIter { crate::__ZrTraversal(::std::boxed::Box::new(self.__zr_iterator())) }
}

fn sequence() -> crate::zr_rt::Yield<'static, i32> {
    return {
        crate::zr_rt::Yield::new(move |__zr_yield_0| async move {
            '__zr_blk_1: {
                __zr_yield_0.emit(1).await;
                __zr_yield_0.emit(2).await;
                __zr_yield_0.emit(3).await;
            }
        })
    };
}

fn double(n: i32) -> i64 {
    return i64::from(n) + 0i64 + i64::from(n);
}

fn showAll<I: ::std::clone::Clone + 'static + Send + Sync + crate::__ZrIterableTrait<i32>>(items: &I) {
    let mut __zr_found_5: bool = false;
    let primero: Option<i32> = { let mut __zr_tmp_2 = crate::__ZrIterableTrait::zr_iterator(items); let __zr_tmp_4 = 0usize; let mut __zr_tmp_5 = None; let mut __zr_tmp_6: usize = 0; while let Some(__zr_tmp_3) = ::std::iter::Iterator::next(&mut __zr_tmp_2) { if __zr_tmp_6 == __zr_tmp_4 { __zr_tmp_5 = Some(__zr_tmp_3); __zr_found_5 = true; break; } __zr_tmp_6 += 1; } __zr_tmp_5 };
    let _: Option<ZrError> = (if __zr_found_5 { None } else { Some(ZrError::from(String::from("no hay un elemento en esa posición"))) });
    println!("generic {} {}", (primero).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), { let mut __zr_tmp_7 = crate::__ZrIterableTrait::zr_iterator(items); let __zr_tmp_9 = 2; let mut __zr_tmp_10 = false; while let Some(__zr_tmp_8) = ::std::iter::Iterator::next(&mut __zr_tmp_7) { if __zr_tmp_8 == __zr_tmp_9 { __zr_tmp_10 = true; break; } } __zr_tmp_10 });
    let mapped: Vec<i32> = { let mut __zr_tmp_12 = crate::__ZrIterableTrait::zr_iterator(items); let __zr_tmp_14 = &(::std::boxed::Box::new(|n: i32| n + 1)); let mut __zr_tmp_15 = ::std::vec::Vec::new(); while let Some(__zr_tmp_13) = ::std::iter::Iterator::next(&mut __zr_tmp_12) { __zr_tmp_15.push((__zr_tmp_14)(__zr_tmp_13)); } __zr_tmp_15 };
    let filtered: Vec<i32> = { let mut __zr_tmp_17 = crate::__ZrIterableTrait::zr_iterator(items); let __zr_tmp_19 = &(::std::boxed::Box::new(|n: i32| n > 1)); let mut __zr_tmp_20 = ::std::vec::Vec::new(); while let Some(__zr_tmp_18) = ::std::iter::Iterator::next(&mut __zr_tmp_17) { if (__zr_tmp_19)(__zr_tmp_18) { __zr_tmp_20.push(__zr_tmp_18); } } __zr_tmp_20 };
    println!("generic-lists {} {}", (mapped)[(0) as usize], ((filtered).len()));
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let xs: Vec<i32> = vec![1, 2, 3];
    let mut __zr_found_7: bool = false;
    let x0: Option<i32> = (&(xs)).get(0usize).inspect(|_| __zr_found_7 = true).copied();
    let _: Option<ZrError> = (if __zr_found_7 { None } else { Some(ZrError::from(String::from("no hay un elemento en esa posición"))) });
    let mut __zr_found_8: bool = false;
    let _: Option<i32> = (&(xs)).get(3usize).inspect(|_| __zr_found_8 = true).copied();
    let fuera: Option<ZrError> = (if __zr_found_8 { None } else { Some(ZrError::from(String::from("no hay un elemento en esa posición"))) });
    println!("get {} {}", (x0).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (fuera).is_some());
    println!("contains {} {}", { let __zr_tmp_24 = &(xs); let mut __zr_tmp_22 = __zr_tmp_24.iter().copied(); let __zr_tmp_25 = 2; let mut __zr_tmp_26 = false; while let Some(__zr_tmp_23) = ::std::iter::Iterator::next(&mut __zr_tmp_22) { if __zr_tmp_23 == __zr_tmp_25 { __zr_tmp_26 = true; break; } } __zr_tmp_26 }, { let __zr_tmp_30 = &(xs); let mut __zr_tmp_28 = __zr_tmp_30.iter().copied(); let __zr_tmp_31 = 4; let mut __zr_tmp_32 = false; while let Some(__zr_tmp_29) = ::std::iter::Iterator::next(&mut __zr_tmp_28) { if __zr_tmp_29 == __zr_tmp_31 { __zr_tmp_32 = true; break; } } __zr_tmp_32 });
    let mapped: Vec<i64> = { let __zr_tmp_36 = &(xs); let mut __zr_tmp_34 = __zr_tmp_36.iter().copied(); let __zr_tmp_37 = &((::std::boxed::Box::new(double) as ::std::boxed::Box<dyn Fn(i32) -> i64 + Send + Sync>)); let mut __zr_tmp_38 = ::std::vec::Vec::new(); while let Some(__zr_tmp_35) = ::std::iter::Iterator::next(&mut __zr_tmp_34) { __zr_tmp_38.push((__zr_tmp_37)(__zr_tmp_35)); } __zr_tmp_38 };
    let filtered: Vec<i32> = { let __zr_tmp_42 = &(xs); let mut __zr_tmp_40 = __zr_tmp_42.iter().copied(); let __zr_tmp_43 = &(::std::boxed::Box::new(|n: i32| n > 1)); let mut __zr_tmp_44 = ::std::vec::Vec::new(); while let Some(__zr_tmp_41) = ::std::iter::Iterator::next(&mut __zr_tmp_40) { if (__zr_tmp_43)(__zr_tmp_41) { __zr_tmp_44.push(__zr_tmp_41); } } __zr_tmp_44 };
    println!("arrays {} {} {} {} {}", (mapped)[(0) as usize], (mapped)[(2) as usize], ((filtered).len()), (filtered)[(0) as usize], ((xs).len()));
    let empty: Vec<i32> = vec![];
    let mut __zr_found_9: bool = false;
    let nada: Option<i32> = (&(empty)).get(0usize).inspect(|_| __zr_found_9 = true).copied();
    let _: Option<ZrError> = (if __zr_found_9 { None } else { Some(ZrError::from(String::from("no hay un elemento en esa posición"))) });
    println!("empty {} {} {} {}", !(nada).is_some(), { let __zr_tmp_48 = &(empty); let mut __zr_tmp_46 = __zr_tmp_48.iter().copied(); let __zr_tmp_49 = 1; let mut __zr_tmp_50 = false; while let Some(__zr_tmp_47) = ::std::iter::Iterator::next(&mut __zr_tmp_46) { if __zr_tmp_47 == __zr_tmp_49 { __zr_tmp_50 = true; break; } } __zr_tmp_50 }, (({ let __zr_tmp_54 = &(empty); let mut __zr_tmp_52 = __zr_tmp_54.iter().copied(); let __zr_tmp_55 = &(::std::boxed::Box::new(|n: i32| n + 1)); let mut __zr_tmp_56 = ::std::vec::Vec::new(); while let Some(__zr_tmp_53) = ::std::iter::Iterator::next(&mut __zr_tmp_52) { __zr_tmp_56.push((__zr_tmp_55)(__zr_tmp_53)); } __zr_tmp_56 }).len()), (({ let __zr_tmp_60 = &(empty); let mut __zr_tmp_58 = __zr_tmp_60.iter().copied(); let __zr_tmp_61 = &(::std::boxed::Box::new(|n: i32| true)); let mut __zr_tmp_62 = ::std::vec::Vec::new(); while let Some(__zr_tmp_59) = ::std::iter::Iterator::next(&mut __zr_tmp_58) { if (__zr_tmp_61)(__zr_tmp_59) { __zr_tmp_62.push(__zr_tmp_59); } } __zr_tmp_62 }).len()));
    let items: Count = Count { n: 3 };
    let mut __zr_found_10: bool = false;
    let i0: Option<i32> = { let mut __zr_tmp_64 = items.__zr_iterator(); let __zr_tmp_66 = 0usize; let mut __zr_tmp_67 = None; let mut __zr_tmp_68: usize = 0; while let Some(__zr_tmp_65) = ::std::iter::Iterator::next(&mut __zr_tmp_64) { if __zr_tmp_68 == __zr_tmp_66 { __zr_tmp_67 = Some(__zr_tmp_65); __zr_found_10 = true; break; } __zr_tmp_68 += 1; } __zr_tmp_67 };
    let _: Option<ZrError> = (if __zr_found_10 { None } else { Some(ZrError::from(String::from("no hay un elemento en esa posición"))) });
    let mut __zr_found_11: bool = false;
    let i9: Option<i32> = { let mut __zr_tmp_69 = items.__zr_iterator(); let __zr_tmp_71 = 9usize; let mut __zr_tmp_72 = None; let mut __zr_tmp_73: usize = 0; while let Some(__zr_tmp_70) = ::std::iter::Iterator::next(&mut __zr_tmp_69) { if __zr_tmp_73 == __zr_tmp_71 { __zr_tmp_72 = Some(__zr_tmp_70); __zr_found_11 = true; break; } __zr_tmp_73 += 1; } __zr_tmp_72 };
    let _: Option<ZrError> = (if __zr_found_11 { None } else { Some(ZrError::from(String::from("no hay un elemento en esa posición"))) });
    println!("user {} {} {} {}", (i0).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), !(i9).is_some(), { let mut __zr_tmp_74 = items.__zr_iterator(); let __zr_tmp_76 = 2; let mut __zr_tmp_77 = false; while let Some(__zr_tmp_75) = ::std::iter::Iterator::next(&mut __zr_tmp_74) { if __zr_tmp_75 == __zr_tmp_76 { __zr_tmp_77 = true; break; } } __zr_tmp_77 }, { let mut __zr_tmp_79 = items.__zr_iterator(); let __zr_tmp_81 = 5; let mut __zr_tmp_82 = false; while let Some(__zr_tmp_80) = ::std::iter::Iterator::next(&mut __zr_tmp_79) { if __zr_tmp_80 == __zr_tmp_81 { __zr_tmp_82 = true; break; } } __zr_tmp_82 });
    let userMapped: Vec<i32> = { let mut __zr_tmp_84 = items.__zr_iterator(); let __zr_tmp_86 = &(::std::boxed::Box::new(|n: i32| n * 2)); let mut __zr_tmp_87 = ::std::vec::Vec::new(); while let Some(__zr_tmp_85) = ::std::iter::Iterator::next(&mut __zr_tmp_84) { __zr_tmp_87.push((__zr_tmp_86)(__zr_tmp_85)); } __zr_tmp_87 };
    let userFiltered: Vec<i32> = { let mut __zr_tmp_89 = items.__zr_iterator(); let __zr_tmp_91 = &(::std::boxed::Box::new(|n: i32| n > 1)); let mut __zr_tmp_92 = ::std::vec::Vec::new(); while let Some(__zr_tmp_90) = ::std::iter::Iterator::next(&mut __zr_tmp_89) { if (__zr_tmp_91)(__zr_tmp_90) { __zr_tmp_92.push(__zr_tmp_90); } } __zr_tmp_92 };
    println!("user-lists {} {} {} {}", (userMapped)[(0) as usize], (userMapped)[(2) as usize], ((userFiltered).len()), (userFiltered)[(0) as usize]);
    let itemsForAbstract: Count = items.clone();
    let r#abstract: crate::__ZrIterable<i32> = { let __zr_tmp_94 = itemsForAbstract; crate::__ZrIterable(::std::sync::Arc::new(move || crate::__ZrIterableTrait::zr_iterator(&__zr_tmp_94))) };
    println!("abstract {}", { let mut __zr_tmp_95 = crate::__ZrIterableTrait::zr_iterator(&(r#abstract)); let __zr_tmp_97 = 2; let mut __zr_tmp_98 = false; while let Some(__zr_tmp_96) = ::std::iter::Iterator::next(&mut __zr_tmp_95) { if __zr_tmp_96 == __zr_tmp_97 { __zr_tmp_98 = true; break; } } __zr_tmp_98 });
    showAll::<Vec<i32>>(&(xs));
    showAll::<Count>(&(items));
    let mut __zr_found_12: bool = false;
    let segundo: Option<i32> = { let mut __zr_tmp_100 = sequence(); let __zr_tmp_102 = 1usize; let mut __zr_tmp_103 = None; let mut __zr_tmp_104: usize = 0; while let Some(__zr_tmp_101) = __zr_tmp_100.next().await { if __zr_tmp_104 == __zr_tmp_102 { __zr_tmp_103 = Some(__zr_tmp_101); __zr_found_12 = true; break; } __zr_tmp_104 += 1; } __zr_tmp_103 };
    let _: Option<ZrError> = (if __zr_found_12 { None } else { Some(ZrError::from(String::from("no hay un elemento en esa posición"))) });
    println!("yield {} {}", (segundo).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), { let mut __zr_tmp_105 = sequence(); let __zr_tmp_107 = 2; let mut __zr_tmp_108 = false; while let Some(__zr_tmp_106) = __zr_tmp_105.next().await { if __zr_tmp_106 == __zr_tmp_107 { __zr_tmp_108 = true; break; } } __zr_tmp_108 });
    let yieldMapped: Vec<i32> = { let mut __zr_tmp_110 = sequence(); let __zr_tmp_112 = &(::std::boxed::Box::new(|n: i32| n + 10)); let mut __zr_tmp_113 = ::std::vec::Vec::new(); while let Some(__zr_tmp_111) = __zr_tmp_110.next().await { __zr_tmp_113.push((__zr_tmp_112)(__zr_tmp_111)); } __zr_tmp_113 };
    let yieldFiltered: Vec<i32> = { let mut __zr_tmp_115 = sequence(); let __zr_tmp_117 = &(::std::boxed::Box::new(|n: i32| n > 1)); let mut __zr_tmp_118 = ::std::vec::Vec::new(); while let Some(__zr_tmp_116) = __zr_tmp_115.next().await { if (__zr_tmp_117)(__zr_tmp_116) { __zr_tmp_118.push(__zr_tmp_116); } } __zr_tmp_118 };
    println!("yield-lists {} {} {} {}", (yieldMapped)[(0) as usize], (yieldMapped)[(2) as usize], ((yieldFiltered).len()), (yieldFiltered)[(0) as usize]);
    let words: Vec<String> = vec![String::from("a"), String::from("bb")];
    let sizes: Vec<usize> = { let __zr_tmp_122 = &(words); let mut __zr_tmp_120 = __zr_tmp_122.iter(); let __zr_tmp_123 = &(::std::boxed::Box::new(|s: &str| (s).len())); let mut __zr_tmp_124 = ::std::vec::Vec::new(); while let Some(__zr_tmp_121) = ::std::iter::Iterator::next(&mut __zr_tmp_120) { __zr_tmp_124.push((__zr_tmp_123)(__zr_tmp_121.as_str())); } __zr_tmp_124 };
    let long: Vec<String> = { let mut __zr_tmp_126 = ::std::iter::IntoIterator::into_iter((&(words)).to_vec()); let __zr_tmp_128 = &(::std::boxed::Box::new(|s: &str| (s).len() > 1usize)); let mut __zr_tmp_129 = ::std::vec::Vec::new(); while let Some(__zr_tmp_127) = ::std::iter::Iterator::next(&mut __zr_tmp_126) { if (__zr_tmp_128)(&__zr_tmp_127) { __zr_tmp_129.push(__zr_tmp_127); } } __zr_tmp_129 };
    let hasBB: bool = { let __zr_tmp_133 = &(words); let mut __zr_tmp_131 = __zr_tmp_133.iter(); let __zr_tmp_134 = "bb"; let mut __zr_tmp_135 = false; while let Some(__zr_tmp_132) = ::std::iter::Iterator::next(&mut __zr_tmp_131) { if (&(__zr_tmp_132.as_str())[..] == &(__zr_tmp_134)[..]) { __zr_tmp_135 = true; break; } } __zr_tmp_135 };
    let mut __zr_found_13: bool = false;
    let palabra = (&(words)).get(0usize).inspect(|_| __zr_found_13 = true).map(|s| &**s);
    let _: Option<ZrError> = (if __zr_found_13 { None } else { Some(ZrError::from(String::from("no hay un elemento en esa posición"))) });
    println!("text {} {} {} {}", hasBB, (sizes)[(1) as usize], ((long)[(0) as usize]).as_str(), (palabra).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}

impl crate::zr_rt::WorkerPool { const SYNC_CALLBACKS: bool = false; }
