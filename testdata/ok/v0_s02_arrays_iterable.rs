#![forbid(unsafe_code)]
// Generado por zer desde v0_s02_arrays_iterable.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

#[derive(Clone, Debug)]
struct ZrError { msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

mod __zr_text {

    #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub(crate) struct Utf16(pub(crate) Vec<u16>);
    #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub(crate) struct Utf32(pub(crate) Vec<char>);
    impl std::ops::Deref for Utf16 { type Target = [u16]; fn deref(&self) -> &[u16] { &self.0 } }
    impl std::ops::Deref for Utf32 { type Target = [char]; fn deref(&self) -> &[char] { &self.0 } }
    pub(crate) trait Source {
        type Unit: Copy + std::fmt::Display + PartialEq;
        type View: Source<Unit=Self::Unit> + ?Sized;
        fn text(&self) -> String;
        fn units(&self) -> &[Self::Unit];
        fn unit_len(&self)->usize {self.units().len()}
        fn runes(&self)->Runes<'_>;
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View;
        fn text_trim(&self,start:bool,end:bool)->&Self::View;
        fn text_find(&self,needle:&str)->Option<usize>;
    }
    impl Source for str {
        type Unit=u8;type View=str;
        fn text(&self)->String {self.to_string()}
        fn units(&self)->&[Self::Unit] {(self).as_bytes()}
        fn runes(&self)->Runes<'_> {Runes::from8(self)}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice8(self,lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {match(start,end){(true,true)=>(self).trim(),(true,false)=>(self).trim_start(),_=>(self).trim_end()}}
        fn text_find(&self,needle:&str)->Option<usize> {(self).find(needle)}
    }
    impl Source for String {
        type Unit=u8;type View=str;
        fn text(&self)->String {self.clone()}
        fn units(&self)->&[Self::Unit] {(self.as_str()).as_bytes()}
        fn runes(&self)->Runes<'_> {Runes::from8(self.as_str())}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice8(self.as_str(),lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {match(start,end){(true,true)=>(self.as_str()).trim(),(true,false)=>(self.as_str()).trim_start(),_=>(self.as_str()).trim_end()}}
        fn text_find(&self,needle:&str)->Option<usize> {(self.as_str()).find(needle)}
    }
    impl Source for [u16] {
        type Unit=u16;type View=[u16];
        fn text(&self)->String {String::from_utf16(self).expect("invalid UTF-16")}
        fn units(&self)->&[Self::Unit] {self}
        fn runes(&self)->Runes<'_> {Runes::from16(self)}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice16(self,lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {trim16(self,start,end)}
        fn text_find(&self,needle:&str)->Option<usize> {find16(self,needle)}
    }
    impl Source for [char] {
        type Unit=char;type View=[char];
        fn text(&self)->String {self.iter().collect()}
        fn units(&self)->&[Self::Unit] {self}
        fn runes(&self)->Runes<'_> {Runes::from32(self)}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice32(self,lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {trim32(self,start,end)}
        fn text_find(&self,needle:&str)->Option<usize> {find32(self,needle)}
    }
    impl Source for Utf16 {
        type Unit=u16;type View=[u16];
        fn text(&self)->String {self.0.as_slice().text()}
        fn units(&self)->&[Self::Unit] {self.0.as_slice()}
        fn runes(&self)->Runes<'_> {Runes::from16(self.0.as_slice())}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice16(self.0.as_slice(),lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {trim16(self.0.as_slice(),start,end)}
        fn text_find(&self,needle:&str)->Option<usize> {find16(self.0.as_slice(),needle)}
    }
    impl Source for Utf32 {
        type Unit=char;type View=[char];
        fn text(&self)->String {self.0.as_slice().text()}
        fn units(&self)->&[Self::Unit] {self.0.as_slice()}
        fn runes(&self)->Runes<'_> {Runes::from32(self.0.as_slice())}
        fn text_slice(&self,lo:usize,hi:Option<usize>)->&Self::View {slice32(self.0.as_slice(),lo,hi)}
        fn text_trim(&self,start:bool,end:bool)->&Self::View {trim32(self.0.as_slice(),start,end)}
        fn text_find(&self,needle:&str)->Option<usize> {find32(self.0.as_slice(),needle)}
    }
    pub(crate) trait Utf: Source + Clone {
        fn from_text(s:&str)->Self;
        fn text_push(&mut self,s:&str);
        fn text_pop(&mut self)->Option<char>;
        fn text_pop_start(&mut self)->Option<char>;
        fn text_pop_at(&mut self,i:usize)->char;
        fn text_cap(&self)->usize;
        fn text_clear(&mut self);
        fn text_reserve(&mut self,n:usize);
        fn text_set(&mut self,i:usize,v:Self::Unit);
    }
    impl Utf for String {
        fn from_text(s:&str)->Self {s.to_string()}
        fn text_push(&mut self,s:&str){push8(self,s)}
        fn text_pop(&mut self)->Option<char>{pop8(self)}
        fn text_pop_start(&mut self)->Option<char>{popStart8(self)}
        fn text_pop_at(&mut self,i:usize)->char{popAt8(self,i)}
        fn text_cap(&self)->usize{self.capacity()}
        fn text_clear(&mut self){self.clear()}
        fn text_reserve(&mut self,n:usize){self.reserve(n)}
        fn text_set(&mut self,i:usize,v:Self::Unit){set8(self,i,v)}
    }
    impl Utf for Utf16 {
        fn from_text(s:&str)->Self {Self(s.encode_utf16().collect())}
        fn text_push(&mut self,s:&str){push16(self,s)}
        fn text_pop(&mut self)->Option<char>{pop16(self)}
        fn text_pop_start(&mut self)->Option<char>{popStart16(self)}
        fn text_pop_at(&mut self,i:usize)->char{popAt16(self,i)}
        fn text_cap(&self)->usize{self.0.capacity()}
        fn text_clear(&mut self){self.0.clear()}
        fn text_reserve(&mut self,n:usize){self.0.reserve(n)}
        fn text_set(&mut self,i:usize,v:Self::Unit){set16(self,i,v)}
    }
    impl Utf for Utf32 {
        fn from_text(s:&str)->Self {Self(s.chars().collect())}
        fn text_push(&mut self,s:&str){push32(self,s)}
        fn text_pop(&mut self)->Option<char>{pop32(self)}
        fn text_pop_start(&mut self)->Option<char>{popStart32(self)}
        fn text_pop_at(&mut self,i:usize)->char{popAt32(self,i)}
        fn text_cap(&self)->usize{self.0.capacity()}
        fn text_clear(&mut self){self.0.clear()}
        fn text_reserve(&mut self,n:usize){self.0.reserve(n)}
        fn text_set(&mut self,i:usize,v:Self::Unit){set32(self,i,v)}
    }
    impl std::fmt::Display for Utf16 { fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result { write!(f,"{}",self.text()) } }
    impl std::fmt::Display for Utf32 { fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result { write!(f,"{}",self.text()) } }
    fn boundary16(s:&[u16],i:usize)->bool { i<=s.len() && (i==0 || i==s.len() || !(0xDC00..=0xDFFF).contains(&s[i])) }
    pub(crate) fn slice8(s:&str,lo:usize,hi:Option<usize>)->&str { &s[lo..hi.unwrap_or(s.len())] }
    pub(crate) fn slice16(s:&[u16],lo:usize,hi:Option<usize>)->&[u16] { let hi=hi.unwrap_or(s.len()); assert!(boundary16(s,lo)&&boundary16(s,hi),"character boundary"); &s[lo..hi] }
    pub(crate) fn slice32(s:&[char],lo:usize,hi:Option<usize>)->&[char] { &s[lo..hi.unwrap_or(s.len())] }
    pub(crate) fn trim16(s:&[u16],start:bool,end:bool)->&[u16] { let text=s.text(); let trimmed=match(start,end){(true,true)=>text.trim(),(true,false)=>text.trim_start(),_=>text.trim_end()}; let lo=text[..text.len()-text.trim_start().len()].encode_utf16().count(); let lo=if start{lo}else{0}; &s[lo..lo+trimmed.encode_utf16().count()] }
    pub(crate) fn trim32(s:&[char],start:bool,end:bool)->&[char] { let mut lo=0;let mut hi=s.len();if start{while lo<hi&&s[lo].is_whitespace(){lo+=1}}if end{while hi>lo&&s[hi-1].is_whitespace(){hi-=1}} &s[lo..hi] }
    pub(crate) fn find16(s:&[u16],needle:&str)->Option<usize> {let text=s.text();text.find(needle).map(|i|text[..i].encode_utf16().count())}
    pub(crate) fn find32(s:&[char],needle:&str)->Option<usize> {let text=s.text();text.find(needle).map(|i|text[..i].chars().count())}
    pub(crate) fn push8(s:&mut String,t:&str){s.push_str(t)}
    pub(crate) fn push16(s:&mut Utf16,t:&str){s.0.extend(t.encode_utf16())}
    pub(crate) fn push32(s:&mut Utf32,t:&str){s.0.extend(t.chars())}
    pub(crate) fn pop8(s:&mut String)->Option<char>{s.pop()}
    pub(crate) fn pop16(s:&mut Utf16)->Option<char>{let c=std::char::decode_utf16(s.0.iter().copied()).last()?.expect("invalid UTF-16");s.0.truncate(s.0.len()-c.len_utf16());Some(c)}
    pub(crate) fn pop32(s:&mut Utf32)->Option<char>{s.0.pop()}
    pub(crate) fn popStart8(s:&mut String)->Option<char>{if s.is_empty(){None}else{Some(s.remove(0))}}
    pub(crate) fn popStart16(s:&mut Utf16)->Option<char>{if s.0.is_empty(){None}else{Some(popAt16(s,0))}}
    pub(crate) fn popStart32(s:&mut Utf32)->Option<char>{if s.0.is_empty(){None}else{Some(s.0.remove(0))}}
    pub(crate) fn popAt8(s:&mut String,i:usize)->char{s.remove(i)}
    pub(crate) fn popAt16(s:&mut Utf16,i:usize)->char{assert!(i<s.len()&&boundary16(s,i),"character boundary");let c=std::char::decode_utf16(s.0[i..].iter().copied()).next().unwrap().expect("invalid UTF-16");s.0.drain(i..i+c.len_utf16());c}
    pub(crate) fn popAt32(s:&mut Utf32,i:usize)->char{s.0.remove(i)}
    pub(crate) fn set8(s:&mut String,i:usize,v:u8){assert!(s.is_char_boundary(i)&&s.is_char_boundary(i+1)&&v.is_ascii(),"character boundary");s.replace_range(i..i+1,std::str::from_utf8(&[v]).unwrap())}
    pub(crate) fn set16(s:&mut Utf16,i:usize,v:u16){assert!(i<s.len()&&boundary16(s,i)&&boundary16(s,i+1)&&!(0xD800..=0xDFFF).contains(&v),"character boundary");s.0[i]=v}
    pub(crate) fn set32(s:&mut Utf32,i:usize,v:char){s.0[i]=v}
    #[derive(Clone)]
    pub(crate) enum Runes<'a>{U8(std::str::Chars<'a>),U16(std::char::DecodeUtf16<std::iter::Copied<std::slice::Iter<'a,u16>>>),U32(std::iter::Copied<std::slice::Iter<'a,char>>)}
    impl<'a> Runes<'a>{pub(crate) fn from8(s:&'a str)->Self{Self::U8(s.chars())}pub(crate) fn from16(s:&'a [u16])->Self{Self::U16(std::char::decode_utf16(s.iter().copied()))}pub(crate) fn from32(s:&'a [char])->Self{Self::U32(s.iter().copied())}}
    impl Iterator for Runes<'_>{type Item=char;fn next(&mut self)->Option<char>{match self{Self::U8(i)=>i.next(),Self::U16(i)=>i.next().map(|c|c.expect("invalid UTF-16")),Self::U32(i)=>i.next()}}}
}

mod zr_rt {
    pub(super) struct Failure { pub message: ::std::string::String, pub origin: Option<u64> }
    pub(super) fn fail(message: &str, origin: Option<u64>) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string(), origin })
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
        let message = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap_or("fallo de la máquina");
        if message.contains("overflow") { "overflow entero".to_string() }
        else if message.contains("divide by zero") || message.contains("divisor of zero") { "división entera por cero".to_string() }
        else if message.contains("index out of bounds") { "índice fuera de rango".to_string() }
        else if message.contains("Option::unwrap()") { "valor vacío: revisa si es nil".to_string() }
        else { message.to_string() }
    }
    use ::std::future::Future;
    use ::std::pin::Pin;
    use ::std::task::{Context, Poll, Waker};
    use ::std::sync::{Arc, Mutex};
    use ::std::sync::atomic::{AtomicUsize, AtomicU64, Ordering};
    static ACTIVE: AtomicUsize = AtomicUsize::new(0);
    static FINISHED: AtomicU64 = AtomicU64::new(1);
    struct State<T> {
        value: Option<Result<Option<T>, ::std::string::String>>,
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
                if let Some(Err(error)) = &s.value { eprintln!("tarea huérfana: {}", error); }
            }
        }
    }
    fn receipt<T>() -> Task<T> {
        ACTIVE.fetch_add(1, Ordering::SeqCst);
        Task { state: Arc::new(Mutex::new(State { value: None, order: 0, observed: false, handles: 1, wakers: Vec::new() })) }
    }
    fn complete<T>(state: Arc<Mutex<State<T>>>, value: Result<T, Box<dyn ::std::any::Any + Send>>) {
        let value = value.map(Some).map_err(|error| message(error.as_ref()));
        let wakers = {
            let mut s = state.lock().unwrap();
            if s.handles == 0 && !s.observed {
                if let Err(error) = &value { eprintln!("tarea huérfana: {}", error); }
            }
            s.order = FINISHED.fetch_add(1, Ordering::SeqCst);
            s.value = Some(value);
            ::std::mem::take(&mut s.wakers)
        };
        ACTIVE.fetch_sub(1, Ordering::SeqCst);
        for waker in wakers { waker.wake(); }
    }
    fn listen<T>(s: &mut State<T>, cx: &Context<'_>) {
        if !s.wakers.iter().any(|w| w.will_wake(cx.waker())) { s.wakers.push(cx.waker().clone()); }
    }
    impl<T> Task<T> {
        pub(crate) async fn wait(&self) -> Option<super::ZrError> {
            ::std::future::poll_fn(|cx| {
                let mut s = self.state.lock().unwrap();
                s.observed = true;
                match &s.value {
                    Some(Ok(_)) => Poll::Ready(None),
                    Some(Err(error)) => Poll::Ready(Some(super::ZrError { msg: error.clone() })),
                    None => { listen(&mut s, cx); Poll::Pending }
                }
            }).await
        }
        pub(crate) async fn result(self) -> T {
            if let Some(error) = self.wait().await { fail(&error.msg, None); }
            let value = {
                let mut s = self.state.lock().unwrap();
                match s.value.as_mut().unwrap() { Ok(value) => value.take(), Err(_) => unreachable!() }
            };
            value.unwrap_or_else(|| fail("el resultado de la tarea ya fue retirado", None))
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
    pub(super) fn all<T: 'static>(tasks: Vec<Task<T>>) -> Task<Vec<T>> {
        for t in &tasks { t.state.lock().unwrap().observed = true; }
        spawn(move || async move {
            let failure = ::std::future::poll_fn(|cx| {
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
                if failure.is_some() || !pending { Poll::Ready(failure) } else { Poll::Pending }
            }).await;
            if let Some((_, error)) = failure { fail(&error, None); }
            let mut values = Vec::with_capacity(tasks.len());
            for task in tasks { values.push(task.result().await); }
            values
        })
    }
    pub(super) fn race<T: 'static>(tasks: Vec<Task<T>>) -> Task<T> {
        for t in &tasks { t.state.lock().unwrap().observed = true; }
        spawn(move || async move {
            let winner = ::std::future::poll_fn(|cx| {
                let mut winner = None;
                for (index, task) in tasks.iter().enumerate() {
                    let mut s = task.state.lock().unwrap();
                    if s.value.is_some() {
                        if winner.map_or(true, |(_, order)| s.order < order) { winner = Some((index, s.order)); }
                    } else { listen(&mut s, cx); }
                }
                match winner { Some((index, _)) => Poll::Ready(index), None => Poll::Pending }
            }).await;
            tasks.into_iter().nth(winner).unwrap().result().await
        })
    }
    pub(super) fn spawn_future<T: 'static, F: Future<Output = T> + 'static>(future: F) -> Task<T> {
        spawn(move || future)
    }
    pub(super) fn spawn_fn<T: 'static, F: FnOnce() -> T + 'static>(body: F) -> Task<T> {
        spawn(move || async move { body() })
    }
    pub(super) fn thread_fn<T: Send + 'static, F: FnOnce() -> T + Send + 'static>(body: F) -> Task<T> {
        thread(move || async move { body() })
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
        while ACTIVE.load(Ordering::SeqCst) != 0 { ::std::thread::sleep(::std::time::Duration::from_millis(1)); }
        if let Err(error) = result {
            eprintln!("limitación: {}", message(error.as_ref()));
            ::std::process::exit(1);
        }
    }
    pub(super) fn spawn<T: 'static, F, Fut>(body: F) -> Task<T>
    where F: FnOnce() -> Fut + 'static, Fut: Future<Output = T> + 'static {
        let task = receipt();
        let state = task.state.clone();
        ::tokio::task::spawn_local(async move { complete(state, catch_future(body()).await); });
        task
    }
    fn execute<F: Future>(future: F) -> F::Output {
        let runtime = ::tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let local = ::tokio::task::LocalSet::new();
        let value = local.block_on(&runtime, future);
        runtime.block_on(local);
        value
    }
    // Futures share one channel state across the local executor and OS threads.
    struct Envelope<T> { value: T, taken: Option<Arc<::std::sync::atomic::AtomicBool>> }
    struct QueueState<T> {
        values: ::std::collections::VecDeque<Envelope<T>>,
        closed: bool,
    }
    #[derive(Clone, Copy)]
    pub(crate) struct SyncOptions { size: Option<usize>, preserve: u8, last: bool }
    impl SyncOptions {
        pub(crate) fn new(size: Option<u32>, preserve: u8, last: bool) -> Self {
            if size == Some(0) && preserve != 0 { fail("preserve necesita size positivo; size: 0 es mano a mano", None); }
            Self { size: size.map(|n| n as usize), preserve, last }
        }
    }
    struct QueueInner<T> { state: Mutex<QueueState<T>>, options: SyncOptions, changed: SyncSignal }
    pub(crate) struct Queue<T> { inner: Arc<QueueInner<T>> }
    impl<T> Clone for Queue<T> { fn clone(&self) -> Self { Self { inner: self.inner.clone() } } }
    fn sync_listen(wakers: &mut Vec<Waker>, cx: &Context<'_>) {
        if !wakers.iter().any(|w| w.will_wake(cx.waker())) { wakers.push(cx.waker().clone()); }
    }
    fn sync_wake(wakers: &mut Vec<Waker>) { for waker in ::std::mem::take(wakers) { waker.wake(); } }
    struct Offer<T> { queue: Queue<T>, taken: Arc<::std::sync::atomic::AtomicBool> }
    impl<T> Drop for Offer<T> {
        fn drop(&mut self) {
            if self.taken.load(Ordering::SeqCst) { return; }
            let mut state = self.queue.inner.state.lock().unwrap();
            let index = state.values.iter().position(|v| v.taken.as_ref().is_some_and(|taken| Arc::ptr_eq(taken, &self.taken)));
            let removed = index.and_then(|index| state.values.remove(index));
            drop(state);
            self.queue.inner.changed.notify();
            drop(removed);
        }
    }
    impl<T> Queue<T> {
        pub(crate) fn new(options: SyncOptions) -> Self {
            Self { inner: Arc::new(QueueInner { options, changed: SyncSignal::new(), state: Mutex::new(QueueState {
                values: ::std::collections::VecDeque::new(), closed: false,
            }) }) }
        }
        async fn send(&self, value: T) -> bool {
            let mut value = Some(value);
            let mut offer: Option<Offer<T>> = None;
            let mut changed = Box::pin(self.inner.changed.wait());
            ::std::future::poll_fn(|cx| {
                while changed.as_mut().poll(cx).is_ready() {
                    changed = Box::pin(self.inner.changed.wait());
                }
                let mut state = self.inner.state.lock().unwrap();
                if offer.as_ref().is_some_and(|o| o.taken.load(Ordering::SeqCst)) { return Poll::Ready(true); }
                if state.closed { return Poll::Ready(false); }
                if offer.is_some() {
                    return Poll::Pending;
                }
                let options = self.inner.options;
                if options.size == Some(0) {
                    if state.values.is_empty() {
                        let taken = Arc::new(::std::sync::atomic::AtomicBool::new(false));
                        state.values.push_back(Envelope { value: value.take().unwrap(), taken: Some(taken.clone()) });
                        offer = Some(Offer { queue: self.clone(), taken });
                        self.inner.changed.notify();
                    }
                    return Poll::Pending;
                }
                let mut evicted = None;
                if options.size.is_some_and(|size| state.values.len() >= size) {
                    match options.preserve {
                        1 => return Poll::Ready(true),
                        2 => { evicted = state.values.pop_front(); },
                        _ => return Poll::Pending,
                    }
                }
                state.values.push_back(Envelope { value: value.take().unwrap(), taken: None });
                self.inner.changed.notify();
                drop(state);
                drop(evicted);
                Poll::Ready(true)
            }).await
        }
        pub(crate) async fn post(&self, value: T) {
            if !self.send(value).await { fail("no se puede publicar en una Queue cerrada", None); }
        }
        pub(crate) async fn next(&self) -> Option<T> {
            let mut changed = Box::pin(self.inner.changed.wait());
            ::std::future::poll_fn(|cx| {
                while changed.as_mut().poll(cx).is_ready() {
                    changed = Box::pin(self.inner.changed.wait());
                }
                let mut state = self.inner.state.lock().unwrap();
                let value = if self.inner.options.last { state.values.pop_back() } else { state.values.pop_front() };
                if let Some(value) = value {
                    if let Some(taken) = value.taken { taken.store(true, Ordering::SeqCst); }
                    self.inner.changed.notify();
                    Poll::Ready(Some(value.value))
                } else if state.closed { Poll::Ready(None) }
                else { Poll::Pending }
            }).await
        }
        pub(crate) fn close(&self) {
            self.close_inner(true);
        }
        fn shutdown(&self) { self.close_inner(false); }
        fn close_inner(&self, strict: bool) {
            let mut state = self.inner.state.lock().unwrap();
            if state.closed {
                drop(state);
                if strict { fail("la Queue ya está cerrada", None); }
                return;
            }
            state.closed = true;
            let removed = if self.inner.options.size == Some(0) { ::std::mem::take(&mut state.values) }
                else { ::std::collections::VecDeque::new() };
            drop(state);
            self.inner.changed.notify();
            drop(removed);
        }
    }
    struct TopicState<T> {
        queues: Vec<::std::sync::Weak<QueueInner<T>>>,
        closed: bool,
        posting: bool,
        writers: Vec<Waker>,
    }
    struct TopicInner<T> { state: Mutex<TopicState<T>>, options: SyncOptions }
    pub(crate) struct Topic<T> { inner: Arc<TopicInner<T>> }
    impl<T> Clone for Topic<T> { fn clone(&self) -> Self { Self { inner: self.inner.clone() } } }
    impl<T> Drop for TopicInner<T> {
        fn drop(&mut self) {
            let state = self.state.get_mut().unwrap_or_else(|error| error.into_inner());
            for queue in &state.queues { if let Some(inner) = queue.upgrade() { Queue { inner }.shutdown(); } }
        }
    }
    struct TopicPost<T> { inner: Arc<TopicInner<T>> }
    impl<T> Drop for TopicPost<T> {
        fn drop(&mut self) {
            let mut state = self.inner.state.lock().unwrap();
            state.posting = false;
            sync_wake(&mut state.writers);
        }
    }
    pub(crate) struct View<T> { queue: Queue<T>, readers: Arc<AtomicUsize> }
    impl<T> Clone for View<T> {
        fn clone(&self) -> Self {
            self.readers.fetch_add(1, Ordering::SeqCst);
            Self { queue: self.queue.clone(), readers: self.readers.clone() }
        }
    }
    impl<T> Drop for View<T> {
        fn drop(&mut self) { if self.readers.fetch_sub(1, Ordering::SeqCst) == 1 { self.queue.shutdown(); } }
    }
    impl<T> View<T> {
        pub(crate) async fn next(&self) -> Option<T> { self.queue.next().await }
        pub(crate) fn close(&self) { self.queue.shutdown(); }
    }
    impl<T> Topic<T> {
        pub(crate) fn new(options: SyncOptions) -> Self {
            Self { inner: Arc::new(TopicInner { options, state: Mutex::new(TopicState {
                queues: Vec::new(), closed: false, posting: false, writers: Vec::new(),
            }) }) }
        }
        pub(crate) fn view(&self) -> View<T> {
            let queue = Queue::new(self.inner.options);
            let mut state = self.inner.state.lock().unwrap();
            if state.closed { queue.shutdown(); }
            else { state.queues.push(Arc::downgrade(&queue.inner)); }
            View { queue, readers: Arc::new(AtomicUsize::new(1)) }
        }
        pub(crate) fn close(&self) {
            let mut state = self.inner.state.lock().unwrap();
            if state.closed { drop(state); fail("el Topic ya está cerrado", None); }
            state.closed = true;
            let queues: Vec<_> = state.queues.iter().filter_map(|queue| queue.upgrade()).collect();
            sync_wake(&mut state.writers);
            drop(state);
            for inner in queues { Queue { inner }.shutdown(); }
        }
        pub(crate) async fn post(&self, value: T) where T: Clone {
            let guard = ::std::future::poll_fn(|cx| {
                let mut state = self.inner.state.lock().unwrap();
                if state.closed { drop(state); fail("no se puede publicar en un Topic cerrado", None); }
                if state.posting { sync_listen(&mut state.writers, cx); Poll::Pending }
                else { state.posting = true; Poll::Ready(TopicPost { inner: self.inner.clone() }) }
            }).await;
            let queues: Vec<_> = {
                let mut state = self.inner.state.lock().unwrap();
                state.queues.retain(|queue| queue.strong_count() != 0);
                state.queues.iter().filter_map(|queue| queue.upgrade().map(|inner| Queue { inner })).collect()
            };
            for queue in queues {
                if !queue.send(value.clone()).await && self.inner.state.lock().unwrap().closed {
                    fail("no se puede publicar en un Topic cerrado", None);
                }
            }
            drop(guard);
        }
        pub(crate) fn subscribe<F>(&self, mut callback: F) where T: 'static, F: FnMut(&T) + 'static {
            let view = self.view();
            spawn(move || async move { while let Some(value) = view.next().await { callback(&value); } });
        }
    }
    struct YieldSlot<T> { value: Option<T> }
    pub(crate) struct YieldSender<T> { slot: ::std::rc::Rc<::std::cell::RefCell<YieldSlot<T>>> }
    impl<T> YieldSender<T> {
        pub(crate) async fn emit(&self, value: T) {
            let mut value = Some(value);
            let mut offered = false;
            ::std::future::poll_fn(|_| {
                let mut slot = self.slot.borrow_mut();
                if !offered { slot.value = value.take(); offered = true; Poll::Pending }
                else if slot.value.is_none() { Poll::Ready(()) }
                else { Poll::Pending }
            }).await
        }
    }
    trait YieldCursor<T> {
        fn poll_next(&self, cx: &mut ::std::task::Context<'_>) -> Poll<Option<T>>;
    }
    struct YieldState<T, F> {
        slot: ::std::rc::Rc<::std::cell::RefCell<YieldSlot<T>>>,
        future: ::std::cell::RefCell<Option<Pin<Box<F>>>>,
    }
    impl<T, F> YieldCursor<T> for YieldState<T, F>
    where F: Future<Output = Result<(), Box<dyn ::std::any::Any + Send>>> {
        fn poll_next(&self, cx: &mut ::std::task::Context<'_>) -> Poll<Option<T>> {
            let mut future = self.future.borrow_mut();
            let Some(producer) = future.as_mut() else { return Poll::Ready(None); };
            let result = producer.as_mut().poll(cx);
            if let Some(value) = self.slot.borrow_mut().value.take() { return Poll::Ready(Some(value)); }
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
        pub(crate) fn new<F, Fut>(body: F) -> Self where F: FnOnce(YieldSender<T>) -> Fut, Fut: Future<Output = ()> + 'a {
            let slot = ::std::rc::Rc::new(::std::cell::RefCell::new(YieldSlot { value: None }));
            let future = catch_future(body(YieldSender { slot: slot.clone() }));
            Self(Box::new(YieldState { slot, future: ::std::cell::RefCell::new(Some(Box::pin(future))) }))
        }
        pub(crate) async fn next(&self) -> Option<T> {
            ::std::future::poll_fn(|cx| self.0.poll_next(cx)).await
        }
    }
    struct SyncSignal(::tokio::sync::Notify);
    impl SyncSignal {
        fn new() -> Self { Self(::tokio::sync::Notify::new()) }
        fn wait(&self) -> impl Future<Output = ()> + '_ { self.0.notified() }
        fn notify(&self) { self.0.notify_waiters(); }
    }
}

trait __ZrCursor<T>: 'static {
    fn step_cursor(&mut self) -> ::std::option::Option<T>;
    fn copy_cursor(&self) -> ::std::boxed::Box<dyn __ZrCursor<T>>;
}
impl<T: 'static, I: ::std::iter::Iterator<Item = T> + ::std::clone::Clone + 'static> __ZrCursor<T> for I {
    fn step_cursor(&mut self) -> ::std::option::Option<T> { ::std::iter::Iterator::next(self) }
    fn copy_cursor(&self) -> ::std::boxed::Box<dyn __ZrCursor<T>> { ::std::boxed::Box::new(self.clone()) }
}
pub(crate) struct __ZrIterator<T: 'static>(::std::boxed::Box<dyn __ZrCursor<T>>);
impl<T: 'static> ::std::clone::Clone for __ZrIterator<T> { fn clone(&self) -> Self { Self(self.0.copy_cursor()) } }
impl<T: 'static> ::std::iter::Iterator for __ZrIterator<T> {
    type Item = T;
    fn next(&mut self) -> ::std::option::Option<T> { self.0.step_cursor() }
}
pub(crate) trait __ZrIterableTrait<T: 'static> { fn zr_iterator(&self) -> __ZrIterator<T>; }
pub(crate) struct __ZrIterable<T: 'static>(::std::rc::Rc<dyn ::std::ops::Fn() -> __ZrIterator<T>>);
impl<T: 'static> ::std::clone::Clone for __ZrIterable<T> { fn clone(&self) -> Self { Self(self.0.clone()) } }
impl<T: 'static> __ZrIterableTrait<T> for __ZrIterable<T> { fn zr_iterator(&self) -> __ZrIterator<T> { (self.0)() } }
impl<T: ::std::clone::Clone + 'static> __ZrIterableTrait<T> for ::std::vec::Vec<T> { fn zr_iterator(&self) -> __ZrIterator<T> { __ZrIterator(::std::boxed::Box::new(self.clone().into_iter())) } }

#[derive(Clone, Copy)]
struct Cursor {
    left: i32,
}

#[derive(Clone, Copy)]
struct Count {
    n: i32,
}

impl Cursor {
    fn next(&mut self) -> Option<i32> {
        if self.left == 0 {
            return None;
        }
        self.left -= 1;
        return Some(self.left + 1);
    }
}

impl Count {
    fn __zr_iterator(&self) -> crate::__ZrIterator<i32> {
        return crate::__ZrIterator(::std::boxed::Box::new(Cursor { left: self.n }));
    }
}

impl ::std::iter::Iterator for Cursor {
    type Item = i32;
    fn next(&mut self) -> ::std::option::Option<Self::Item> { <Cursor>::next(self) }
}

impl crate::__ZrIterableTrait<i32> for Count {
    fn zr_iterator(&self) -> crate::__ZrIterator<i32> { self.__zr_iterator() }
}
impl<'a> ::std::iter::IntoIterator for &'a Count {
    type Item = i32;
    type IntoIter = crate::__ZrIterator<Self::Item>;
    fn into_iter(self) -> Self::IntoIter { self.__zr_iterator() }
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

fn showAll<I: ::std::clone::Clone + 'static + crate::__ZrIterableTrait<i32>>(items: &I) {
    println!("generic {} {}", ({ let mut __zr_tmp_2 = crate::__ZrIterableTrait::zr_iterator(items); let __zr_tmp_4 = 0usize; let mut __zr_tmp_5 = None; let mut __zr_tmp_6: usize = 0; while let Some(__zr_tmp_3) = __zr_tmp_2.next() { if __zr_tmp_6 == __zr_tmp_4 { __zr_tmp_5 = Some(__zr_tmp_3); break; } __zr_tmp_6 += 1; } __zr_tmp_5 }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), { let mut __zr_tmp_7 = crate::__ZrIterableTrait::zr_iterator(items); let __zr_tmp_9 = 2; let mut __zr_tmp_10 = false; while let Some(__zr_tmp_8) = __zr_tmp_7.next() { if __zr_tmp_8 == __zr_tmp_9 { __zr_tmp_10 = true; break; } } __zr_tmp_10 });
    let mapped: Vec<i32> = { let mut __zr_tmp_12 = crate::__ZrIterableTrait::zr_iterator(items); let __zr_tmp_14 = &(::std::boxed::Box::new(|n: i32| n + 1)); let mut __zr_tmp_15 = ::std::vec::Vec::new(); while let Some(__zr_tmp_13) = __zr_tmp_12.next() { __zr_tmp_15.push((__zr_tmp_14)(__zr_tmp_13)); } __zr_tmp_15 };
    let filtered: Vec<i32> = { let mut __zr_tmp_17 = crate::__ZrIterableTrait::zr_iterator(items); let __zr_tmp_19 = &(::std::boxed::Box::new(|n: i32| n > 1)); let mut __zr_tmp_20 = ::std::vec::Vec::new(); while let Some(__zr_tmp_18) = __zr_tmp_17.next() { if (__zr_tmp_19)(__zr_tmp_18) { __zr_tmp_20.push(__zr_tmp_18); } } __zr_tmp_20 };
    println!("generic-lists {} {}", (mapped)[(0) as usize], ((filtered).len()));
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let xs: Vec<i32> = vec![1, 2, 3];
    println!("get {} {}", ({ let __zr_tmp_24 = &(xs); let mut __zr_tmp_22 = __zr_tmp_24.iter().cloned(); let __zr_tmp_25 = 0usize; let mut __zr_tmp_26 = None; let mut __zr_tmp_27: usize = 0; while let Some(__zr_tmp_23) = __zr_tmp_22.next() { if __zr_tmp_27 == __zr_tmp_25 { __zr_tmp_26 = Some(__zr_tmp_23); break; } __zr_tmp_27 += 1; } __zr_tmp_26 }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), !({ let __zr_tmp_30 = &(xs); let mut __zr_tmp_28 = __zr_tmp_30.iter().cloned(); let __zr_tmp_31 = 3usize; let mut __zr_tmp_32 = None; let mut __zr_tmp_33: usize = 0; while let Some(__zr_tmp_29) = __zr_tmp_28.next() { if __zr_tmp_33 == __zr_tmp_31 { __zr_tmp_32 = Some(__zr_tmp_29); break; } __zr_tmp_33 += 1; } __zr_tmp_32 }).is_some());
    println!("contains {} {}", { let __zr_tmp_36 = &(xs); let mut __zr_tmp_34 = __zr_tmp_36.iter().cloned(); let __zr_tmp_37 = 2; let mut __zr_tmp_38 = false; while let Some(__zr_tmp_35) = __zr_tmp_34.next() { if __zr_tmp_35 == __zr_tmp_37 { __zr_tmp_38 = true; break; } } __zr_tmp_38 }, { let __zr_tmp_42 = &(xs); let mut __zr_tmp_40 = __zr_tmp_42.iter().cloned(); let __zr_tmp_43 = 4; let mut __zr_tmp_44 = false; while let Some(__zr_tmp_41) = __zr_tmp_40.next() { if __zr_tmp_41 == __zr_tmp_43 { __zr_tmp_44 = true; break; } } __zr_tmp_44 });
    let mapped: Vec<i64> = { let __zr_tmp_48 = &(xs); let mut __zr_tmp_46 = __zr_tmp_48.iter().cloned(); let __zr_tmp_49 = &((::std::boxed::Box::new(double) as ::std::boxed::Box<dyn Fn(i32) -> i64>)); let mut __zr_tmp_50 = ::std::vec::Vec::new(); while let Some(__zr_tmp_47) = __zr_tmp_46.next() { __zr_tmp_50.push((__zr_tmp_49)(__zr_tmp_47)); } __zr_tmp_50 };
    let filtered: Vec<i32> = { let __zr_tmp_54 = &(xs); let mut __zr_tmp_52 = __zr_tmp_54.iter().cloned(); let __zr_tmp_55 = &(::std::boxed::Box::new(|n: i32| n > 1)); let mut __zr_tmp_56 = ::std::vec::Vec::new(); while let Some(__zr_tmp_53) = __zr_tmp_52.next() { if (__zr_tmp_55)(__zr_tmp_53) { __zr_tmp_56.push(__zr_tmp_53); } } __zr_tmp_56 };
    println!("arrays {} {} {} {} {}", (mapped)[(0) as usize], (mapped)[(2) as usize], ((filtered).len()), (filtered)[(0) as usize], ((xs).len()));
    let empty: Vec<i32> = vec![];
    println!("empty {} {} {} {}", !({ let __zr_tmp_60 = &(empty); let mut __zr_tmp_58 = __zr_tmp_60.iter().cloned(); let __zr_tmp_61 = 0usize; let mut __zr_tmp_62 = None; let mut __zr_tmp_63: usize = 0; while let Some(__zr_tmp_59) = __zr_tmp_58.next() { if __zr_tmp_63 == __zr_tmp_61 { __zr_tmp_62 = Some(__zr_tmp_59); break; } __zr_tmp_63 += 1; } __zr_tmp_62 }).is_some(), { let __zr_tmp_66 = &(empty); let mut __zr_tmp_64 = __zr_tmp_66.iter().cloned(); let __zr_tmp_67 = 1; let mut __zr_tmp_68 = false; while let Some(__zr_tmp_65) = __zr_tmp_64.next() { if __zr_tmp_65 == __zr_tmp_67 { __zr_tmp_68 = true; break; } } __zr_tmp_68 }, (({ let __zr_tmp_72 = &(empty); let mut __zr_tmp_70 = __zr_tmp_72.iter().cloned(); let __zr_tmp_73 = &(::std::boxed::Box::new(|n: i32| n + 1)); let mut __zr_tmp_74 = ::std::vec::Vec::new(); while let Some(__zr_tmp_71) = __zr_tmp_70.next() { __zr_tmp_74.push((__zr_tmp_73)(__zr_tmp_71)); } __zr_tmp_74 }).len()), (({ let __zr_tmp_78 = &(empty); let mut __zr_tmp_76 = __zr_tmp_78.iter().cloned(); let __zr_tmp_79 = &(::std::boxed::Box::new(|n: i32| true)); let mut __zr_tmp_80 = ::std::vec::Vec::new(); while let Some(__zr_tmp_77) = __zr_tmp_76.next() { if (__zr_tmp_79)(__zr_tmp_77) { __zr_tmp_80.push(__zr_tmp_77); } } __zr_tmp_80 }).len()));
    let items: Count = Count { n: 3 };
    println!("user {} {} {} {}", ({ let mut __zr_tmp_82 = items.__zr_iterator(); let __zr_tmp_84 = 0usize; let mut __zr_tmp_85 = None; let mut __zr_tmp_86: usize = 0; while let Some(__zr_tmp_83) = __zr_tmp_82.next() { if __zr_tmp_86 == __zr_tmp_84 { __zr_tmp_85 = Some(__zr_tmp_83); break; } __zr_tmp_86 += 1; } __zr_tmp_85 }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), !({ let mut __zr_tmp_87 = items.__zr_iterator(); let __zr_tmp_89 = 9usize; let mut __zr_tmp_90 = None; let mut __zr_tmp_91: usize = 0; while let Some(__zr_tmp_88) = __zr_tmp_87.next() { if __zr_tmp_91 == __zr_tmp_89 { __zr_tmp_90 = Some(__zr_tmp_88); break; } __zr_tmp_91 += 1; } __zr_tmp_90 }).is_some(), { let mut __zr_tmp_92 = items.__zr_iterator(); let __zr_tmp_94 = 2; let mut __zr_tmp_95 = false; while let Some(__zr_tmp_93) = __zr_tmp_92.next() { if __zr_tmp_93 == __zr_tmp_94 { __zr_tmp_95 = true; break; } } __zr_tmp_95 }, { let mut __zr_tmp_97 = items.__zr_iterator(); let __zr_tmp_99 = 5; let mut __zr_tmp_100 = false; while let Some(__zr_tmp_98) = __zr_tmp_97.next() { if __zr_tmp_98 == __zr_tmp_99 { __zr_tmp_100 = true; break; } } __zr_tmp_100 });
    let userMapped: Vec<i32> = { let mut __zr_tmp_102 = items.__zr_iterator(); let __zr_tmp_104 = &(::std::boxed::Box::new(|n: i32| n * 2)); let mut __zr_tmp_105 = ::std::vec::Vec::new(); while let Some(__zr_tmp_103) = __zr_tmp_102.next() { __zr_tmp_105.push((__zr_tmp_104)(__zr_tmp_103)); } __zr_tmp_105 };
    let userFiltered: Vec<i32> = { let mut __zr_tmp_107 = items.__zr_iterator(); let __zr_tmp_109 = &(::std::boxed::Box::new(|n: i32| n > 1)); let mut __zr_tmp_110 = ::std::vec::Vec::new(); while let Some(__zr_tmp_108) = __zr_tmp_107.next() { if (__zr_tmp_109)(__zr_tmp_108) { __zr_tmp_110.push(__zr_tmp_108); } } __zr_tmp_110 };
    println!("user-lists {} {} {} {}", (userMapped)[(0) as usize], (userMapped)[(2) as usize], ((userFiltered).len()), (userFiltered)[(0) as usize]);
    let r#abstract: crate::__ZrIterable<i32> = { let __zr_tmp_112 = items; crate::__ZrIterable(::std::rc::Rc::new(move || crate::__ZrIterableTrait::zr_iterator(&__zr_tmp_112))) };
    println!("abstract {}", { let mut __zr_tmp_113 = crate::__ZrIterableTrait::zr_iterator(&(r#abstract)); let __zr_tmp_115 = 2; let mut __zr_tmp_116 = false; while let Some(__zr_tmp_114) = __zr_tmp_113.next() { if __zr_tmp_114 == __zr_tmp_115 { __zr_tmp_116 = true; break; } } __zr_tmp_116 });
    showAll::<Vec<i32>>(&(xs));
    showAll::<Count>(&(items));
    println!("yield {} {}", ({ let mut __zr_tmp_118 = sequence(); let __zr_tmp_120 = 1usize; let mut __zr_tmp_121 = None; let mut __zr_tmp_122: usize = 0; while let Some(__zr_tmp_119) = __zr_tmp_118.next().await { if __zr_tmp_122 == __zr_tmp_120 { __zr_tmp_121 = Some(__zr_tmp_119); break; } __zr_tmp_122 += 1; } __zr_tmp_121 }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), { let mut __zr_tmp_123 = sequence(); let __zr_tmp_125 = 2; let mut __zr_tmp_126 = false; while let Some(__zr_tmp_124) = __zr_tmp_123.next().await { if __zr_tmp_124 == __zr_tmp_125 { __zr_tmp_126 = true; break; } } __zr_tmp_126 });
    let yieldMapped: Vec<i32> = { let mut __zr_tmp_128 = sequence(); let __zr_tmp_130 = &(::std::boxed::Box::new(|n: i32| n + 10)); let mut __zr_tmp_131 = ::std::vec::Vec::new(); while let Some(__zr_tmp_129) = __zr_tmp_128.next().await { __zr_tmp_131.push((__zr_tmp_130)(__zr_tmp_129)); } __zr_tmp_131 };
    let yieldFiltered: Vec<i32> = { let mut __zr_tmp_133 = sequence(); let __zr_tmp_135 = &(::std::boxed::Box::new(|n: i32| n > 1)); let mut __zr_tmp_136 = ::std::vec::Vec::new(); while let Some(__zr_tmp_134) = __zr_tmp_133.next().await { if (__zr_tmp_135)(__zr_tmp_134) { __zr_tmp_136.push(__zr_tmp_134); } } __zr_tmp_136 };
    println!("yield-lists {} {} {} {}", (yieldMapped)[(0) as usize], (yieldMapped)[(2) as usize], ((yieldFiltered).len()), (yieldFiltered)[(0) as usize]);
    let words: Vec<String> = vec![String::from("a"), String::from("bb")];
    let sizes: Vec<usize> = { let __zr_tmp_140 = &(words); let mut __zr_tmp_138 = __zr_tmp_140.iter().cloned(); let __zr_tmp_141 = &(::std::boxed::Box::new(|s: &str| (s).len())); let mut __zr_tmp_142 = ::std::vec::Vec::new(); while let Some(__zr_tmp_139) = __zr_tmp_138.next() { __zr_tmp_142.push((__zr_tmp_141)(&__zr_tmp_139)); } __zr_tmp_142 };
    let long: Vec<String> = { let __zr_tmp_146 = &(words); let mut __zr_tmp_144 = __zr_tmp_146.iter().cloned(); let __zr_tmp_147 = &(::std::boxed::Box::new(|s: &str| (s).len() > 1usize)); let mut __zr_tmp_148 = ::std::vec::Vec::new(); while let Some(__zr_tmp_145) = __zr_tmp_144.next() { if (__zr_tmp_147)(&__zr_tmp_145) { __zr_tmp_148.push(__zr_tmp_145); } } __zr_tmp_148 };
    let hasBB: bool = { let __zr_tmp_152 = &(words); let mut __zr_tmp_150 = __zr_tmp_152.iter().cloned(); let __zr_tmp_153 = ("bb").to_string(); let mut __zr_tmp_154 = false; while let Some(__zr_tmp_151) = __zr_tmp_150.next() { if ((&__zr_tmp_151).to_string() == (&__zr_tmp_153).to_string()) { __zr_tmp_154 = true; break; } } __zr_tmp_154 };
    println!("text {} {} {} {}", hasBB, (sizes)[(1) as usize], ((long)[(0) as usize]).as_str(), ({ let __zr_tmp_158 = &(words); let mut __zr_tmp_156 = __zr_tmp_158.iter().cloned(); let __zr_tmp_159 = 0usize; let mut __zr_tmp_160 = None; let mut __zr_tmp_161: usize = 0; while let Some(__zr_tmp_157) = __zr_tmp_156.next() { if __zr_tmp_161 == __zr_tmp_159 { __zr_tmp_160 = Some(__zr_tmp_157); break; } __zr_tmp_161 += 1; } __zr_tmp_160 }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}
