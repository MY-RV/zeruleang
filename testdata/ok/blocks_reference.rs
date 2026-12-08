// Generado por zer desde blocks_reference.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, unused_unsafe, arithmetic_overflow, unconditional_panic)]

#[derive(Clone, Debug)]
struct ZrError { msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

mod zr_rt {
    ::std::thread_local! {
        static CURRENT_ORIGIN: ::std::cell::Cell<Option<u64>> = const { ::std::cell::Cell::new(None) };
        static PANIC_ORIGIN: ::std::cell::Cell<Option<u64>> = const { ::std::cell::Cell::new(None) };
    }
    static NEXT_ORIGIN: ::std::sync::atomic::AtomicU64 = ::std::sync::atomic::AtomicU64::new(1);
    pub(super) fn origin() -> u64 { NEXT_ORIGIN.fetch_add(1, ::std::sync::atomic::Ordering::Relaxed) }
    pub(super) struct Origin(Option<u64>);
    impl Origin {
        pub(super) fn enter(origin: Option<u64>) -> Self { Self(CURRENT_ORIGIN.with(|c| c.replace(origin))) }
    }
    impl Drop for Origin {
        fn drop(&mut self) { CURRENT_ORIGIN.with(|c| c.set(self.0)); }
    }
    pub(super) fn is_origin(payload: &(dyn ::std::any::Any + Send), origin: u64) -> bool {
        if let Some(e) = payload.downcast_ref::<Failure>() { return e.origin == Some(origin); }
        PANIC_ORIGIN.with(|p| p.get()) == Some(origin)
    }
    pub(super) struct Failure { pub message: ::std::string::String, pub origin: Option<u64> }
    pub(super) fn fail(message: &str, origin: Option<u64>) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string(), origin })
    }
    pub(super) fn run(main: fn()) {
        ::std::panic::set_hook(::std::boxed::Box::new(|_| PANIC_ORIGIN.with(|p| p.set(CURRENT_ORIGIN.with(|c| c.get())))));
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
    pub(super) fn catch_future<F: Future>(future: F) -> Catch<F> { Catch { future: Some(Box::pin(future)), origin: CURRENT_ORIGIN.with(|c| c.get()) } }
    impl<F: Future> Future for Catch<F> {
        type Output = Result<F::Output, Box<dyn ::std::any::Any + Send>>;
        fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
            let this = self.get_mut();
            let previous = CURRENT_ORIGIN.with(|c| c.replace(this.origin));
            let value = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| this.future.as_mut().unwrap().as_mut().poll(cx)));
            let value = match value {
                Ok(Poll::Pending) => Poll::Pending,
                Ok(Poll::Ready(v)) => match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| drop(this.future.take()))) {
                    Ok(()) => Poll::Ready(Ok(v)), Err(e) => Poll::Ready(Err(e)),
                },
                Err(e) => {
                    let original_panic = PANIC_ORIGIN.with(|p| p.get());
                    let _ = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| drop(this.future.take())));
                    PANIC_ORIGIN.with(|p| p.set(original_panic));
                    Poll::Ready(Err(e))
                }
            };
            this.origin = CURRENT_ORIGIN.with(|c| c.replace(previous));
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
    pub(super) struct Defers<'a>(pub ::std::vec::Vec<::std::boxed::Box<dyn FnOnce() + 'a>>);
    impl Drop for Defers<'_> {
        fn drop(&mut self) {
            let unwinding = ::std::thread::panicking();
            let original_origin = PANIC_ORIGIN.with(|p| p.get());
            let mut failure = None;
            while let Some(action) = self.0.pop() {
                if let Err(error) = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(action)) {
                    failure = Some((error, PANIC_ORIGIN.with(|p| p.get())));
                }
            }
            if unwinding { PANIC_ORIGIN.with(|p| p.set(original_origin)); }
            else if let Some((error, origin)) = failure {
                PANIC_ORIGIN.with(|p| p.set(origin));
                ::std::panic::resume_unwind(error);
            }
        }
    }
}

fn dobla(n: i8) -> i8 {
    let __zr_origin_2 = crate::zr_rt::Origin::enter(None);
    return n * 2i8;
}

fn __zr_checked_0(n: i8, __zr_origin_param_1: u64) -> i8 {
    let __zr_origin_3 = crate::zr_rt::Origin::enter(Some(__zr_origin_param_1));
    return n * 2i8;
}

fn zero() -> i32 {
    let __zr_origin_4 = crate::zr_rt::Origin::enter(None);
    return 0;
}

fn answer() -> i32 {
    let __zr_origin_5 = crate::zr_rt::Origin::enter(None);
    return 42;
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    let __zr_origin_6 = crate::zr_rt::Origin::enter(None);
    let mut __zr_tmp_7: Vec<Vec<i32>>;
    let mut __zr_tmp_8: bool;
    let mut __zr_tmp_9: bool;
    let mut __zr_tmp_10: Option<i32>;
    let mut __zr_tmp_11: Option<i32>;
    let mut __zr_tmp_12: String;
    let mut __zr_tmp_13: Option<String>;
    let mut __zr_tmp_14: Option<i64>;
    let mut __zr_tmp_15: i32;
    let mut __zr_tmp_16: Option<i32>;
    let mut __zr_tmp_17: Option<i32>;
    let mut __zr_tmp_18: Option<i32>;
    let mut __zr_tmp_19: Option<ZrError>;
    let mut __zr_tmp_20: Option<i32>;
    let mut __zr_tmp_21: Option<ZrError>;
    let mut __zr_tmp_22: Option<i8>;
    let mut __zr_tmp_23: Option<ZrError>;
    let mut __zr_tmp_24: Option<i32>;
    let mut __zr_tmp_25: Option<ZrError>;
    let mut __zr_tmp_26: Option<i32>;
    let mut __zr_tmp_27: crate::zr_rt::Task<i32>;
    let mut __zr_tmp_28: crate::zr_rt::Task<Option<i32>>;
    let mut __zr_tmp_29: Option<i32>;
    let mut __zr_tmp_30: crate::zr_rt::Task<()>;
    let mut __zr_tmp_31 = crate::zr_rt::Defers(::std::vec::Vec::new());
    __zr_tmp_7 = vec![vec![1, 2], vec![3, 4]];
    __zr_tmp_8 = (match {
        '__zr_blk_33: {
            '__zr_blk_34: for r in (&(__zr_tmp_7)).iter() {
                '__zr_blk_35: for c in (r).iter() {
                    if (*c) == 3 {
                        break '__zr_blk_33 Some(true);
                    }
                }
            }
            break '__zr_blk_33 None;
        }
    } { Some(__zr_tmp_32) => __zr_tmp_32, None => false });
    __zr_tmp_9 = (match {
        '__zr_blk_37: {
            '__zr_blk_38: for r in (&(__zr_tmp_7)).iter() {
                break '__zr_blk_37 ({
                    '__zr_blk_39: {
                        '__zr_blk_40: for c in (r).iter() {
                            break '__zr_blk_39 ({
                                '__zr_blk_41: {
                                    if (*c) == 3 {
                                        break '__zr_blk_41 Some(true);
                                    }
                                    break '__zr_blk_41 None;
                                }
                            });
                        }
                        break '__zr_blk_39 None;
                    }
                });
            }
            break '__zr_blk_37 None;
        }
    } { Some(__zr_tmp_36) => __zr_tmp_36, None => false });
    println!("{} {}", __zr_tmp_8, __zr_tmp_9);
    __zr_tmp_10 = {
        '__zr_blk_42: {
            '__zr_blk_43: for v in (&(vec![1, 8, 9])).iter() {
                if (*v) > 5 {
                    break '__zr_blk_42 Some((*v));
                }
            }
            break '__zr_blk_42 None;
        }
    };
    __zr_tmp_11 = {
        '__zr_blk_44: {
            '__zr_blk_45: for v in (&(vec![1, 2])).iter() {
                if (*v) == 1 {
                    break '__zr_blk_45;
                }
                break '__zr_blk_44 Some((*v));
            }
            break '__zr_blk_44 None;
        }
    };
    println!("{} {}", (__zr_tmp_10).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (__zr_tmp_11).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    __zr_tmp_12 = {
        '__zr_blk_46: {
            if true {
                break '__zr_blk_46 String::from("yes");
            } else {
                break '__zr_blk_46 String::from("no");
            }
        }
    };
    __zr_tmp_13 = {
        '__zr_blk_47: {
            if false {
                break '__zr_blk_47 Some(String::from("yes"));
            }
            break '__zr_blk_47 None;
        }
    };
    println!("{} {}", __zr_tmp_12, (__zr_tmp_13).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    __zr_tmp_14 = {
        '__zr_blk_48: {
            '__zr_blk_49: for n in (&(vec![1])).iter() {
                if true {
                    break '__zr_blk_48 Some(7i64);
                } else {
                    break '__zr_blk_48 Some(8i64);
                }
            }
            break '__zr_blk_48 None;
        }
    };
    println!("{}", (__zr_tmp_14).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    __zr_tmp_15 = {
        '__zr_blk_50: {
            '__zr_blk_51: loop {
                break '__zr_blk_50 6;
            }
        }
    };
    println!("{}", __zr_tmp_15 + 1);
    __zr_tmp_16 = {
        '__zr_blk_52: {
            if true {
                break '__zr_blk_52 Some(answer());
            }
            break '__zr_blk_52 None;
        }
    };
    println!("{}", (__zr_tmp_16).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    __zr_tmp_17 = {
        match crate::zr_rt::catch_future(async {
            '__zr_blk_54: {
                if true {
                    break '__zr_blk_54 Some(10 / zero());
                }
                break '__zr_blk_54 None;
            }
        }).await {
            Ok(__zr_tmp_55) => {
                __zr_tmp_55
            },
            Err(__zr_tmp_56) => {
                let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_56.as_ref()) };
                '__zr_blk_54: {
                    break '__zr_blk_54 Some(9);
                }
            },
        }
    };
    println!("{}", (__zr_tmp_17).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (__zr_tmp_57, __zr_tmp_58) = {
        match crate::zr_rt::catch_future(async {
            '__zr_blk_60: {
                if true {
                    break '__zr_blk_60 (Some(10 / zero()), None);
                } else {
                    break '__zr_blk_60 (None, Some(ZrError { msg: ("no match").to_string() }));
                }
            }
        }).await {
            Ok(__zr_tmp_61) => {
                __zr_tmp_61
            },
            Err(__zr_tmp_62) => {
                let _ = ZrError { msg: crate::zr_rt::message(__zr_tmp_62.as_ref()) };
                '__zr_blk_60: {
                    break '__zr_blk_60 (None, Some(ZrError { msg: ("division").to_string() }));
                }
            },
        }
    };
    __zr_tmp_18 = __zr_tmp_57;
    __zr_tmp_19 = __zr_tmp_58;
    if (__zr_tmp_19).is_some() {
        println!("{}", (__zr_tmp_19).as_ref().unwrap());
    } else {
        println!("{}", (__zr_tmp_18).unwrap() + 1);
    }
    let (__zr_tmp_63, __zr_tmp_64) = {
        '__zr_blk_65: {
            if false {
                break '__zr_blk_65 (Some(1), Some(ZrError { msg: ("x").to_string() }));
            }
            break '__zr_blk_65 (None, None);
        }
    };
    __zr_tmp_20 = __zr_tmp_63;
    __zr_tmp_21 = __zr_tmp_64;
    println!("{} {}", (__zr_tmp_20).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (__zr_tmp_21).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let (__zr_tmp_66, __zr_tmp_67) = {
        let __zr_origin_68 = crate::zr_rt::origin();
        match crate::zr_rt::catch_future(async {
            let __zr_origin_70 = crate::zr_rt::Origin::enter(Some(__zr_origin_68));
            '__zr_blk_71: {
                break '__zr_blk_71 __zr_checked_0(100i8, __zr_origin_68);
            }
        }).await {
            Ok(__zr_tmp_72) => {
                (Some(__zr_tmp_72), None)
            },
            Err(__zr_tmp_73) => {
                if !crate::zr_rt::is_origin(__zr_tmp_73.as_ref(), __zr_origin_68) { ::std::panic::resume_unwind(__zr_tmp_73); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_73.as_ref()) }))
            },
        }
    };
    __zr_tmp_22 = __zr_tmp_66;
    __zr_tmp_23 = __zr_tmp_67;
    println!("{} {}", (__zr_tmp_22).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (__zr_tmp_23).is_some());
    let (__zr_tmp_74, __zr_tmp_75) = {
        let __zr_origin_76 = crate::zr_rt::origin();
        match crate::zr_rt::catch_future(async {
            let __zr_origin_78 = crate::zr_rt::Origin::enter(Some(__zr_origin_76));
            '__zr_blk_79: {
                break '__zr_blk_79 4;
            }
        }).await {
            Ok(__zr_tmp_80) => {
                (Some(__zr_tmp_80), None)
            },
            Err(__zr_tmp_81) => {
                if !crate::zr_rt::is_origin(__zr_tmp_81.as_ref(), __zr_origin_76) { ::std::panic::resume_unwind(__zr_tmp_81); }
                (None, Some(ZrError { msg: crate::zr_rt::message(__zr_tmp_81.as_ref()) }))
            },
        }
    };
    __zr_tmp_24 = __zr_tmp_74;
    __zr_tmp_25 = __zr_tmp_75;
    println!("{} {}", (__zr_tmp_24).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")), (__zr_tmp_25).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    __zr_tmp_26 = ('__zr_blk_82: {
    match 2 {
        1 => {
            break '__zr_blk_82 Some(10);
        },
        _ => {},
    }
    None
});
    println!("{}", (match __zr_tmp_26 { Some(__zr_tmp_83) => __zr_tmp_83, None => 5 }));
    __zr_tmp_27 = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_84: {
                break '__zr_blk_84 12;
            }
        })
    };
    println!("{}", (__zr_tmp_27).result().await);
    __zr_tmp_28 = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_85: {
                if false {
                    break '__zr_blk_85 Some(7);
                }
                break '__zr_blk_85 None;
            }
        })
    };
    println!("{}", ((__zr_tmp_28).result().await).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    __zr_tmp_29 = None;
    println!("{}", ((match __zr_tmp_29 { Some(__zr_tmp_86) => Some(__zr_tmp_86), None => None })).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    __zr_tmp_31.0.push(::std::boxed::Box::new(move || unsafe {
        let __zr_origin_87 = crate::zr_rt::Origin::enter(None);
        {
            crate::zr_rt::spawn_fn(answer)
        };
    }));
    __zr_tmp_30 = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_88: {
                let mut __zr_tmp_89 = crate::zr_rt::Defers(::std::vec::Vec::new());
                __zr_tmp_89.0.push(::std::boxed::Box::new(move || unsafe {
                    let __zr_origin_90 = crate::zr_rt::Origin::enter(None);
                    answer();
                }));
            }
        })
    };
    (__zr_tmp_30).wait().await;
}
