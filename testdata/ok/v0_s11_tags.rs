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
        const PIECES: usize;
        fn new_at(value: Self::Value, next: &mut usize) -> Self;
        fn into_value(self) -> Self::Value;
        fn first_id(&self) -> usize;
        fn lock(&self, name: &'static str, explicit: bool) -> Result<Self::Held<'_>, String>;

        fn lock_implicit(&self, name: &'static str) -> Self::Held<'_> {
            self.lock(name, false).unwrap_or_else(|msg| panic!("{}", msg))
        }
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
        pub(crate) fn new(value: T) -> Self {
            let mut next = NEXT_PIECE.fetch_add(T::Storage::PIECES, ::std::sync::atomic::Ordering::Relaxed);
            let storage = T::Storage::new_at(value, &mut next);
            Self { inner: ::std::sync::Arc::new(SharedInner { storage: Some(storage) }) }
        }
    }
    pub(crate) struct Leaf<T> {
        slot: ::std::sync::Mutex<PieceSlot<T>>,
        ready: ::std::sync::Condvar,
        owner: ::std::sync::Arc<::std::sync::atomic::AtomicUsize>,
        id: usize,
    }
    struct PieceSlot<T> { value: Option<T>, waiters: usize }
    pub(crate) struct PieceGuard<'a, T> { leaf: &'a Leaf<T>, value: Option<T> }
    impl<T> Storage for Leaf<T> {
        type Value = T;
        type Held<'a> = PieceGuard<'a, T> where T: 'a;
        const PIECES: usize = 1;
        fn new_at(value: T, next: &mut usize) -> Self {
            let id = *next;
            *next += 1;
            Self {
                slot: ::std::sync::Mutex::new(PieceSlot { value: Some(value), waiters: 0 }),
                ready: ::std::sync::Condvar::new(),
                owner: ::std::sync::Arc::new(::std::sync::atomic::AtomicUsize::new(0)),
                id,
            }
        }
        fn into_value(self) -> T { self.slot.into_inner().unwrap_or_else(|e| e.into_inner()).value.unwrap() }
        fn first_id(&self) -> usize { self.id }
        fn lock(&self, name: &'static str, explicit: bool) -> Result<Self::Held<'_>, String> {
            use ::std::sync::atomic::Ordering;
            let me = shared_thread();
            let mut slot = self.slot.lock().unwrap_or_else(|e| e.into_inner());
            if slot.value.is_none() {
                slot.waiters += 1;
                let delay = ::std::time::Duration::from_secs(1);
                let deadline = ::std::time::Instant::now() + delay;
                let mut registered = false;
                while slot.value.is_none() {
                    let remaining = deadline.saturating_duration_since(::std::time::Instant::now());
                    if remaining.is_zero() {
                        let mut waits = lock_waits();
                        if !registered {
                            waits.insert(me, LockWait { id: self.id, name, explicit, owner: self.owner.clone() });
                            registered = true;
                        }
                        if let Some(msg) = deadlock(&waits, me) {
                            waits.remove(&me);
                            slot.waiters -= 1;
                            return Err(msg);
                        }
                    }
                    let timeout = if remaining.is_zero() { delay } else { remaining };
                    let (next, _) = self.ready.wait_timeout(slot, timeout).unwrap_or_else(|e| e.into_inner());
                    slot = next;
                }
                if registered {
                    lock_waits().remove(&me);
                }
                slot.waiters -= 1;
            }
            self.owner.store(me, Ordering::Release);
            Ok(PieceGuard { leaf: self, value: slot.value.take() })
        }
    }
    impl<T> Held for PieceGuard<'_, T> {
        type Value = T;
        fn take(&mut self) -> T { self.value.take().unwrap() }
        fn put(&mut self, value: T) { self.value = Some(value); }
    }
    impl<T> Drop for PieceGuard<'_, T> {
        fn drop(&mut self) {
            let mut slot = self.leaf.slot.lock().unwrap_or_else(|e| e.into_inner());
            self.leaf.owner.store(0, ::std::sync::atomic::Ordering::Release);
            slot.value = self.value.take();
            if slot.waiters > 0 {
                self.leaf.ready.notify_one();
            }
        }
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
    macro_rules! shared_leaf { ($($t:ty),*) => { $(impl SharedValue for $t { type Storage = Leaf<Self>; })* }; }
    shared_leaf!((), bool, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64, char, ::std::string::String);
    impl<T> SharedValue for Vec<T> { type Storage = Leaf<Self>; }
    impl<T> SharedValue for Option<T> { type Storage = Leaf<Self>; }
    impl<T: ?Sized> SharedValue for Box<T> { type Storage = Leaf<Self>; }
    impl<T: ?Sized> SharedValue for ::std::rc::Rc<T> { type Storage = Leaf<Self>; }
    impl<T: ?Sized> SharedValue for ::std::sync::Arc<T> { type Storage = Leaf<Self>; }
    impl<T: SharedValue> SharedValue for Shared<T> { type Storage = Leaf<Self>; }
    // A contiguous ID range per allocation orders whole objects and their pieces
    // consistently, even when other threads allocate objects concurrently.
    static NEXT_PIECE: ::std::sync::atomic::AtomicUsize = ::std::sync::atomic::AtomicUsize::new(1);
    fn shared_thread() -> usize {
        use ::std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT_THREAD: AtomicUsize = AtomicUsize::new(1);
        ::std::thread_local! { static ID: usize = NEXT_THREAD.fetch_add(1, Ordering::Relaxed); }
        ID.with(|id| *id)
    }

    // Lock bodies run synchronously, so a thread holds its pieces until it leaves
    // the block. Only waits that reach the timeout enter the graph.
    struct LockWait {
        id: usize,
        name: &'static str,
        explicit: bool,
        owner: ::std::sync::Arc<::std::sync::atomic::AtomicUsize>,
    }
    type LockWaits = ::std::collections::HashMap<usize, LockWait>;
    fn lock_waits() -> ::std::sync::MutexGuard<'static, LockWaits> {
        static WAITS: ::std::sync::OnceLock<::std::sync::Mutex<LockWaits>> = ::std::sync::OnceLock::new();
        WAITS.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
    }
    fn deadlock(waits: &LockWaits, me: usize) -> Option<String> {
        use ::std::sync::atomic::Ordering;
        let mut task = me;
        let mut chain = Vec::new();
        let mut has_explicit = false;
        for _ in 0..waits.len() {
            let waiting = waits.get(&task)?;
            let owner = waiting.owner.load(Ordering::Acquire);
            has_explicit |= waiting.explicit;
            chain.push((task, waiting, owner));
            if owner == me {
                // Prefer a lock with a Result over an implicit access without one.
                if has_explicit && !waits[&me].explicit {
                    return None;
                }
                let mut msg = String::from("deadlock:");
                for (task, waiting, owner) in chain {
                    msg.push_str(&format!(" tarea {} espera candado {} ({}) de tarea {};", task, waiting.id, waiting.name, owner));
                }
                return Some(msg);
            }
            task = owner;
        }
        None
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
    const PIECES: usize = <<i32 as crate::zr_rt::SharedValue>::Storage as crate::zr_rt::Storage>::PIECES;
    fn new_at(mut value: Self::Value, next: &mut usize) -> Self {
        let Counter { n } = value;
        Self {
            n: crate::zr_rt::Storage::new_at(n, next),
        }
    }
    fn into_value(self) -> Self::Value {
        Counter { n: crate::zr_rt::Storage::into_value(self.n) }
    }
    fn first_id(&self) -> usize { crate::zr_rt::Storage::first_id(&self.n) }
    fn lock(&self, name: &'static str, explicit: bool) -> ::std::result::Result<Self::Held<'_>, ::std::string::String> {
        ::std::result::Result::Ok(__zr_held_1 {
            n: crate::zr_rt::Storage::lock(&self.n, name, explicit)?,
        })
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
    let __zr_once_17 = crate::zr_rt::Once;
    let mut __zr_result_18 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> __zr_flow_9<(), i32> {
        ::std::mem::drop(__zr_once_17);
        __zr_flow_9::Value({
            __zr_live_5.0 = ::std::option::Option::Some(crate::zr_rt::Shared::new(Counter { n: 0 }));
            let mut __zr_task_arg_2 = String::from("function cleanup");
            __zr_pending_8 = ::std::option::Option::Some((__zr_task_arg_2,));
            '__zr_acquire_10: {
                let __zr_key_11 = ((*__zr_live_5)).clone();
                let __zr_held_12 = match crate::zr_rt::Storage::lock(&(**(__zr_key_11).inner), "c", true) { ::std::result::Result::Ok(held) => held, ::std::result::Result::Err(_) => break '__zr_acquire_10 };
                let mut __zr_lock_13 = crate::zr_rt::SharedGuard::new(__zr_held_12);
                let __zr_locked_14 = &mut *__zr_lock_13;
                {
                    (*__zr_locked_14).inc();
                    return __zr_flow_9::Exit0(9);
                }
            };
            return __zr_flow_9::Exit0(0);
        })
    }));
    let __zr_failed_19 = __zr_result_18.is_err();
    let mut __zr_cleanup_result_20: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
    if let ::std::option::Option::Some((mut __zr_deferred_4,)) = __zr_pending_8.take() {
        crate::zr_rt::cleanup(&mut __zr_cleanup_result_20, __zr_failed_19, || {
            let mut __zr_deferred_4 = __zr_deferred_4;
            println!("{}", __zr_deferred_4);
        });
    }
    if let ::std::result::Result::Err(__zr_cleanup_failure_21) = __zr_cleanup_result_20 { __zr_result_18 = ::std::result::Result::Err(__zr_cleanup_failure_21); }
    match __zr_result_18 {
        Ok(__zr_flow_9::Value(__zr_tmp_15)) => {
            unreachable!()
        },
        Ok(__zr_flow_9::Exit0(__zr_tmp_15)) => {
            return __zr_tmp_15;
        },
        Err(__zr_tmp_16) => {
            ::std::panic::resume_unwind(__zr_tmp_16)
        },
    }
}

fn plain(c: &crate::zr_rt::Shared<Counter>) -> i32 {
    '__zr_acquire_22: {
        let __zr_key_23 = (c).clone();
        let __zr_held_24 = match crate::zr_rt::Storage::lock(&(**(__zr_key_23).inner), "c", true) { ::std::result::Result::Ok(held) => held, ::std::result::Result::Err(_) => break '__zr_acquire_22 };
        let mut __zr_lock_25 = crate::zr_rt::SharedGuard::new(__zr_held_24);
        let __zr_locked_26 = &mut *__zr_lock_25;
        {
            (*__zr_locked_26).inc();
            return 10;
        }
    };
    return 0;
}

fn tagged(c: &crate::zr_rt::Shared<Counter>) -> i32 {
    '__zr_acquire_27: {
        let __zr_key_28 = (c).clone();
        let __zr_held_29 = match crate::zr_rt::Storage::lock(&(**(__zr_key_28).inner), "c", true) { ::std::result::Result::Ok(held) => held, ::std::result::Result::Err(_) => break '__zr_acquire_27 };
        let mut __zr_lock_30 = crate::zr_rt::SharedGuard::new(__zr_held_29);
        let __zr_locked_31 = &mut *__zr_lock_30;
        {
            (*__zr_locked_31).inc();
            return 11;
        }
    };
    return 0;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let a: i32 = {
        '__zr_blk_32: {
            if false {
                break '__zr_blk_32 1;
            } else {
                break '__zr_blk_32 ({
                    '__zr_blk_33: {
                        if true {
                            break '__zr_blk_33 2;
                        } else {
                            break '__zr_blk_33 ({
                                '__zr_blk_34: {
                                    break '__zr_blk_34 3;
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
        '__zr_blk_35: {
            if false {
                break '__zr_blk_35 1;
            } else if false {
                break '__zr_blk_35 2;
            } else {
                break '__zr_blk_35 ({
                    '__zr_blk_36: {
                        break '__zr_blk_36 3;
                    }
                });
            }
        }
    };
    println!("{}", last);
    let partial: Option<i32> = {
        '__zr_blk_37: {
            if false {
                break '__zr_blk_37 Some(1);
            } else {
                break '__zr_blk_37 ({
                    '__zr_blk_38: {
                        if false {
                            break '__zr_blk_38 Some(2);
                        }
                        break '__zr_blk_38 None;
                    }
                });
            }
        }
    };
    println!("{}", (partial).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let ignored: i32 = {
        '__zr_blk_39: {
            {
                '__zr_blk_40: {
                    if true {
                        break '__zr_blk_40 Some(1);
                    }
                    break '__zr_blk_40 None;
                }
            };
            break '__zr_blk_39 2;
        }
    };
    println!("{}", ignored);
    let loopValue: Option<i32> = {
        '__zr_blk_41: {
            'found: for i in 0..3 {
                if i == 1 {
                    break '__zr_blk_41 Some(i);
                }
            }
            break '__zr_blk_41 None;
        }
    };
    println!("{}", (loopValue).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let switchValue: i32 = ('__zr_blk_42: {
    match true {
        true => {
            break '__zr_blk_42 6;
        },
        false => {
            break '__zr_blk_42 7;
        },
    }
});
    println!("{}", switchValue);
    let counter: crate::zr_rt::Shared<Counter> = crate::zr_rt::Shared::new(Counter { n: 0 });
    println!("{}", plain(&counter));
    println!("{}", tagged(&counter));
    '__zr_acquire_43: {
        let __zr_key_44 = (counter).clone();
        let __zr_held_45 = match crate::zr_rt::Storage::lock(&(**(__zr_key_44).inner), "counter", true) { ::std::result::Result::Ok(held) => held, ::std::result::Result::Err(_) => break '__zr_acquire_43 };
        let mut __zr_lock_46 = crate::zr_rt::SharedGuard::new(__zr_held_45);
        let __zr_locked_47 = &mut *__zr_lock_46;
        {
            println!("{}", ((*__zr_locked_47).n).clone());
        }
    };
    {
        '__zr_blk_48: {
            if true {
                break '__zr_blk_48 Some(4);
            }
            break '__zr_blk_48 None;
        }
    };
    println!("after if");
    {
        '__zr_blk_49: {
            '__zr_label_loop: for i in 0..2 {
                break '__zr_blk_49 Some(5);
            }
            break '__zr_blk_49 None;
        }
    };
    println!("after for");
    '__zr_blk_50: {
        match true {
            true => {
                break '__zr_blk_50 6;
            },
            false => {
                break '__zr_blk_50 7;
            },
        }
    }
    ;
    {
        '__zr_blk_51: {
            break '__zr_blk_51 8;
        }
    };
    let cut: Option<i32> = {
        '__zr_blk_52: {
            if true {
                break '__zr_blk_52 None;
            } else {
                break '__zr_blk_52 Some(7);
            }
            break '__zr_blk_52 None;
        }
    };
    println!("{}", (cut).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let scope: Option<i32> = {
        '__zr_blk_53: {
            if true {
                break '__zr_blk_53 None;
            }
            break '__zr_blk_53 Some(8);
            break '__zr_blk_53 None;
        }
    };
    println!("{}", (scope).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", locked());
    '__zr_blk_54: for i in 0..2 {
        let mut __zr_pending_59: ::std::option::Option<(String,)> = ::std::option::Option::None;
        let mut __zr_pending_60: ::std::option::Option<(String,)> = ::std::option::Option::None;
        let __zr_once_64 = crate::zr_rt::Once;
        let mut __zr_result_65 = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            ::std::mem::drop(__zr_once_64);
            let mut __zr_task_arg_65 = format!("defer {} first", i);
            __zr_pending_59 = ::std::option::Option::Some((__zr_task_arg_65,));
            let mut __zr_task_arg_68 = format!("defer {} second", i);
            __zr_pending_60 = ::std::option::Option::Some((__zr_task_arg_68,));
            println!("body {}", i);
        }));
        let __zr_failed_66 = __zr_result_65.is_err();
        let mut __zr_cleanup_result_67: ::std::result::Result<(), ::std::boxed::Box<dyn ::std::any::Any + Send>> = ::std::result::Result::Ok(());
        if let ::std::option::Option::Some((mut __zr_deferred_56,)) = __zr_pending_60.take() {
            crate::zr_rt::cleanup(&mut __zr_cleanup_result_67, __zr_failed_66, || {
                let mut __zr_deferred_56 = __zr_deferred_56;
                println!("{}", __zr_deferred_56);
            });
        }
        if let ::std::option::Option::Some((mut __zr_deferred_55,)) = __zr_pending_59.take() {
            crate::zr_rt::cleanup(&mut __zr_cleanup_result_67, __zr_failed_66, || {
                let mut __zr_deferred_55 = __zr_deferred_55;
                println!("{}", __zr_deferred_55);
            });
        }
        if let ::std::result::Result::Err(__zr_cleanup_failure_68) = __zr_cleanup_result_67 { __zr_result_65 = ::std::result::Result::Err(__zr_cleanup_failure_68); }
        match __zr_result_65 {
            Ok(__zr_tmp_62) => {
                __zr_tmp_62
            },
            Err(__zr_tmp_63) => {
                ::std::panic::resume_unwind(__zr_tmp_63)
            },
        }
    }
}
