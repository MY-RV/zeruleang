#![forbid(unsafe_code)]
// Generado por zer desde v0_s11_tags.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

mod zr_rt {
    pub(super) fn run(main: fn()) {
        ::std::panic::set_hook(::std::boxed::Box::new(|_| {}));
        if let Err(error) = ::std::panic::catch_unwind(main) {
            eprintln!("limitación: {}", message(error.as_ref()));
            ::std::process::exit(1);
        }
    }
    pub(super) fn message(payload: &(dyn ::std::any::Any + Send)) -> ::std::string::String {
        let message = payload.downcast_ref::<::std::string::String>().map(|s| s.as_str())
            .or_else(|| payload.downcast_ref::<&str>().copied()).unwrap_or("fallo de la máquina");
        if message.contains("overflow") { "overflow entero".to_string() }
        else if message.contains("divide by zero") || message.contains("divisor of zero") { "división entera por cero".to_string() }
        else if message.contains("index out of bounds") { "índice fuera de rango".to_string() }
        else if message.contains("Option::unwrap()") { "valor vacío: revisa si es nil".to_string() }
        else { message.to_string() }
    }
    // Each leaf owns its value behind a mutex. Aggregate guards move the values
    // out while all descendant mutexes are held, then restore them before unlocking.
    pub(crate) trait SharedValue: Sized { type Storage: Storage<Value = Self>; }
    pub(crate) trait Storage: Sized {
        type Value;
        type Held<'a>: Held<Value = Self::Value> where Self: 'a;
        fn new(value: Self::Value) -> Self;
        fn into_value(self) -> Self::Value;
        fn lock(&self, name: &'static str) -> Self::Held<'_>;
    }
    pub(crate) trait Held {
        type Value;
        fn take(&mut self) -> Self::Value;
        fn put(&mut self, value: Self::Value);
    }
    pub(crate) struct Shared<T: SharedValue> { pub(crate) inner: ::std::sync::Arc<SharedInner<T>> }
    pub(crate) struct SharedInner<T: SharedValue> { storage: Option<T::Storage> }
    impl<T: SharedValue> ::std::ops::Deref for SharedInner<T> {
        type Target = T::Storage;
        fn deref(&self) -> &Self::Target { self.storage.as_ref().unwrap() }
    }
    impl<T: SharedValue> Drop for SharedInner<T> {
        fn drop(&mut self) { drop(self.storage.take().unwrap().into_value()); }
    }
    impl<T: SharedValue> Clone for Shared<T> { fn clone(&self) -> Self { Self { inner: self.inner.clone() } } }
    impl<T: SharedValue> Shared<T> {
        pub(crate) fn new(value: T) -> Self { Self { inner: ::std::sync::Arc::new(SharedInner { storage: Some(T::Storage::new(value)) }) } }
    }
    pub(crate) struct Leaf<T> { value: ::std::sync::Mutex<Option<T>>, #[cfg(debug_assertions)] id: usize }
    pub(crate) struct PieceGuard<'a, T> { held: ::std::sync::MutexGuard<'a, Option<T>>, #[cfg(debug_assertions)] id: usize }
    impl<T> Storage for Leaf<T> {
        type Value = T;
        type Held<'a> = PieceGuard<'a, T> where T: 'a;
        fn new(value: T) -> Self { Self { value: ::std::sync::Mutex::new(Some(value)), #[cfg(debug_assertions)] id: NEXT_PIECE.fetch_add(1, ::std::sync::atomic::Ordering::Relaxed) } }
        fn into_value(self) -> T { self.value.into_inner().unwrap_or_else(|e| e.into_inner()).unwrap() }
        fn lock(&self, name: &'static str) -> Self::Held<'_> {
            #[cfg(debug_assertions)] before_piece(self.id, name);
            let held = self.value.lock().unwrap_or_else(|e| e.into_inner());
            #[cfg(debug_assertions)] acquired_piece(self.id, name);
            PieceGuard { held, #[cfg(debug_assertions)] id: self.id }
        }
    }
    impl<T> Held for PieceGuard<'_, T> {
        type Value = T;
        fn take(&mut self) -> T { self.held.take().unwrap() }
        fn put(&mut self, value: T) { *self.held = Some(value); }
    }
    pub(crate) struct SharedGuard<H: Held> { value: Option<H::Value>, held: H }
    impl<H: Held> SharedGuard<H> {
        pub(crate) fn new(mut held: H) -> Self { let value = Some(held.take()); Self { value, held } }
    }
    impl<H: Held> ::std::ops::Deref for SharedGuard<H> {
        type Target = H::Value;
        fn deref(&self) -> &Self::Target { self.value.as_ref().unwrap() }
    }
    impl<H: Held> ::std::ops::DerefMut for SharedGuard<H> {
        fn deref_mut(&mut self) -> &mut Self::Target { self.value.as_mut().unwrap() }
    }
    impl<H: Held> Drop for SharedGuard<H> {
        fn drop(&mut self) { self.held.put(self.value.take().unwrap()); }
    }
    #[cfg(debug_assertions)]
    impl<T> Drop for PieceGuard<'_, T> {
        fn drop(&mut self) { graph().lock().unwrap_or_else(|e| e.into_inner()).owners.remove(&self.id); }
    }
    macro_rules! shared_leaf { ($($t:ty),*) => { $(impl SharedValue for $t { type Storage = Leaf<Self>; })* }; }
    shared_leaf!((), bool, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64, char, ::std::string::String);
    impl<T> SharedValue for Vec<T> { type Storage = Leaf<Self>; }
    impl<T> SharedValue for Option<T> { type Storage = Leaf<Self>; }
    impl<T: ?Sized> SharedValue for Box<T> { type Storage = Leaf<Self>; }
    impl<T: ?Sized> SharedValue for ::std::rc::Rc<T> { type Storage = Leaf<Self>; }
    impl<T: ?Sized> SharedValue for ::std::sync::Arc<T> { type Storage = Leaf<Self>; }
    impl<T: SharedValue> SharedValue for Shared<T> { type Storage = Leaf<Self>; }
    #[cfg(debug_assertions)]
    static NEXT_PIECE: ::std::sync::atomic::AtomicUsize = ::std::sync::atomic::AtomicUsize::new(1);
    #[cfg(debug_assertions)]
    static NEXT_SHARED_TASK: ::std::sync::atomic::AtomicUsize = ::std::sync::atomic::AtomicUsize::new(1);
    #[cfg(debug_assertions)]
    ::std::thread_local! { static SHARED_TASK: ::std::cell::Cell<usize> = const { ::std::cell::Cell::new(0) }; }
    #[cfg(debug_assertions)]
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    struct SharedTaskId { task: usize, thread: ::std::thread::ThreadId }
    #[cfg(debug_assertions)]
    impl ::std::fmt::Display for SharedTaskId {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result { write!(f, "{} (hilo {:?})", self.task, self.thread) }
    }
    #[cfg(debug_assertions)]
    fn shared_task_id() -> SharedTaskId { SharedTaskId { task: SHARED_TASK.with(|id| id.get()), thread: ::std::thread::current().id() } }
    #[cfg(debug_assertions)]
    pub(super) struct SharedTask<F> { future: ::std::pin::Pin<Box<F>>, id: usize }
    #[cfg(debug_assertions)]
    pub(super) fn shared_task<F>(future: F) -> SharedTask<F> {
        SharedTask { future: Box::pin(future), id: NEXT_SHARED_TASK.fetch_add(1, ::std::sync::atomic::Ordering::Relaxed) }
    }
    #[cfg(not(debug_assertions))]
    pub(super) fn shared_task<F>(future: F) -> F { future }
    #[cfg(debug_assertions)]
    impl<F: ::std::future::Future> ::std::future::Future for SharedTask<F> {
        type Output = F::Output;
        fn poll(self: ::std::pin::Pin<&mut Self>, cx: &mut ::std::task::Context<'_>) -> ::std::task::Poll<Self::Output> {
            struct Restore(usize);
            impl Drop for Restore { fn drop(&mut self) { SHARED_TASK.with(|id| id.set(self.0)); } }
            let this = self.get_mut();
            let _restore = Restore(SHARED_TASK.with(|id| id.replace(this.id)));
            this.future.as_mut().poll(cx)
        }
    }
    #[cfg(debug_assertions)]
    #[derive(Default)]
    struct LockGraph {
        owners: ::std::collections::HashMap<usize, (SharedTaskId, &'static str)>,
        waits: ::std::collections::HashMap<SharedTaskId, (usize, &'static str)>,
    }
    #[cfg(debug_assertions)]
    fn graph() -> &'static ::std::sync::Mutex<LockGraph> {
        static GRAPH: ::std::sync::OnceLock<::std::sync::Mutex<LockGraph>> = ::std::sync::OnceLock::new();
        GRAPH.get_or_init(Default::default)
    }
    #[cfg(debug_assertions)]
    fn before_piece(id: usize, name: &'static str) {
        let me = shared_task_id();
        let mut g = graph().lock().unwrap_or_else(|e| e.into_inner());
        g.waits.insert(me, (id, name));
        let mut next = id;
        while let Some(&(owner, _)) = g.owners.get(&next) {
            if owner == me {
                let mut chain = format!("deadlock: tarea {} espera candado {} ({})", me, id, name);
                let mut lock = id;
                while let Some(&(task, held_name)) = g.owners.get(&lock) {
                    chain.push_str(&format!("; candado {} ({}) pertenece a tarea {}", lock, held_name, task));
                    if task == me { break; }
                    match g.waits.get(&task) {
                        Some(&(waiting, waiting_name)) => { lock = waiting; chain.push_str(&format!(" que espera candado {} ({})", lock, waiting_name)); }
                        None => break,
                    }
                }
                g.waits.remove(&me); drop(g); panic!("{}", chain);
            }
            match g.waits.get(&owner) { Some(&(lock, _)) => next = lock, None => break }
        }
    }
    #[cfg(debug_assertions)]
    fn acquired_piece(id: usize, name: &'static str) {
        let me = shared_task_id();
        let mut g = graph().lock().unwrap_or_else(|e| e.into_inner());
        g.waits.remove(&me);
        g.owners.insert(id, (me, name));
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
            if let Some(error) = self.finish(::std::thread::panicking()) { ::std::panic::resume_unwind(error); }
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
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(action)) {
            Err(error) if !original_failure => *result = Err(error),
            _ => {}
        }
    }
}

#[derive(Clone, Copy)]
struct Counter {
    n: i32,
}
pub(crate) struct __zr_pieces_0 {
    pub(crate) n: <i32 as crate::zr_rt::SharedValue>::Storage,
}
pub(crate) struct __zr_held_1<'a> {
    n: <<i32 as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::Held<'a>,
}
impl crate::zr_rt::SharedValue for Counter { type Storage = __zr_pieces_0; }
impl crate::zr_rt::Storage for __zr_pieces_0 {
    type Value = Counter;
    type Held<'a> = __zr_held_1<'a> where Self: 'a;
    fn new(mut value: Self::Value) -> Self {
        let Counter { n } = value;
        Self {
            n: crate::zr_rt::Storage::new(n),
        }
    }
    fn into_value(self) -> Self::Value {
        Counter { n: crate::zr_rt::Storage::into_value(self.n) }
    }
    fn lock(&self, name: &'static str) -> Self::Held<'_> {
        __zr_held_1 {
            n: crate::zr_rt::Storage::lock(&self.n, name),
        }
    }
}
impl<'a> crate::zr_rt::Held for __zr_held_1<'a> {
    type Value = Counter;
    fn take(&mut self) -> Self::Value {
        Counter { n: crate::zr_rt::Held::take(&mut self.n) }
    }
    fn put(&mut self, mut value: Self::Value) {
        let Counter { n } = value;
        crate::zr_rt::Held::put(&mut self.n, n);
    }
}

impl Counter {
    fn inc(&mut self) {
        self.n += 1;
    }
}

fn locked() -> i32 {
    let mut __zr_live_5: crate::zr_rt::Live<crate::zr_rt::Shared<Counter>> = crate::zr_rt::Live(::std::option::Option::None);
    let mut __zr_pending_8: ::std::option::Option<(String,)> = ::std::option::Option::None;
    enum __zr_flow_9<Value, Exit0> {
        Value(Value),
        Exit0(Exit0),
    }
    let __zr_once_15 = crate::zr_rt::Once;
    let mut __zr_result_16 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_9<(), i32> {
        ::std::mem::drop(__zr_once_15);
        __zr_flow_9::Value({
            __zr_live_5.0 = ::std::option::Option::Some(crate::zr_rt::Shared::new(Counter { n: 0 }));
            let mut __zr_task_arg_2 = String::from("function cleanup");
            __zr_pending_8 = ::std::option::Option::Some((__zr_task_arg_2,));
            {
                let __zr_key_11 = ((*__zr_live_5)).clone();
                let mut __zr_lock_10 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_key_11).inner), "__zr_key_11"));
                let __zr_locked_12 = &mut *__zr_lock_10;
                {
                    (*__zr_locked_12).inc();
                    return __zr_flow_9::Exit0(9);
                }
            };
            return __zr_flow_9::Exit0(0);
        })
    }));
    let __zr_failed_17 = __zr_result_16.is_err();
    let mut __zr_cleanup_result_18: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some((mut __zr_deferred_4,)) = __zr_pending_8.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_18, __zr_failed_17, || {
            let mut __zr_deferred_4 = __zr_deferred_4;
            println!("{}", __zr_deferred_4);
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_19) = __zr_cleanup_result_18 { __zr_result_16 = ::std::result::Result::Err(__zr_cleanup_failure_19); }
    match __zr_result_16 {
        Ok(__zr_flow_9::Value(__zr_tmp_13)) => {
            unreachable!()
        },
        Ok(__zr_flow_9::Exit0(__zr_tmp_13)) => {
            return __zr_tmp_13;
        },
        Err(__zr_tmp_14) => {
            ::std::panic::resume_unwind(__zr_tmp_14)
        },
    }
}

fn plain(c: &crate::zr_rt::Shared<Counter>) -> i32 {
    {
        let __zr_key_21 = (c).clone();
        let mut __zr_lock_20 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_key_21).inner), "__zr_key_21"));
        let __zr_locked_22 = &mut *__zr_lock_20;
        {
            (*__zr_locked_22).inc();
            return 10;
        }
    };
    return 0;
}

fn tagged(c: &crate::zr_rt::Shared<Counter>) -> i32 {
    {
        let __zr_key_24 = (c).clone();
        let mut __zr_lock_23 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_key_24).inner), "__zr_key_24"));
        let __zr_locked_25 = &mut *__zr_lock_23;
        {
            (*__zr_locked_25).inc();
            return 11;
        }
    };
    return 0;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let a: i32 = {
        '__zr_blk_26: {
            if false {
                break '__zr_blk_26 1;
            } else {
                break '__zr_blk_26 ({
                    '__zr_blk_27: {
                        if true {
                            break '__zr_blk_27 2;
                        } else {
                            break '__zr_blk_27 ({
                                '__zr_blk_28: {
                                    break '__zr_blk_28 3;
                                }
                            });
                        }
                    }
                });
            }
        }
    };
    println!("{}", a);
    let last: i32 = {
        '__zr_blk_29: {
            if false {
                break '__zr_blk_29 1;
            } else if false {
                break '__zr_blk_29 2;
            } else {
                break '__zr_blk_29 ({
                    '__zr_blk_30: {
                        break '__zr_blk_30 3;
                    }
                });
            }
        }
    };
    println!("{}", last);
    let partial: Option<i32> = {
        '__zr_blk_31: {
            if false {
                break '__zr_blk_31 Some(1);
            } else {
                break '__zr_blk_31 ({
                    '__zr_blk_32: {
                        if false {
                            break '__zr_blk_32 Some(2);
                        }
                        break '__zr_blk_32 None;
                    }
                });
            }
        }
    };
    println!("{}", (partial).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let ignored: i32 = {
        '__zr_blk_33: {
            {
                '__zr_blk_34: {
                    if true {
                        break '__zr_blk_34 Some(1);
                    }
                    break '__zr_blk_34 None;
                }
            };
            break '__zr_blk_33 2;
        }
    };
    println!("{}", ignored);
    let loopValue: Option<i32> = {
        '__zr_blk_35: {
            'found: for i in 0..3 {
                if i == 1 {
                    break '__zr_blk_35 Some(i);
                }
            }
            break '__zr_blk_35 None;
        }
    };
    println!("{}", (loopValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let switchValue: i32 = ('__zr_blk_36: {
    match true {
        true => {
            break '__zr_blk_36 6;
        },
        false => {
            break '__zr_blk_36 7;
        },
    }
});
    println!("{}", switchValue);
    let counter: crate::zr_rt::Shared<Counter> = crate::zr_rt::Shared::new(Counter { n: 0 });
    println!("{}", plain(&counter));
    println!("{}", tagged(&counter));
    {
        let __zr_key_38 = (counter).clone();
        let mut __zr_lock_37 = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock(&(**(__zr_key_38).inner), "__zr_key_38"));
        let __zr_locked_39 = &mut *__zr_lock_37;
        {
            println!("{}", ((*__zr_locked_39).n).clone());
        }
    };
    {
        '__zr_blk_40: {
            if true {
                break '__zr_blk_40 Some(4);
            }
            break '__zr_blk_40 None;
        }
    };
    println!("after if");
    {
        '__zr_blk_41: {
            '__zr_label_loop: for i in 0..2 {
                break '__zr_blk_41 Some(5);
            }
            break '__zr_blk_41 None;
        }
    };
    println!("after for");
    '__zr_blk_42: {
        match true {
            true => {
                break '__zr_blk_42 6;
            },
            false => {
                break '__zr_blk_42 7;
            },
        }
    }
    ;
    {
        '__zr_blk_43: {
            break '__zr_blk_43 8;
        }
    };
    let cut: Option<i32> = {
        '__zr_blk_44: {
            if true {
                break '__zr_blk_44 None;
            } else {
                break '__zr_blk_44 Some(7);
            }
            break '__zr_blk_44 None;
        }
    };
    println!("{}", (cut).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let scope: Option<i32> = {
        '__zr_blk_45: {
            if true {
                break '__zr_blk_45 None;
            }
            break '__zr_blk_45 Some(8);
            break '__zr_blk_45 None;
        }
    };
    println!("{}", (scope).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", locked());
    '__zr_blk_46: for i in 0..2 {
        let mut __zr_pending_51: ::std::option::Option<(String,)> = ::std::option::Option::None;
        let mut __zr_pending_52: ::std::option::Option<(String,)> = ::std::option::Option::None;
        let __zr_once_56 = crate::zr_rt::Once;
        let mut __zr_result_57 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            ::std::mem::drop(__zr_once_56);
            let mut __zr_task_arg_65 = format!("defer {} first", i);
            __zr_pending_51 = ::std::option::Option::Some((__zr_task_arg_65,));
            let mut __zr_task_arg_68 = format!("defer {} second", i);
            __zr_pending_52 = ::std::option::Option::Some((__zr_task_arg_68,));
            println!("body {}", i);
        }));
        let __zr_failed_58 = __zr_result_57.is_err();
        let mut __zr_cleanup_result_59: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
        if let ::std::option::Option::Some((mut __zr_deferred_48,)) = __zr_pending_52.take() {
            crate::zr_rt::cleanup(&mut __zr_cleanup_result_59, __zr_failed_58, || {
                let mut __zr_deferred_48 = __zr_deferred_48;
                println!("{}", __zr_deferred_48);
            });
        }
        if let ::std::option::Option::Some((mut __zr_deferred_47,)) = __zr_pending_51.take() {
            crate::zr_rt::cleanup(&mut __zr_cleanup_result_59, __zr_failed_58, || {
                let mut __zr_deferred_47 = __zr_deferred_47;
                println!("{}", __zr_deferred_47);
            });
        }
        if let ::std::result::Result::Err(__zr_cleanup_failure_60) = __zr_cleanup_result_59 { __zr_result_57 = ::std::result::Result::Err(__zr_cleanup_failure_60); }
        match __zr_result_57 {
            Ok(__zr_tmp_54) => {
                __zr_tmp_54
            },
            Err(__zr_tmp_55) => {
                ::std::panic::resume_unwind(__zr_tmp_55)
            },
        }
    }
}
