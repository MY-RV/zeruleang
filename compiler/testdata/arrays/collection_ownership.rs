#![forbid(unsafe_code)]
// Generado por zer desde collection_ownership.zr. No editar.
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

pub(crate) trait ZrPrint { fn render(&self, out: &mut ::std::string::String, nested: bool); }
impl crate::ZrPrint for i32 {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        ::std::fmt::Write::write_fmt(out, format_args!("{}", self)).unwrap();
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
impl<T: crate::ZrPrint> crate::ZrPrint for ::std::option::Option<T> {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        match self {
            ::std::option::Option::Some(value) => {
                crate::ZrPrint::render(value, out, nested);
            }
            ::std::option::Option::None => out.push_str("nil"),
        }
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

struct Ficha {
    n: i32,
}

#[derive(PartialEq, Eq, Debug)]
#[repr(u8)]
enum Dia {
    Hoy,
    Otro,
}
impl Dia {
    fn __zr_values_1() -> &'static [Self; 2] {
        static VALUES: [Dia; 2] = [Dia::Hoy, Dia::Otro];
        &VALUES
    }
    fn __zr_from_key_2(value: &str) -> (Option<Self>, Option<ZrError>) {
        match value {
            "Hoy" => (Some(Self::Hoy), None),
            "Otro" => (Some(Self::Otro), None),
            _ => (None, Some(ZrError::from(String::from("key inválida para Dia")))),
        }
    }

    fn __zr_clone2(&self) -> Dia {
        return Dia::Otro;
    }
}
impl ::std::fmt::Display for Dia {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(match self {
            Self::Hoy => "Hoy",
            Self::Otro => "Otro",
        })
    }
}

impl Ficha {
    fn __zr_clone(&self) -> Ficha {
        return Ficha { n: self.n + 100 };
    }

    fn __zr_lt(&self, otra: &Ficha) -> bool {
        return self.n < otra.n;
    }
}

impl ::std::clone::Clone for Ficha {
    fn clone(&self) -> Self { self.__zr_clone() }
}

impl ::std::cmp::PartialEq for Ficha {
    fn eq(&self, other: &Self) -> bool { !self.__zr_lt(other) && !other.__zr_lt(self) }
}

impl ::std::cmp::PartialOrd for Ficha {
    fn partial_cmp(&self, other: &Self) -> ::std::option::Option<::std::cmp::Ordering> {
        if self.__zr_lt(other) { ::std::option::Option::Some(::std::cmp::Ordering::Less) }
        else if other.__zr_lt(self) { ::std::option::Option::Some(::std::cmp::Ordering::Greater) }
        else { ::std::option::Option::Some(::std::cmp::Ordering::Equal) }
    }
    fn lt(&self, other: &Self) -> bool { self.__zr_lt(other) }
    fn gt(&self, other: &Self) -> bool { other.__zr_lt(self) }
    fn le(&self, other: &Self) -> bool { !other.__zr_lt(self) }
    fn ge(&self, other: &Self) -> bool { !self.__zr_lt(other) }
}

impl ::std::clone::Clone for Dia {
    fn clone(&self) -> Self { self.__zr_clone2() }
}

fn fichas() -> crate::zr_rt::Yield<'static, Ficha> {
    return {
        crate::zr_rt::Yield::new(move |__zr_yield_4| async move {
            '__zr_blk_5: {
                __zr_yield_4.emit(Ficha { n: 7 }).await;
                __zr_yield_4.emit(Ficha { n: 8 }).await;
            }
        })
    };
}

fn guardar(x: Option<Ficha>) {
    if (x).is_some() {
        println!("{}", (x).as_ref().unwrap().n);
    }
}

fn leer(xs: &[String]) {
    let mut __zr_found_6: bool = false;
    let primero = (xs).get(0usize).inspect(|_| __zr_found_6 = true).map(|s| &**s);
    let _: Option<ZrError> = (if __zr_found_6 { None } else { Some(ZrError::from(String::from("no hay un elemento en esa posición"))) });
    println!("{}", (primero).unwrap_or("vacío"));
    println!("{}", (({ let mut __zr_tmp_6 = ::std::iter::IntoIterator::into_iter((xs).to_vec()); let __zr_tmp_8 = &(::std::boxed::Box::new(|s: &str| (s).len() > 1usize)); let mut __zr_tmp_9 = ::std::vec::Vec::new(); while let Some(__zr_tmp_7) = ::std::iter::Iterator::next(&mut __zr_tmp_6) { if (__zr_tmp_8)(&__zr_tmp_7) { __zr_tmp_9.push(__zr_tmp_7); } } __zr_tmp_9 }).len()));
}

fn ver<I: ::std::clone::Clone + 'static + Send + Sync + crate::__ZrIterableTrait<Ficha>>(xs: &I) {
    println!("{}", { let mut __zr_out_11 = String::new(); crate::ZrPrint::render(&({ let mut __zr_tmp_12 = crate::__ZrIterableTrait::zr_iterator(xs); let __zr_tmp_14 = &(::std::boxed::Box::new(|f: &Ficha| f.n)); let mut __zr_tmp_15 = ::std::vec::Vec::new(); while let Some(__zr_tmp_13) = ::std::iter::Iterator::next(&mut __zr_tmp_12) { __zr_tmp_15.push((__zr_tmp_14)(&__zr_tmp_13)); } __zr_tmp_15 }), &mut __zr_out_11, false); __zr_out_11 });
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let mut xs: Vec<Ficha> = vec![Ficha { n: 3 }, Ficha { n: 1 }];
    __zr_concrete_9(&(xs));
    let mut __zr_found_10: bool = false;
    let vista = (&(xs)).get(0usize).inspect(|_| __zr_found_10 = true);
    let _: Option<ZrError> = (if __zr_found_10 { None } else { Some(ZrError::from(String::from("no hay un elemento en esa posición"))) });
    if (vista).is_some() {
        println!("{}", (vista).unwrap().n);
    }
    let (copia, _) = (match (((&(xs)).get(0usize)).cloned()).ok_or_else(|| ZrError::from(String::from("no hay un elemento en esa posición"))) { ::std::result::Result::Ok(__zr_value_17) => (Some(__zr_value_17), None), ::std::result::Result::Err(__zr_error_18) => (None, Some(__zr_error_18)) });
    { let __zr_tmp_19 = &mut (xs); __zr_tmp_19.sort_by(|__zr_tmp_20, __zr_tmp_21| if __zr_tmp_20.__zr_lt(__zr_tmp_21) { ::std::cmp::Ordering::Less } else if __zr_tmp_21.__zr_lt(__zr_tmp_20) { ::std::cmp::Ordering::Greater } else { ::std::cmp::Ordering::Equal });  };
    guardar(copia);
    println!("{}", { let mut __zr_out_22 = String::new(); crate::ZrPrint::render(&({ let mut __zr_tmp_23 = ::std::iter::IntoIterator::into_iter(xs); let __zr_tmp_25 = &(::std::boxed::Box::new(|f: &Ficha| f.n == 1)); let mut __zr_tmp_26 = ::std::vec::Vec::new(); while let Some(__zr_tmp_24) = ::std::iter::Iterator::next(&mut __zr_tmp_23) { if (__zr_tmp_25)(&__zr_tmp_24) { __zr_tmp_26.push(__zr_tmp_24); } } __zr_tmp_26 }), &mut __zr_out_22, false); __zr_out_22 });
    let mut __zr_found_12: bool = false;
    let siete: Option<Ficha> = { let mut __zr_tmp_28 = fichas(); let __zr_tmp_30 = 0usize; let mut __zr_tmp_31 = None; let mut __zr_tmp_32: usize = 0; while let Some(__zr_tmp_29) = __zr_tmp_28.next().await { if __zr_tmp_32 == __zr_tmp_30 { __zr_tmp_31 = Some(__zr_tmp_29); __zr_found_12 = true; break; } __zr_tmp_32 += 1; } __zr_tmp_31 };
    let _: Option<ZrError> = (if __zr_found_12 { None } else { Some(ZrError::from(String::from("no hay un elemento en esa posición"))) });
    guardar(siete);
    println!("{}", { let mut __zr_out_33 = String::new(); crate::ZrPrint::render(&({ let mut __zr_tmp_34 = fichas(); let __zr_tmp_36 = &(::std::boxed::Box::new(|f: &Ficha| f.n > 7)); let mut __zr_tmp_37 = ::std::vec::Vec::new(); while let Some(__zr_tmp_35) = __zr_tmp_34.next().await { if (__zr_tmp_36)(&__zr_tmp_35) { __zr_tmp_37.push(__zr_tmp_35); } } __zr_tmp_37 }), &mut __zr_out_33, false); __zr_out_33 });
    leer(&(vec![String::from("a"), String::from("dos")]));
    let mut palabras: Vec<String> = vec![String::from("antes")];
    let (guardada, _) = (match (((&(palabras)).get(0usize).map(|s| &**s)).map(|s| s.to_owned())).ok_or_else(|| ZrError::from(String::from("no hay un elemento en esa posición"))) { ::std::result::Result::Ok(__zr_value_39) => (Some(__zr_value_39), None), ::std::result::Result::Err(__zr_error_40) => (None, Some(__zr_error_40)) });
    {
        let __zr_tmp_41 = String::from("después");
        let __zr_tmp_42 = (0) as usize;
        let _ = &((palabras)[__zr_tmp_42]);
        (palabras)[__zr_tmp_42] = __zr_tmp_41;
    }
    println!("{} {}", (guardada).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), ((palabras)[(0) as usize]).as_str());
    println!("{}", (({ let mut __zr_tmp_43 = ::std::iter::IntoIterator::into_iter(vec![String::from("una"), String::from("dos")]); let __zr_tmp_45 = &(::std::boxed::Box::new(|s: &str| (s).len() == 3usize)); let mut __zr_tmp_46 = ::std::vec::Vec::new(); while let Some(__zr_tmp_44) = ::std::iter::Iterator::next(&mut __zr_tmp_43) { if (__zr_tmp_45)(&__zr_tmp_44) { __zr_tmp_46.push(__zr_tmp_44); } } __zr_tmp_46 }).len()));
    let dias: Vec<Dia> = vec![Dia::Hoy];
    let mut __zr_found_13: bool = false;
    let d: Option<Dia> = (&(dias)).get(0usize).inspect(|_| __zr_found_13 = true).map(|__zr_tmp_48| (match &(*__zr_tmp_48) { Dia::Hoy => Dia::Hoy, Dia::Otro => Dia::Otro }));
    let _: Option<ZrError> = (if __zr_found_13 { None } else { Some(ZrError::from(String::from("no hay un elemento en esa posición"))) });
    let elegidos: Vec<Dia> = { let __zr_tmp_51 = &(dias); let mut __zr_tmp_49 = __zr_tmp_51.iter(); let __zr_tmp_52 = &(::std::boxed::Box::new(|dia: &Dia| true)); let mut __zr_tmp_53 = ::std::vec::Vec::new(); while let Some(__zr_tmp_50) = ::std::iter::Iterator::next(&mut __zr_tmp_49) { if (__zr_tmp_52)(__zr_tmp_50) { __zr_tmp_53.push((match &(*__zr_tmp_50) { Dia::Hoy => Dia::Hoy, Dia::Otro => Dia::Otro })); } } __zr_tmp_53 };
    println!("{} {} {}", (d).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (elegidos)[(0) as usize], (dias)[(0) as usize]);
    let fijas: [Ficha; 1] = [Ficha { n: 4 }];
    let mut __zr_found_14: bool = false;
    let fija = (&(fijas)).get(0usize).inspect(|_| __zr_found_14 = true);
    let _: Option<ZrError> = (if __zr_found_14 { None } else { Some(ZrError::from(String::from("no hay un elemento en esa posición"))) });
    println!("{}", { let mut __zr_out_55 = String::new(); crate::ZrPrint::render(&(fija), &mut __zr_out_55, false); __zr_out_55 });
    let lista: Vec<Ficha> = (&(fijas)).to_vec();
    let (fijas2, err) = (match <[Ficha; 1] as ::std::convert::TryFrom<::std::vec::Vec<_>>>::try_from(lista).map_err(|__zr_tmp_56| ZrError::from(format!("largo de arreglo incorrecto: se esperaba {}, llegó {}", 1, __zr_tmp_56.len()))) { ::std::result::Result::Ok(__zr_value_57) => (Some(__zr_value_57), None), ::std::result::Result::Err(__zr_error_58) => (None, Some(__zr_error_58)) });
    if (err).is_some() {
        crate::zr_rt::raise((err).unwrap());
    }
    println!("{} {}", (fijas)[(0) as usize].n, ((fijas2).as_ref().unwrap())[(0) as usize].n);
    let valores: Vec<Option<String>> = vec![Some(String::from("dato")), None];
    let mut __zr_found_16: bool = false;
    let v0 = (&(valores)).get(0usize).inspect(|_| __zr_found_16 = true).and_then(|v| v.as_deref());
    let _: Option<ZrError> = (if __zr_found_16 { None } else { Some(ZrError::from(String::from("no hay un elemento en esa posición"))) });
    let mut __zr_found_17: bool = false;
    let v1 = (&(valores)).get(1usize).inspect(|_| __zr_found_17 = true).and_then(|v| v.as_deref());
    let e1: Option<ZrError> = (if __zr_found_17 { None } else { Some(ZrError::from(String::from("no hay un elemento en esa posición"))) });
    let mut __zr_found_18: bool = false;
    let v2 = (&(valores)).get(2usize).inspect(|_| __zr_found_18 = true).and_then(|v| v.as_deref());
    let e2: Option<ZrError> = (if __zr_found_18 { None } else { Some(ZrError::from(String::from("no hay un elemento en esa posición"))) });
    println!("{} {} {}", (v0).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), !(v1).is_some() && !(e1).is_some(), !(v2).is_some() && (e2).is_some());
    let opcional: Option<Vec<String>> = Some(vec![String::from("hola")]);
    let dato = match (opcional).as_ref() { Some(__zr_optional_19) => (__zr_optional_19).get(0usize).map(|s| &**s), None => None };
    println!("{}", (dato).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (match (match opcional { Some(__zr_optional_20) => Some({ let mut __zr_tmp_59 = ::std::iter::IntoIterator::into_iter(__zr_optional_20); let __zr_tmp_61 = &(::std::boxed::Box::new(|s: &str| (s).len() > 1usize)); let mut __zr_tmp_62 = ::std::vec::Vec::new(); while let Some(__zr_tmp_60) = ::std::iter::Iterator::next(&mut __zr_tmp_59) { if (__zr_tmp_61)(&__zr_tmp_60) { __zr_tmp_62.push(__zr_tmp_60); } } __zr_tmp_62 }), None => None }).as_ref() { Some(__zr_optional_21) => Some(((__zr_optional_21).len())), None => None }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let enteros: Vec<Option<i32>> = vec![Some(9), None];
    let mut __zr_found_22: bool = false;
    let entero = (&(enteros)).get(0usize).inspect(|_| __zr_found_22 = true).and_then(|v| v.as_ref());
    let _: Option<ZrError> = (if __zr_found_22 { None } else { Some(ZrError::from(String::from("no hay un elemento en esa posición"))) });
    println!("{}", (match entero { Some(__zr_tmp_64) => *__zr_tmp_64, None => 0 }));
    let mut numeros: Vec<i32> = vec![1, 2];
    let mut __zr_found_23: bool = false;
    let n: Option<i32> = (&(numeros)).get(0usize).inspect(|_| __zr_found_23 = true).copied();
    let _: Option<ZrError> = (if __zr_found_23 { None } else { Some(ZrError::from(String::from("no hay un elemento en esa posición"))) });
    let pares: Vec<i32> = { let __zr_tmp_67 = &(numeros); let mut __zr_tmp_65 = __zr_tmp_67.iter().copied(); let __zr_tmp_68 = &(::std::boxed::Box::new(|v: i32| v == 2)); let mut __zr_tmp_69 = ::std::vec::Vec::new(); while let Some(__zr_tmp_66) = ::std::iter::Iterator::next(&mut __zr_tmp_65) { if (__zr_tmp_68)(__zr_tmp_66) { __zr_tmp_69.push(__zr_tmp_66); } } __zr_tmp_69 };
    {
        let __zr_tmp_71 = 3;
        let __zr_tmp_72 = (0) as usize;
        let _ = &((numeros)[__zr_tmp_72]);
        (numeros)[__zr_tmp_72] = __zr_tmp_71;
    }
    println!("{} {} {}", (n).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (pares)[(0) as usize], (numeros)[(0) as usize]);
}

pub(crate) fn __zr_concrete_9(xs: &[Ficha]) {
    println!("{}", { let mut __zr_out_73 = String::new(); crate::ZrPrint::render(&({ let __zr_tmp_76 = xs; let mut __zr_tmp_74 = __zr_tmp_76.iter(); let __zr_tmp_77 = &(::std::boxed::Box::new(|f: &Ficha| f.n)); let mut __zr_tmp_78 = ::std::vec::Vec::new(); while let Some(__zr_tmp_75) = ::std::iter::Iterator::next(&mut __zr_tmp_74) { __zr_tmp_78.push((__zr_tmp_77)(__zr_tmp_75)); } __zr_tmp_78 }), &mut __zr_out_73, false); __zr_out_73 });
}
impl crate::ZrPrint for Ficha {
    fn render(&self, out: &mut ::std::string::String, nested: bool) {
        out.push_str("Ficha { ");
        out.push_str("n: ");
        crate::ZrPrint::render(&self.n, out, true);
        out.push_str(" }");
    }
}

impl crate::zr_rt::WorkerPool { const SYNC_CALLBACKS: bool = false; }
