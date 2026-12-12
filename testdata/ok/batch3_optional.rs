#![forbid(unsafe_code)]
// Generado por zer desde batch3_optional.zr. No editar.
#![allow(unused_parens, unused_mut, unused_variables, unused_assignments, unused_labels,
    dead_code, unreachable_code, non_snake_case, non_camel_case_types, arithmetic_overflow, unconditional_panic)]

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
}

#[derive(Clone, Copy)]
struct Reading {
    n: Option<i32>,
}

#[derive(Clone)]
struct Owner {
    label: String,
}

impl Reading {
    fn read(&self) -> i32 {
        return (match (self.n).clone() { Some(__zr_tmp_0) => __zr_tmp_0, None => 0 });
    }

    fn maybe(&self) -> Option<i32> {
        return (self.n).clone();
    }

    fn add(&self, n: i32) -> i32 {
        return self.read() + n;
    }

    fn clear(&mut self) {
        self.n = None;
    }
}

fn readOrZero(r: &Option<Reading>) -> i32 {
    if !(r).is_some() {
        return 0;
    }
    return (r).as_ref().unwrap().read();
}

fn inGuard(r: &Option<Reading>) -> i32 {
    if (r).is_some() {
        return (r).as_ref().unwrap().read();
    }
    return -1;
}

fn absentOrSmall(n: &Option<i32>) -> bool {
    return !(n).is_some() || (n).unwrap() < 1;
}

fn readIfPresent(r: &Option<Reading>) -> Option<i32> {
    return match (r).as_ref() { Some(__zr_optional_7) => Some(__zr_optional_7.read()), None => None };
}

fn ownerLabel(o: &Option<Owner>) -> String {
    if !(o).is_some() {
        return String::from("ninguno");
    }
    return format!("dueño {}", (o).as_ref().unwrap().label);
}

fn argument(n: i32) -> i32 {
    println!("argumento {}", n);
    return n;
}

fn main() { zr_rt::run(zr_main) }

fn zr_main() {
    let r: Reading = Reading { n: Some(5) };
    if (r.n).is_some() {
        println!("{}", (r.n).unwrap() + 1);
    }
    println!("{}", readOrZero(&Some((*(&r)).clone())));
    println!("{}", readOrZero(&None));
    println!("{}", inGuard(&Some((*(&r)).clone())));
    println!("{}", inGuard(&None));
    println!("{}", absentOrSmall(&None));
    println!("{}", absentOrSmall(&Some(0)));
    println!("{}", absentOrSmall(&Some(1)));
    println!("{}", (readIfPresent(&Some((*(&r)).clone()))).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (readIfPresent(&None)).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", ownerLabel(&Some(Owner { label: String::from("Alex") })));
    println!("{}", ownerLabel(&None));
    let missing: Option<Reading> = None;
    let mut present: Option<Reading> = Some(Reading { n: Some(10) });
    println!("{}", (match (missing).as_ref() { Some(__zr_optional_13) => Some(__zr_optional_13.add(argument(10))), None => None }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (match (present).as_ref() { Some(__zr_optional_14) => Some(__zr_optional_14.add(argument(2))), None => None }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    println!("{}", (match (present).as_ref() { Some(__zr_optional_15) => __zr_optional_15.maybe(), None => None }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    match (present).as_mut() { Some(__zr_optional_16) => __zr_optional_16.clear(), None => () };
    println!("{}", (match (present).as_ref() { Some(__zr_optional_17) => __zr_optional_17.maybe(), None => None }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let n: i32 = 1;
    println!("{}", n);
    println!("{}", false);
    let bothMissing: Option<i32> = None;
    println!("{}", (bothMissing).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let fallback: Owner = Owner { label: String::from("reserva") };
    let selected: Owner = fallback;
    println!("{}", selected.label);
    let mut update: Reading = Reading { n: Some(8) };
    if (update.n).is_some() {
        update.n = Some((update.n).unwrap() + 1);
    }
    println!("{}", (update.n).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
    let sharedReading: Option<Reading> = Some(Reading { n: Some(8) });
    let sharedReading: crate::zr_rt::Shared<Option<Reading>> = crate::zr_rt::Shared::new(sharedReading);
    let key: crate::zr_rt::Shared<Option<Reading>> = (sharedReading).clone();
    '__zr_acquire_1: {
        let __zr_key_2 = (key).clone();
        let __zr_held_3 = match crate::zr_rt::Storage::lock(&(**(__zr_key_2).inner), "key", true) { ::std::result::Result::Ok(held) => held, ::std::result::Result::Err(_) => break '__zr_acquire_1 };
        let mut __zr_lock_4 = crate::zr_rt::SharedGuard::new(__zr_held_3);
        let __zr_locked_5 = &mut *__zr_lock_4;
        {
            match ((*__zr_locked_5)).as_mut() { Some(__zr_optional_20) => __zr_optional_20.clear(), None => () };
        }
    };
    println!("{}", (match ({ let __zr_read_key_6 = (key).clone(); let guard = crate::zr_rt::SharedGuard::new(crate::zr_rt::Storage::lock_implicit(&(**(__zr_read_key_6).inner), "__zr_read_key_6")); let value = (*guard).clone(); value }).as_ref() { Some(__zr_optional_21) => Some(__zr_optional_21.read()), None => None }).as_ref().map(|v| v.to_string()).unwrap_or_else(|| String::from("nil")));
}
