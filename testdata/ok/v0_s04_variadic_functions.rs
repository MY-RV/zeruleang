#![forbid(unsafe_code)]
// Generado por zer desde v0_s04_variadic_functions.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, arithmetic_overflow, unconditional_panic)]

#[derive(Clone, Debug)]
struct ZrError { msg: String }
impl std::fmt::Display for ZrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg)
    }
}

mod zr_rt {
    pub(super) struct Failure { pub message: ::std::string::String }
    pub(super) fn fail(message: &str) -> ! {
        ::std::panic::panic_any(Failure { message: message.to_string() })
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
        async fn poll_result(&self, extract: fn(&mut Option<T>) -> Option<T>) -> Result<T, super::ZrError> {
            ::std::future::poll_fn(|cx| {
                let mut s = self.state.lock().unwrap();
                s.observed = true;
                match &mut s.value {
                    Some(Ok(value)) => Poll::Ready(extract(value).ok_or_else(|| super::ZrError {
                        msg: "el resultado de la tarea ya fue retirado".to_owned(),
                    })),
                    Some(Err(error)) => Poll::Ready(Err(super::ZrError { msg: error.clone() })),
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
    pub(super) fn all<T: 'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<Vec<T>> {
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
            if let Some((_, error)) = failure { fail(&error); }
            let mut values = Vec::with_capacity(tasks.len());
            for task in tasks { values.push(task.poll_result(extract).await.unwrap_or_else(|error| fail(&error.msg))); }
            values
        })
    }
    pub(super) fn allSettled<T: 'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<Vec<Result<T, super::ZrError>>> {
        for task in &tasks { task.state.lock().unwrap().observed = true; }
        spawn(move || async move {
            let mut values = Vec::with_capacity(tasks.len());
            for task in tasks { values.push(task.poll_result(extract).await); }
            values
        })
    }
    pub(super) fn race<T: 'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<T> {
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
            tasks.into_iter().nth(winner).unwrap().poll_result(extract).await.unwrap_or_else(|error| fail(&error.msg))
        })
    }
    pub(super) fn any<T: 'static>(tasks: Vec<Task<T>>, extract: fn(&mut Option<T>) -> Option<T>) -> Task<T> {
        for task in &tasks { task.state.lock().unwrap().observed = true; }
        spawn(move || async move {
            let winner = ::std::future::poll_fn(|cx| {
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
                if let Some((index, _)) = winner { Poll::Ready(Ok(index)) }
                else if pending { Poll::Pending }
                else { Poll::Ready(Err(last_error.map_or_else(|| "Async:any necesita al menos una tarea".to_owned(), |(_, error)| error))) }
            }).await;
            match winner {
                Ok(index) => tasks.into_iter().nth(index).unwrap().poll_result(extract).await.unwrap_or_else(|error| fail(&error.msg)),
                Err(error) => fail(&error),
            }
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
}

#[derive(Clone, Copy)]
struct Logger {
    id: i32,
}

impl Logger {
    fn log(&self, items: &[&str]) {
        for item in (items).iter().copied() {
            println!("{}:{}", self.id, item);
        }
    }
}

fn show<T: ::std::clone::Clone + 'static + ::std::fmt::Display>(items: &[&T]) {
    for item in (items).iter().copied() {
        println!("{}", item);
    }
}

fn first<T: ::std::clone::Clone + 'static>(items: &[&T]) -> T {
    return ((items)[(0) as usize]).clone();
}

fn invoke(output: &impl Fn(&[i32]) -> ()) {
    { let __zr_callable_0 = &(output); let __zr_variadic_5: i32 = 12; let __zr_variadic_6: i32 = 13; let __zr_tmp_1: &[i32] = &[__zr_variadic_5, __zr_variadic_6]; (__zr_callable_0)(__zr_tmp_1) };
}

fn invokeText(output: &impl Fn(&[&str]) -> ()) {
    { let __zr_callable_2 = &(output); let __zr_variadic_8: &str = "ref-a"; let __zr_variadic_9: &str = "ref-b"; let __zr_tmp_3: &[&str] = &[__zr_variadic_8, __zr_variadic_9]; (__zr_callable_2)(__zr_tmp_3) };
}

fn genericReference<T: ::std::clone::Clone + 'static + ::std::fmt::Display>(value: &T) {
    let output: ::std::boxed::Box<dyn Fn(&[&T]) -> () + '_> = ::std::boxed::Box::new(__zr_variadic_ref_11::<T>);
    { let __zr_callable_4 = &(output); let __zr_variadic_12: &T = value; let __zr_tmp_5: &[&T] = &[__zr_variadic_12]; (__zr_callable_4)(__zr_tmp_5) };
}

fn length<T: ::std::clone::Clone + 'static>(items: &[&T]) -> usize {
    return ((items).len());
}

fn nestedReference<T: ::std::clone::Clone + 'static>(value: &[T]) -> usize {
    let output: ::std::boxed::Box<dyn Fn(&[&[T]]) -> usize + '_> = ::std::boxed::Box::new(__zr_variadic_ref_15::<T>);
    return { let __zr_callable_6 = &(output); let __zr_variadic_16: &[T] = value; let __zr_tmp_7: &[&[T]] = &[__zr_variadic_16]; (__zr_callable_6)(__zr_tmp_7) };
}

fn tupleReference<T: ::std::clone::Clone + 'static>(value: &(T, i32)) -> usize {
    let output: ::std::boxed::Box<dyn Fn(&[&(T, i32)]) -> usize + '_> = ::std::boxed::Box::new(__zr_variadic_ref_18::<T>);
    return { let __zr_callable_8 = &(output); let __zr_variadic_19: &(T, i32) = value; let __zr_tmp_9: &[&(T, i32)] = &[__zr_variadic_19]; (__zr_callable_8)(__zr_tmp_9) };
}

async fn wait(items: &[&str]) -> usize {
    let task: crate::zr_rt::Task<i32> = {
        crate::zr_rt::spawn(move || async move {
            '__zr_blk_10: {
                break '__zr_blk_10 1;
            }
        })
    };
    let _ = (task).wait_copy().await;
    return ((items).len());
}

fn main() { zr_rt::run_tasks(async { zr_main().await; }) }

async fn zr_main() {
    show::<i32>(&[]);
    { let __zr_variadic_24: &i32 = &(1); let __zr_variadic_25: &i32 = &(2); let __zr_tmp_11: &[&i32] = &[__zr_variadic_24, __zr_variadic_25]; show::<i32>(__zr_tmp_11) };
    { let __zr_variadic_26: &String = &(("a").to_string()); let __zr_variadic_27: &String = &(("b").to_string()); let __zr_tmp_12: &[&String] = &[__zr_variadic_26, __zr_variadic_27]; show::<String>(__zr_tmp_12) };
    let xs: Vec<i32> = vec![3, 4];
    { let __zr_variadic_28: &[i32] = &(xs); let __zr_tmp_15: &[&i32] = &({ let mut __zr_tmp_13: ::std::vec::Vec<&i32> = ::std::vec::Vec::new(); for __zr_tmp_14 in (__zr_variadic_28).iter() { __zr_tmp_13.push(__zr_tmp_14); } __zr_tmp_13 })[..]; show::<i32>(__zr_tmp_15) };
    { let __zr_variadic_29: &i32 = &(5); let __zr_variadic_30: &[i32] = &(xs); let __zr_variadic_31: &i32 = &(6); let __zr_tmp_18: &[&i32] = &({ let mut __zr_tmp_16: ::std::vec::Vec<&i32> = ::std::vec::Vec::new(); __zr_tmp_16.push(__zr_variadic_29); for __zr_tmp_17 in (__zr_variadic_30).iter() { __zr_tmp_16.push(__zr_tmp_17); } __zr_tmp_16.push(__zr_variadic_31); __zr_tmp_16 })[..]; show::<i32>(__zr_tmp_18) };
    println!("{}", { let __zr_variadic_32: &i32 = &(7); let __zr_variadic_33: &i32 = &(8); let __zr_tmp_19: &[&i32] = &[__zr_variadic_32, __zr_variadic_33]; first::<i32>(__zr_tmp_19) });
    let logger: Logger = Logger { id: 9 };
    { let __zr_receiver_20 = &logger; let __zr_variadic_34: &str = "c"; let __zr_variadic_35: &str = "d"; let __zr_tmp_21: &[&str] = &[__zr_variadic_34, __zr_variadic_35]; __zr_receiver_20.log(__zr_tmp_21) };
    let count: ::std::boxed::Box<dyn Fn(&[i32]) -> usize + '_> = (::std::boxed::Box::new(move |items: &[i32]| ((items).len())) as ::std::boxed::Box<dyn Fn(&[i32]) -> usize>);
    println!("{}", (count)(&[]));
    println!("{}", { let __zr_callable_22 = &(count); let __zr_variadic_36: i32 = 1; let __zr_variadic_37: &[i32] = &(xs); let __zr_variadic_38: i32 = 2; let __zr_tmp_25: &[i32] = &({ let mut __zr_tmp_23: ::std::vec::Vec<i32> = ::std::vec::Vec::new(); __zr_tmp_23.push(__zr_variadic_36); for __zr_tmp_24 in (__zr_variadic_37).iter() { __zr_tmp_23.push(*__zr_tmp_24); } __zr_tmp_23.push(__zr_variadic_38); __zr_tmp_23 })[..]; (__zr_callable_22)(__zr_tmp_25) });
    let output: ::std::boxed::Box<dyn Fn(&[i32]) -> () + '_> = (::std::boxed::Box::new(__zr_variadic_ref_39) as ::std::boxed::Box<dyn Fn(&[i32]) -> ()>);
    { let __zr_callable_26 = &(output); let __zr_variadic_40: i32 = 10; let __zr_variadic_41: i32 = 11; let __zr_tmp_27: &[i32] = &[__zr_variadic_40, __zr_variadic_41]; (__zr_callable_26)(__zr_tmp_27) };
    invoke(&(output));
    let textOutput: ::std::boxed::Box<dyn Fn(&[&str]) -> () + '_> = (::std::boxed::Box::new(__zr_variadic_ref_42) as ::std::boxed::Box<dyn Fn(&[&str]) -> ()>);
    invokeText(&(textOutput));
    genericReference::<i32>(&(14));
    genericReference::<String>(&(("generic-ref").to_string()));
    println!("{}", nestedReference::<i32>(&(vec![15, 16])));
    println!("{}", tupleReference::<i32>(&((17, 18))));
    let display: ::std::boxed::Box<dyn Fn(&[&str]) -> () + '_> = ::std::boxed::Box::new(|items: &[&str]| {
        for item in (items).iter().copied() {
            println!("{}", item);
        }
    });
    { let __zr_callable_28 = &(display); let __zr_variadic_45: &str = "arrow"; let __zr_variadic_46: &[String] = &(vec![String::from("spread")]); let __zr_tmp_31: &[&str] = &({ let mut __zr_tmp_29: ::std::vec::Vec<&str> = ::std::vec::Vec::new(); __zr_tmp_29.push(__zr_variadic_45); for __zr_tmp_30 in (__zr_variadic_46).iter() { __zr_tmp_29.push(__zr_tmp_30.as_str()); } __zr_tmp_29 })[..]; (__zr_callable_28)(__zr_tmp_31) };
    let mut total: i32 = 0;
    let mut accumulate: ::std::boxed::Box<dyn FnMut(&[i32]) -> i32 + '_> = ::std::boxed::Box::new(|items: &[i32]| {
        for item in (items).iter() {
            total += (*item);
        }
        return total;
    });
    println!("{}", { let __zr_callable_32 = &mut (accumulate); let __zr_variadic_49: i32 = 1; let __zr_variadic_50: i32 = 2; let __zr_tmp_33: &[i32] = &[__zr_variadic_49, __zr_variadic_50]; (__zr_callable_32)(__zr_tmp_33) });
    println!("{}", { let __zr_callable_34 = &mut (accumulate); let __zr_variadic_51: &[i32] = &(xs); let __zr_variadic_52: i32 = 5; let __zr_tmp_37: &[i32] = &({ let mut __zr_tmp_35: ::std::vec::Vec<i32> = ::std::vec::Vec::new(); for __zr_tmp_36 in (__zr_variadic_51).iter() { __zr_tmp_35.push(*__zr_tmp_36); } __zr_tmp_35.push(__zr_variadic_52); __zr_tmp_35 })[..]; (__zr_callable_34)(__zr_tmp_37) });
    let owned: String = String::from("consumed");
    let consume: ::std::boxed::Box<dyn FnOnce(&[i32]) -> String + '_> = (::std::boxed::Box::new(move |items: &[i32]| {
        println!("{}", ((items).len()));
        return owned;
    }) as ::std::boxed::Box<dyn FnOnce(&[i32]) -> String>);
    println!("{}", { let __zr_callable_38 = (consume); let __zr_variadic_54: i32 = 1; let __zr_variadic_55: i32 = 2; let __zr_tmp_39: &[i32] = &[__zr_variadic_54, __zr_variadic_55]; (__zr_callable_38)(__zr_tmp_39) });
    let launched: crate::zr_rt::Task<usize> = {
        let mut __zr_task_arg_59 = count;
        let mut __zr_task_arg_60 = 1;
        let mut __zr_task_arg_61 = xs;
        let mut __zr_task_arg_62 = 2;
        {
            crate::zr_rt::spawn(move || async move {
                return { let __zr_callable_40 = &(__zr_task_arg_59); let __zr_variadic_56: i32 = __zr_task_arg_60; let __zr_variadic_57: &[i32] = &(__zr_task_arg_61); let __zr_variadic_58: i32 = __zr_task_arg_62; let __zr_tmp_43: &[i32] = &({ let mut __zr_tmp_41: ::std::vec::Vec<i32> = ::std::vec::Vec::new(); __zr_tmp_41.push(__zr_variadic_56); for __zr_tmp_42 in (__zr_variadic_57).iter() { __zr_tmp_41.push(*__zr_tmp_42); } __zr_tmp_41.push(__zr_variadic_58); __zr_tmp_41 })[..]; (__zr_callable_40)(__zr_tmp_43) };
            })
        }
    };
    let (launchedValue, _launchedErr) = (match (launched).wait_copy().await { ::std::result::Result::Ok(__zr_value_44) => (Some(__zr_value_44), None), ::std::result::Result::Err(__zr_error_45) => (None, Some(__zr_error_45)) });
    println!("{}", (launchedValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let threaded: crate::zr_rt::Task<i32> = {
        let mut __zr_task_arg_65 = 9;
        let mut __zr_task_arg_66 = 10;
        crate::zr_rt::thread_fn(move || { let __zr_variadic_63: &i32 = &(__zr_task_arg_65); let __zr_variadic_64: &i32 = &(__zr_task_arg_66); let __zr_tmp_46: &[&i32] = &[__zr_variadic_63, __zr_variadic_64]; first::<i32>(__zr_tmp_46) })
    };
    let (threadedValue, _threadedErr) = (match (threaded).wait_copy().await { ::std::result::Result::Ok(__zr_value_47) => (Some(__zr_value_47), None), ::std::result::Result::Err(__zr_error_48) => (None, Some(__zr_error_48)) });
    println!("{}", (threadedValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let emptyCount: ::std::boxed::Box<dyn Fn(&[i32]) -> usize + '_> = (::std::boxed::Box::new(move |items: &[i32]| ((items).len())) as ::std::boxed::Box<dyn Fn(&[i32]) -> usize>);
    let zero: crate::zr_rt::Task<usize> = {
        let mut __zr_task_arg_67 = emptyCount;
        {
            crate::zr_rt::spawn(move || async move {
                return (__zr_task_arg_67)(&[]);
            })
        }
    };
    let (zeroValue, _zeroErr) = (match (zero).wait_copy().await { ::std::result::Result::Ok(__zr_value_49) => (Some(__zr_value_49), None), ::std::result::Result::Err(__zr_error_50) => (None, Some(__zr_error_50)) });
    println!("{}", (zeroValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let captured: String = String::from("task-consumed");
    let finish: ::std::boxed::Box<dyn FnOnce(&[i32]) -> String + '_> = (::std::boxed::Box::new(move |items: &[i32]| {
        println!("{}", ((items).len()));
        return captured;
    }) as ::std::boxed::Box<dyn FnOnce(&[i32]) -> String>);
    let task: crate::zr_rt::Task<String> = {
        let mut __zr_task_arg_70 = finish;
        let mut __zr_task_arg_71 = 1;
        {
            crate::zr_rt::spawn(move || async move {
                return { let __zr_callable_51 = (__zr_task_arg_70); let __zr_variadic_69: i32 = __zr_task_arg_71; let __zr_tmp_52: &[i32] = &[__zr_variadic_69]; (__zr_callable_51)(__zr_tmp_52) };
            })
        }
    };
    let (taskValue, _taskErr) = (match (task).wait().await { ::std::result::Result::Ok(__zr_value_53) => (Some(__zr_value_53), None), ::std::result::Result::Err(__zr_error_54) => (None, Some(__zr_error_54)) });
    println!("{}", (taskValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", { let __zr_variadic_72: &str = "wait"; let __zr_variadic_73: &str = "done"; let __zr_tmp_55: &[&str] = &[__zr_variadic_72, __zr_variadic_73]; ::std::boxed::Box::pin(wait(__zr_tmp_55)).await });
}

pub(crate) fn __zr_variadic_ref_11<T: ::std::clone::Clone + 'static + ::std::fmt::Display>(items: &[&T]) {
    for item in (items).iter().copied() {
        println!("{}", item);
    }
}

pub(crate) fn __zr_variadic_ref_15<T: ::std::clone::Clone + 'static>(items: &[&[T]]) -> usize {
    return ((items).len());
}

pub(crate) fn __zr_variadic_ref_18<T: ::std::clone::Clone + 'static>(items: &[&(T, i32)]) -> usize {
    return ((items).len());
}

pub(crate) fn __zr_variadic_ref_39(items: &[i32]) {
    for item in (items).iter() {
        println!("{}", (*item));
    }
}

pub(crate) fn __zr_variadic_ref_42(items: &[&str]) {
    for item in (items).iter().copied() {
        println!("{}", item);
    }
}
